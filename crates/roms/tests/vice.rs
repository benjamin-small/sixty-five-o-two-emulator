//! The games play the same here as in VICE, a mature C64 emulator.
//!
//! Each game's `.png` is VICE's picture after 3,000 turns of the demo, about a
//! minute. By then one different choice anywhere would have changed it all.
//! After changing the game, `scripts/vice/make-references.sh` makes a new one.

use std::fs::File;
use std::io::BufReader;

use emu6502_c64::{Machine, C64, HEIGHT, PALETTE, WIDTH};
use emu6502_roms::{open_roms, Program, PELLET_EATER, TURNIP_PATROL};

const TURNS: u32 = 3000;

#[test]
fn pellet_eater_matches_vice_after_a_minute() {
    matches_vice(PELLET_EATER, "show_actors");
}

#[test]
fn turnip_patrol_matches_vice_after_a_minute() {
    matches_vice(TURNIP_PATROL, "show_screen");
}

/// `show` is the routine that puts each turn's picture on the screen.
fn matches_vice(game: Program, show: &str) {
    let path = format!("{}/tests/{}.png", env!("CARGO_MANIFEST_DIR"), game.id);
    let mut decoder = png::Decoder::new(BufReader::new(File::open(path).unwrap()));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().unwrap();
    let mut reference = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut reference).unwrap();
    assert_eq!((info.width as usize, info.height as usize), (WIDTH, HEIGHT));

    // Stop where VICE did: about to change the screen for the last turn
    let show = game.address_of(show);
    let mut c64 = C64::new(open_roms());
    c64.load_program(game.prg).unwrap();
    let mut turns = 0;
    while turns < TURNS {
        turns += u32::from(c64.cpu.next_instruction() == show);
        c64.tick();
    }

    let pixels = reference[..info.buffer_size()].chunks(info.color_type.samples());
    let different = pixels
        .zip(&c64.vic.picture)
        .filter(|(theirs, &ours)| theirs[..3] != PALETTE[ours as usize])
        .count();
    assert_eq!(different, 0, "pixels differ after {TURNS} turns");
}
