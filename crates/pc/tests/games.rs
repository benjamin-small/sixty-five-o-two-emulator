//! Two small free games that other people wrote for real PCs start and play. They come from
//! `scripts/fetch-test-suites.sh`, so this only runs when asked for:
//!
//! ```sh
//! cargo test --release -p emu6502-pc --test games -- --ignored
//! ```

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use common::name;
use emu6502_pc::{Key, Pc, Picture};

fn start(file: &str) -> Pc {
    let suites = std::env::var_os("EMU6502_TEST_SUITES").map(PathBuf::from);
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let folder = suites.unwrap_or_else(|| root.join(".cache/test-suites"));
    let bytes = fs::read(folder.join("dos-games").join(file)).unwrap();
    let mut pc = Pc::default();
    pc.keyboard.is_live = true;
    pc.load(name(file), &bytes, "").unwrap();
    pc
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
