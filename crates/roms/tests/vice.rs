//! Pellet Eater plays the same here as in VICE, a mature C64 emulator.
//!
//! `pellet-eater.png` is VICE's picture after 3,000 turns of the demo, about a
//! minute. By then one different choice anywhere would have changed it all.
//! After changing the game, `scripts/vice/make-references.sh` makes a new one.

use std::fs::File;
use std::io::BufReader;

use emu6502_c64::{Machine, C64, HEIGHT, PALETTE, WIDTH};
use emu6502_roms::{open_roms, PELLET_EATER};

const TURNS: u32 = 3000;

#[test]
fn the_demo_matches_vice_after_a_minute() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/pellet-eater.png");
    let mut decoder = png::Decoder::new(BufReader::new(File::open(path).unwrap()));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().unwrap();
    let mut reference = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut reference).unwrap();
    assert_eq!((info.width as usize, info.height as usize), (WIDTH, HEIGHT));

    // Stop where VICE did: about to change the screen for the last turn
    let show = PELLET_EATER.address_of("show_actors");
    let mut c64 = C64::new(open_roms());
    c64.load_program(PELLET_EATER.prg).unwrap();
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
