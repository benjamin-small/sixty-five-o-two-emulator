//! Microsoft's own DOS tools, and our own DOS programs, do the same here as in DOSBox.
//!
//! `scripts/dosbox/make-references.sh` ran the same cases there. DOSBox can't run `DEBUG`
//! properly, so what its session should print was checked by hand.

mod common;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use common::name;
use emu6502_pc::{text, Drive, Event, Kind, OpenFile, Pc, Stop};

fn folder(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(path)
}

/// All files in a folder.
fn files(path: &str) -> BTreeMap<String, Vec<u8>> {
    let all = fs::read_dir(folder(path)).unwrap().map(|entry| {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_str().unwrap().to_string();
        (name, fs::read(path).unwrap())
    });
    all.collect()
}

/// Where `>` puts what a program prints.
const OUTPUT: &str = "OUTPUT.TMP";

/// What a program did.
struct Ran {
    code: u8,
    printed: Vec<u8>,
    drive: Drive,
}

/// Run a program as `PROGRAM ARGUMENTS <INPUT >OUTPUT.TMP` does.
fn run(program: &str, arguments: &str, input: Option<&[u8]>, drive: Drive) -> Ran {
    let mut pc = Pc::default();
    pc.drive = drive;
    let bytes = pc.drive.file(name(program)).unwrap().contents.to_vec();
    pc.load(name(program), &bytes, arguments).unwrap();
    if let Some(input) = input {
        pc.redirect_input(input);
    }
    let output = name(OUTPUT);
    pc.drive.add(output, &[]);
    pc.dos.handles[1] = Some(pc.dos.open.len());
    pc.dos.open.push(Some(OpenFile {
        kind: Kind::File(output),
        position: 0,
        reads: false,
        writes: true,
        settings: 0,
    }));
    while pc.cpu.ticks < 200_000_000 {
        if let Some(Event::Stopped(stop)) = pc.run(1_000_000) {
            let Stop::Finished { code } = stop else {
                panic!("{program} {arguments}: {stop}")
            };
            return Ran {
                code,
                printed: pc.drive.file(output).unwrap().contents.to_vec(),
                drive: pc.drive,
            };
        }
    }
    panic!("{program} {arguments} goes on for ever");
}

/// Leave out what depends on how much memory is free.
fn comparable(printed: &[u8]) -> String {
    let printed = text::from_dos(printed);
    let lines = printed.split_inclusive('\n');
    lines
        .filter(|line| !line.contains("Bytes symbol space free"))
        .collect()
}

/// Where DOSBox doesn't have what IBM's own card does: a line of `CARD` or `BIOS` as DOSBox
/// prints it, and as it should be. Both draw the same with either.
const NOT_LIKE_IBMS: &[(&str, &str)] = &[
    // The sequencer isn't held still, and in text and the oldest modes it splits the planes in
    // two. IBM's use as few planes as they need.
    ("00 08 03 00 07 ", "03 08 03 00 02 "),
    ("00 00 03 00 07 ", "03 00 03 00 02 "),
    ("00 09 00 00 02 ", "03 09 03 00 02 "),
    ("00 09 0F 00 02 ", "03 09 0F 00 06 "),
    ("00 01 0F 00 02 ", "03 01 0F 00 06 "),
    ("00 01 0F 00 0E ", "03 01 0F 00 0E "),
    // The planes to compare with a color.
    ("00 00 00 00 00 10 0E 0F FF ", "00 00 00 00 00 10 0E 00 FF "),
    ("00 00 00 00 00 20 0F 0F FF ", "00 00 00 00 00 30 0F 00 FF "),
    ("00 00 00 00 00 00 0F 0F FF ", "00 00 00 00 00 00 0D 00 FF "),
    ("00 09 0F 00 02 ", "03 01 01 00 06 "),
    ("00 00 00 00 00 00 05 0F FF ", "00 00 00 00 00 00 05 01 FF "),
    // Four colors only use two planes.
    (
        "00 13 15 17 02 04 06 07 10 11 12 13 14 15 16 17 01 00 0F 00 00 ",
        "00 13 15 17 02 04 06 07 10 11 12 13 14 15 16 17 01 00 03 00 00 ",
    ),
    // With shorter letters the cursor moves up, or nobody would see it.
    (
        "10 1112 =1112 0000 0000 0000 01 47 0D 0E 00 00 07 80 A096 ",
        "10 1112 =1112 0000 0000 0000 01 47 06 07 00 00 07 80 A096 ",
    ),
];

/// The lines that differ, ours above theirs.
fn compare(case: &str, ours: &str, theirs: &str) -> Vec<String> {
    let (ours, theirs): (Vec<_>, Vec<_>) = (ours.lines().collect(), theirs.lines().collect());
    let line =
        |all: &[&str], at: usize| all.get(at).map_or("nothing".into(), |it| format!("{it:?}"));
    (0..ours.len().max(theirs.len()))
        .filter(|&at| {
            let is_known = |ours: &&str| {
                let theirs = theirs.get(at).unwrap_or(&"");
                NOT_LIKE_IBMS.contains(&(*theirs, *ours))
            };
            ours.get(at) != theirs.get(at) && !ours.get(at).is_some_and(is_known)
        })
        .map(|at| {
            let (ours, theirs) = (line(&ours, at), line(&theirs, at));
            format!("{case}, line {}:\n  {ours}\n  {theirs}", at + 1)
        })
        .collect()
}

#[test]
fn the_tools_do_the_same_as_in_dosbox() {
    let mut drive = Drive::default();
    let ours = files("../../roms/dos")
        .into_iter()
        .chain(files("../../roms/keepers-light"));
    for (file, contents) in ours {
        if file.ends_with(".asm") || file.ends_with(".inc") {
            let source = String::from_utf8(contents).unwrap().replace("\r\n", "\n");
            drive.add(name(&file), source.replace('\n', "\r\n").as_bytes());
        }
    }
    for (file, contents) in files("../roms/ms-dos")
        .into_iter()
        .chain(files("../roms/crossing"))
        .chain(files("tests/tools/files"))
    {
        if ["COM", "EXE", "TXT", "ASM", "INC"]
            .iter()
            .any(|it| file.ends_with(it))
        {
            drive.add(name(&file), &contents);
        }
    }
    let mut expected = files("tests/tools/expected");
    let cases = fs::read_to_string(folder("tests/tools/cases.txt")).unwrap();
    let (mut count, mut differences) = (0, Vec::new());
    for line in cases.lines().filter(|line| !line.starts_with('#')) {
        let (case, rest) = line.split_once(' ').unwrap();
        let (program, rest) = rest
            .trim_start()
            .split_once(' ')
            .unwrap_or((rest.trim(), ""));
        let (arguments, input) = rest.trim().split_once('<').unwrap_or((rest.trim(), ""));
        let input = match input {
            "" => None,
            file => Some(drive.file(name(file)).unwrap().contents.to_vec()),
        };
        let ran = run(program, arguments.trim(), input.as_deref(), drive);
        drive = ran.drive;
        let printed = expected.remove(&format!("{case}.OUT")).unwrap();
        differences.extend(compare(
            case,
            &comparable(&ran.printed),
            &comparable(&printed),
        ));
        let code = expected.remove(&format!("{case}.COD")).unwrap();
        assert_eq!(ran.code.to_string(), text::from_dos(&code).trim(), "{line}");
        count += 1;
    }
    assert!(differences.is_empty(), "{}", differences.join("\n"));
    assert!(count > 20);
    // Ours are what their source makes, in DOSBox too.
    for (file, folder) in [("COUNT.EXE", "dos"), ("KEEPER.EXE", "keepers-light")] {
        let kept = &files(&format!("../roms/{folder}"))[file];
        assert!(&expected[file] == kept, "{file}: run scripts/build-dos.sh");
    }
    // Then the files that they made.
    let made: Vec<String> = drive
        .changed()
        .map(|file| file.name.to_string())
        .filter(|name| name != OUTPUT)
        .collect();
    assert_eq!(made.len(), expected.len(), "{made:?}");
    for (file, contents) in expected {
        let ours = drive.file(name(&file)).unwrap().contents.to_vec();
        assert!(ours == contents, "{file} differs");
    }
}

#[test]
fn debug_works_as_its_manual_says() {
    let mut drive = Drive::default();
    drive.add(
        name("DEBUG.COM"),
        include_bytes!("../../roms/ms-dos/DEBUG.COM"),
    );
    let input = include_str!("tools/debug-session.txt").replace("\r\n", "\n");
    let input = input.replace('\n', "\r\n");
    let ran = run("DEBUG.COM", "", Some(input.as_bytes()), drive);
    assert_eq!(
        ran.drive.file(name("OUT.COM")).unwrap().contents.len(),
        0x10
    );
    let printed = text::from_dos(&ran.printed);
    let expected = include_str!("tools/debug-printed.txt").replace("\r\n", "\n");
    let printed: Vec<&str> = printed.lines().map(str::trim_end).collect();
    let expected: Vec<&str> = expected.lines().map(str::trim_end).collect();
    assert_eq!(printed, expected);
}
