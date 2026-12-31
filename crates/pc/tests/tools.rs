//! Microsoft's own DOS tools, and our own DOS program, do the same here as in DOSBox.
//!
//! `scripts/dosbox/make-references.sh` ran the same cases there. DOSBox can't run `DEBUG`
//! properly, so what its session should print was checked by hand.

mod common;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use common::name;
use emu6502_pc::{text, Drive, Event, Pc, Request, Stop};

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

/// What a program did.
struct Ran {
    code: u8,
    /// Without what it printed as errors, which `>` leaves on the screen.
    printed: Vec<u8>,
    drive: Drive,
}

fn run(program: &str, arguments: &str, input: Option<&[u8]>, drive: Drive) -> Ran {
    let mut pc = Pc::default();
    pc.drive = drive;
    let bytes = pc.drive.file(name(program)).unwrap().contents.to_vec();
    pc.load(name(program), &bytes, arguments).unwrap();
    pc.redirect_input(input.unwrap_or_default());
    let mut errors = Vec::new();
    while pc.cpu.ticks < 100_000_000 {
        let write = Request {
            interrupt: 0x21,
            number: 0x40,
        };
        let is_error = pc.arrived() == Some(write) && pc.cpu.bx() == 2;
        let from = pc.printed.len();
        if let Event::Stopped(stop) = pc.tick() {
            let Stop::Finished { code } = stop else {
                panic!("{program} {arguments}: {stop}")
            };
            let printed = pc.printed.to_vec();
            let is_kept = |at: &usize| {
                !errors
                    .iter()
                    .any(|it: &std::ops::Range<usize>| it.contains(at))
            };
            let printed = (0..printed.len())
                .filter(is_kept)
                .map(|at| printed[at])
                .collect();
            return Ran {
                code,
                printed,
                drive: pc.drive,
            };
        }
        if is_error {
            errors.push(from..pc.printed.len());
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

#[test]
fn the_tools_do_the_same_as_in_dosbox() {
    let mut drive = Drive::default();
    let source = include_str!("../../../roms/dos/count.asm").replace("\r\n", "\n");
    drive.add(name("COUNT.ASM"), source.replace('\n', "\r\n").as_bytes());
    for (file, contents) in files("../roms/ms-dos")
        .into_iter()
        .chain(files("tests/tools/files"))
    {
        if ["COM", "EXE", "TXT", "ASM"]
            .iter()
            .any(|it| file.ends_with(it))
        {
            drive.add(name(&file), &contents);
        }
    }
    let mut expected = files("tests/tools/expected");
    let cases = fs::read_to_string(folder("tests/tools/cases.txt")).unwrap();
    let mut count = 0;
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
        assert_eq!(comparable(&ran.printed), comparable(&printed), "{line}");
        let code = expected.remove(&format!("{case}.COD")).unwrap();
        assert_eq!(ran.code.to_string(), text::from_dos(&code).trim(), "{line}");
        count += 1;
    }
    assert!(count > 15);
    // Ours is what its source makes.
    let count = include_bytes!("../../roms/dos/COUNT.EXE");
    assert!(expected["COUNT.EXE"] == count, "run scripts/build-dos.sh");
    // Then the files that they made.
    let made: Vec<String> = drive.changed().map(|file| file.name.to_string()).collect();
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
