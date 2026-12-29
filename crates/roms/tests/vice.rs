//! The games and BASIC do the same here as in VICE, a mature C64 emulator.
//!
//! For the games and Koi Pond, the `.png` is VICE's picture after 3,000 turns with
//! nobody playing, about a minute. By then one different choice anywhere would have changed it all.
//! BASIC's is after someone types all of `basic-session.txt`. After changing
//! any of them, `scripts/vice/make-references.sh` makes a new one.

use std::fs::File;
use std::io::BufReader;

use emu6502_c64::{Machine, C64, HEIGHT, PALETTE, WIDTH};
use emu6502_roms::{open_roms, Program, KOI_POND, MICROSOFT_BASIC, PELLET_EATER, TURNIP_PATROL};

const TURNS: u32 = 3000;

#[test]
fn pellet_eater_matches_vice_after_a_minute() {
    plays_like_vice(PELLET_EATER, "show_actors");
}

#[test]
fn turnip_patrol_matches_vice_after_a_minute() {
    plays_like_vice(TURNIP_PATROL, "show_screen");
}

/// Sprites used twice, changes partway down the picture, and what the video chip
/// says touched, which decides what happens next.
#[test]
fn koi_pond_matches_vice_after_a_minute() {
    plays_like_vice(KOI_POND, "show_pond");
}

/// `show` is the routine that puts each turn's picture on the screen.
fn plays_like_vice(game: Program, show: &str) {
    // Stop where VICE did: about to change the screen for the last turn
    let show = game.address_of(show);
    let mut c64 = C64::new(open_roms());
    c64.load_program(game.file).unwrap();
    let mut turns = 0;
    while turns < TURNS {
        turns += u32::from(c64.cpu.next_instruction() == show);
        c64.tick();
    }
    matches_picture(&c64, game);
}

#[test]
fn basic_answers_the_same_as_in_vice() {
    const KEY_BUFFER: u16 = 0x0277;
    const KEYS_WAITING: u16 = 0xC6;

    let mut c64 = C64::new(open_roms());
    c64.load_program(MICROSOFT_BASIC.file).unwrap();
    let mut session = include_bytes!("basic-session.txt").iter().peekable();
    // It types as the KERNAL would. The last line ends VICE with a POKE.
    let poke = MICROSOFT_BASIC.address_of("poke");
    while session.peek().is_some() || c64.cpu.next_instruction() != poke {
        c64.tick();
        assert!(c64.cpu.cycles < 200_000_000, "never reached the end");
        if !c64.cpu.cycles.is_multiple_of(20_000) || c64.peek(KEYS_WAITING) != 0 {
            continue;
        }
        match session.next() {
            // Windows may have changed how lines end.
            Some(b'\r') | None => {}
            Some(&byte) => {
                c64.poke(KEY_BUFFER, if byte == b'\n' { 13 } else { byte });
                c64.poke(KEYS_WAITING, 1);
            }
        }
    }
    matches_picture(&c64, MICROSOFT_BASIC);
}

fn matches_picture(c64: &C64, program: Program) {
    let path = format!("{}/tests/{}.png", env!("CARGO_MANIFEST_DIR"), program.id);
    let mut decoder = png::Decoder::new(BufReader::new(File::open(path).unwrap()));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().unwrap();
    let mut reference = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut reference).unwrap();
    assert_eq!((info.width as usize, info.height as usize), (WIDTH, HEIGHT));

    let pixels = reference[..info.buffer_size()].chunks(info.color_type.samples());
    let different = pixels
        .zip(&c64.vic.picture)
        .filter(|(theirs, &ours)| theirs[..3] != PALETTE[ours as usize])
        .count();
    assert_eq!(different, 0, "pixels differ:\n{}", c64.text().join("\n"));
}
