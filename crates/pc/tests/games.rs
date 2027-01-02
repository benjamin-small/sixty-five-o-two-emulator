//! Free games and tools that other people wrote for real PCs run: two small games, the first
//! episode of *DOOM*, and two DOS extenders. They come from `scripts/fetch-test-suites.sh`, so this
//! only runs when asked for:
//!
//! ```sh
//! cargo test --release -p emu6502-pc --test games -- --ignored
//! ```

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use common::name;
use emu6502_pc::{is_32_bit, text, Debugger, History, Key, Pause, Pc, Picture, Stop, WideStart};

fn downloaded(file: &str) -> Vec<u8> {
    let suites = std::env::var_os("EMU6502_TEST_SUITES").map(PathBuf::from);
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let folder = suites.unwrap_or_else(|| root.join(".cache/test-suites"));
    fs::read(folder.join("dos-games").join(file)).unwrap()
}

/// A PC that is about to run the first of these files. The others are in its folder, and so is
/// that one, as some programs read more of themselves as they go.
fn start_with(files: &[(&str, &[u8])], arguments: &str) -> Pc {
    let mut pc = Pc::default();
    pc.keyboard.is_live = true;
    for (file, bytes) in files {
        pc.drive.add(name(file), bytes);
    }
    let (file, bytes) = files[0];
    pc.load(name(file), bytes, arguments).unwrap();
    pc
}

fn start(file: &str) -> Pc {
    start_with(&[(file, &downloaded(file))], "")
}

/// Play for ten seconds, press a key in each, and hand over the picture after every one.
fn play(pc: &mut Pc, keys: &[Key]) -> Vec<Picture> {
    let tenth = pc.ticks_per_second / 10;
    let pictures = (0..10).map(|second| {
        let key = keys[second % keys.len()];
        pc.press(key);
        pc.run(tenth);
        pc.release(key);
        pc.run(tenth * 9);
        assert_eq!(pc.stopped, None);
        pc.picture()
    });
    pictures.collect()
}

/// How many of the pictures aren't the same as the one before.
fn changes(pictures: &[Picture]) -> usize {
    let pairs = pictures.windows(2);
    pairs.filter(|pair| pair[0].dots != pair[1].dots).count()
}

#[test]
#[ignore = "needs scripts/fetch-test-suites.sh"]
fn a_game_in_text_plays() {
    let keys = [Key::Left, Key::Up, Key::Down, Key::Right];
    let mut pc = start("STETRIS.COM");
    let pictures = play(&mut pc, &keys);
    assert!(changes(&pictures) >= 8, "{}", changes(&pictures));
    // The walls and the bottom of its field.
    let text = pc.video.text().unwrap();
    assert!(text.iter().any(|row| row.starts_with(&"█".repeat(18))));
    // Keys make a difference.
    let mut idle = start("STETRIS.COM");
    idle.run(pc.cpu.ticks);
    assert!(idle.picture().dots != pc.picture().dots);
}

#[test]
#[ignore = "needs scripts/fetch-test-suites.sh"]
fn a_game_in_graphics_plays() {
    let keys = [Key::Enter, Key::Left, Key::Up, Key::Down, Key::Right];
    let mut pc = start("TETRIS.EXE");
    let pictures = play(&mut pc, &keys);
    assert!(changes(&pictures) >= 8, "{}", changes(&pictures));
    assert_eq!((pictures[9].width, pictures[9].height), (320, 200));
    // Its frame, its pieces, and red digits for the score.
    let mut colors = pictures[9].dots.clone();
    colors.sort();
    colors.dedup();
    assert!(colors.len() >= 4, "{colors:?}");
}

/// *DOOM*'s program and its data. They are in a DOS program that unpacks itself, so run that.
fn doom() -> (Vec<u8>, Vec<u8>) {
    let mut pc = start("DOOMS_19.EXE");
    pc.run(1_000_000_000);
    assert_eq!(pc.stopped, Some(Stop::Finished { code: 0 }));
    let file = |it| pc.drive.file(name(it)).unwrap().contents.to_vec();
    (file("DOOM.EXE"), file("DOOM1.WAD"))
}

/// One thing out of *DOOM*'s data, which has a list of everything at its end.
fn lump<'a>(data: &'a [u8], wanted: &str) -> &'a [u8] {
    let long = |at: usize| u32::from_le_bytes(data[at..at + 4].try_into().unwrap()) as usize;
    let mut entries = (0..long(4)).map(|index| long(8) + index * 16);
    let entry = entries
        .find(|at| data[at + 8..at + 16].starts_with(wanted.as_bytes()))
        .unwrap();
    &data[long(entry)..][..long(entry + 4)]
}

/// A picture as *DOOM* keeps it, with a width of 320: for each column, runs of dots from the top.
fn drawn(picture: &[u8]) -> Vec<Option<u8>> {
    let height = picture[2] as usize;
    let mut dots = vec![None; 320 * height];
    for x in 0..320 {
        let start = 8 + x * 4;
        let mut at = u32::from_le_bytes(picture[start..start + 4].try_into().unwrap()) as usize;
        while picture[at] != 0xFF {
            let (top, count) = (picture[at] as usize, picture[at + 1] as usize);
            for (row, &dot) in picture[at + 3..][..count].iter().enumerate() {
                dots[(top + row) * 320 + x] = Some(dot);
            }
            at += count + 4;
        }
    }
    dots
}

/// What the screen shows is what the game's own data says, which nothing of ours had a part in.
#[test]
#[ignore = "needs scripts/fetch-test-suites.sh"]
fn doom_shows_its_title_and_plays_its_demo() {
    let (program, data) = doom();
    let mut pc = start_with(&[("DOOM.EXE", &program), ("DOOM1.WAD", &data)], "");
    pc.run(pc.ticks_per_second * 5);
    let title = pc.picture();
    assert_eq!((title.width, title.height), (320, 200));
    let dots: Vec<Option<u8>> = title.dots.iter().copied().map(Some).collect();
    assert!(dots == drawn(lump(&data, "TITLEPIC")));
    // The card has 64 steps for each color, and the game makes dark ones a little lighter.
    for (shown, known) in title.colors.iter().zip(lump(&data, "PLAYPAL").chunks(3)) {
        for (shown, known) in shown.iter().zip(known) {
            assert!(shown.abs_diff(*known) < 8, "{shown} {known}");
        }
    }

    // In the demo, the lower part has the bar with health and weapons, under numbers that change.
    let bar = drawn(lump(&data, "STBAR"));
    pc.run(pc.ticks_per_second * 4);
    let pictures = (0..10).map(|_| {
        pc.run(pc.ticks_per_second);
        assert_eq!(pc.stopped, None);
        pc.picture()
    });
    let pictures: Vec<Picture> = pictures.collect();
    assert_eq!(changes(&pictures), 9);
    for picture in &pictures {
        let shown = picture.dots[168 * 320..].iter().zip(&bar);
        let same = shown.filter(|(dot, known)| Some(**dot) == **known).count();
        assert!(same > 320 * 32 / 2, "{same}");
    }
}

#[test]
#[ignore = "needs scripts/fetch-test-suites.sh"]
fn doom_can_be_debugged_past_its_extender() {
    let (program, data) = doom();
    assert!(is_32_bit(&program));
    let mut pc = start_with(&[("DOOM.EXE", &program), ("DOOM1.WAD", &data)], "");
    let (mut debugger, mut history) = (Debugger::default(), History::default());
    assert_eq!(
        debugger.run_to_32_bit(&mut pc, 100_000_000).1,
        Pause::Arrived
    );
    assert!(WideStart::in_file(&program).unwrap().is_next(&pc));
    let begin = pc.clone();

    history.run(&mut debugger, &mut pc, 60_000_000);
    // The extender reads for the game, always from the same place.
    let reads = debugger.asked.iter();
    let reads: Vec<_> = reads.filter(|it| it.request.number == 0x3F).collect();
    assert!(reads.len() > 50, "{}", reads.len());
    for read in reads {
        assert!(!read.from.is_wide && read.for_program.is_some_and(|it| it.is_wide));
    }
    // And back to where the game began, many changes of mode earlier.
    let steps = pc.steps - begin.steps;
    assert_eq!(history.back(&mut debugger, &mut pc, steps), steps);
    assert!(pc == begin);
}

#[test]
#[ignore = "needs scripts/fetch-test-suites.sh"]
fn doom_runs_with_another_extender() {
    let (program, data) = doom();
    let files: [(&str, &[u8]); 3] = [
        ("DOS32A.EXE", &downloaded("DOS32A.EXE")),
        ("DOOM.EXE", &program),
        ("DOOM1.WAD", &data),
    ];
    let mut pc = start_with(&files, "DOOM.EXE");
    pc.run(pc.ticks_per_second * 5);
    let title = pc.picture();
    let dots: Vec<Option<u8>> = title.dots.iter().copied().map(Some).collect();
    assert!(dots == drawn(lump(&data, "TITLEPIC")));
}

/// This came out of DOSBox 0.74-3. There, `SS` ended with code 0 too.
const LIKE_DOSBOX: &str = "\
SS/32A -- Configuration Utility version 9.1.2
Copyright (C) 1996-2006 by Narech K.
DOS/32A Header Info
----------------------------
Header signature:\tID32
Kernel misc. byte:\t0x3F
Kernel PageTables #:\t0x40
Kernel PhysTables #:\t0x02
Kernel Callbacks #:\t0x10
Kernel Selectors #:\t0x0100
Kernel RM stacks #:\t0x08
Kernel PM stacks #:\t0x08
Kernel RM stack size:\t0x0020
Kernel PM stack size:\t0x0020
Kernel max. ext. mem:\t0xFFFFFFFF
DOS/32A misc. byte:\t0x37
DOS/32A 2nd misc. byte:\t0x01
DOS/32A low buf. size:\t0x0200
DOS/32A version #:\t0x090C
";

/// A small 32-bit program that has DOS/32A built in.
#[test]
#[ignore = "needs scripts/fetch-test-suites.sh"]
fn a_program_with_dos32a_ends_as_in_dosbox() {
    let files: [(&str, &[u8]); 2] = [
        ("SS.EXE", &downloaded("SS.EXE")),
        ("SB.EXE", &downloaded("SB.EXE")),
    ];
    let mut pc = start_with(&files, "SB.EXE /I");
    pc.run(1_000_000_000);
    assert_eq!(pc.stopped, Some(Stop::Finished { code: 0 }));
    let printed = text::from_dos(&pc.printed.to_vec()).replace("\r\n", "\n");
    // We have no mouse yet.
    let (warning, rest) = printed.split_once('\n').unwrap();
    assert_eq!(
        warning,
        "DOS/32A warning (9004): mouse initialization failed"
    );
    assert_eq!(rest, LIKE_DOSBOX);
}
