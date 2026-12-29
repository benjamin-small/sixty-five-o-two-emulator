//! What the sound chip says about itself: which note each voice plays, or why it is
//! silent, and what is coming. Each is checked against what the voices then do.

mod common;

use common::running;
use emu6502_nes::apu::{Apu, Silence};
use emu6502_nes::machine::{FlatMachine, Levels, Machine};
use emu6502_nes::{Nes, CYCLES_PER_SECOND};

const PULSE1: usize = 0;
const PULSE2: usize = 1;
const TRIANGLE: usize = 2;
const NOISE: usize = 3;
const RECORDING: usize = 4;

/// An NES going round in a circle, with these written to its sound chip.
fn playing(writes: &[(u16, u8)]) -> Nes {
    let mut nes = running(&[0x4C, 0x00, 0x80]); // JMP $8000
    for &(address, value) in writes {
        nes.bus_write(address, value);
        nes.run_cycles(1);
    }
    nes
}

/// The hum that musicians tune to, on the first pulse.
const CONCERT_PITCH: [(u16, u8); 4] = [(0x4015, 1), (0x4000, 0xB9), (0x4002, 253), (0x4003, 0)];

#[test]
fn says_which_note_a_voice_plays() {
    let nes = playing(&CONCERT_PITCH);
    let note = nes.apu.note(PULSE1).unwrap();
    assert!((note.hertz.unwrap() - 440.4).abs() < 0.1, "{note:?}");
    assert_eq!((note.volume, note.holds), (9, true));
    assert_eq!(nes.apu.note(PULSE2), Err(Silence::Off));
}

#[test]
fn says_why_a_voice_is_silent() {
    let why = |writes: &[(u16, u8)], voice: usize| {
        let mut nes = playing(writes);
        nes.run_cycles(8_000); // Past a quarter of a picture
        nes.apu.note(voice).unwrap_err()
    };
    assert_eq!(why(&[], PULSE1), Silence::Off);
    // On, but no note has begun
    assert_eq!(why(&[(0x4015, 15)], NOISE), Silence::Over);
    // A period of 7, and one that would slide below what the chip can count
    let too_high = [(0x4015, 1), (0x4000, 0xBF), (0x4002, 7), (0x4003, 0)];
    assert_eq!(why(&too_high, PULSE1), Silence::TooHigh);
    let too_low = [(0x4015, 1), (0x4000, 0xBF), (0x4002, 0), (0x4003, 6)];
    assert_eq!(why(&too_low, PULSE1), Silence::TooLow);
    let quiet = [(0x4015, 8), (0x400C, 0x30), (0x400F, 0)];
    assert_eq!(why(&quiet, NOISE), Silence::Quiet);
    // The triangle's second timer is 0, while its note still counts.
    let stopped = [(0x4015, 4), (0x4008, 0), (0x400A, 253), (0x400B, 8)];
    assert_eq!(why(&stopped, TRIANGLE), Silence::Stopped);
    let mut nes = playing(&[(0x4015, 8), (0x400C, 0x3F), (0x400F, 0)]);
    nes.apu.noise = 0;
    assert_eq!(nes.apu.note(NOISE), Err(Silence::Stuck));
}

/// A write takes effect a little later: a note's length after a cycle, and its volume, or
/// the triangle's second timer, at the next quarter of a picture. Someone who pauses in
/// between shouldn't be told that the note is over.
#[test]
fn says_when_a_note_is_about_to_begin() {
    let voices = [
        (PULSE1, 0x4000, 0x81),
        (TRIANGLE, 0x4008, 0x20),
        (NOISE, 0x400C, 1),
    ];
    for (voice, address, control) in voices {
        let mut nes = playing(&[(0x4015, 15), (address, control), (address + 2, 200)]);
        assert_eq!(nes.apu.note(voice), Err(Silence::Over));
        nes.bus_write(address + 3, 8);
        assert_eq!(nes.apu.note(voice), Err(Silence::Starting));
        nes.run_cycles(10);
        assert_eq!(nes.apu.note(voice), Err(Silence::Starting));
        nes.run_cycles(8_000);
        assert!(nes.apu.note(voice).is_ok());
    }
    // One that is told to stop at once isn't.
    let mut nes = playing(&[(0x4015, 15), (0x4008, 0x80), (0x400B, 8)]);
    nes.run_cycles(10);
    assert_eq!(nes.apu.note(TRIANGLE), Err(Silence::Stopped));
}

#[test]
fn says_where_a_note_slides() {
    let slides_to = |how: u8, low: u8| {
        let nes = playing(&[
            (0x4015, 1),
            (0x4000, 0xBF),
            (0x4001, how),
            (0x4002, low),
            (0x4003, 0),
        ]);
        nes.apu.note(PULSE1).unwrap().slides_to
    };
    let hertz = |period: u32| CYCLES_PER_SECOND as f32 / (16 * (period + 1)) as f32;
    assert_eq!(slides_to(0x91, 100), Some(hertz(150)));
    assert_eq!(slides_to(0x99, 100), Some(hertz(49)));
    assert_eq!(slides_to(0x11, 100), None, "it isn't switched on");
    assert_eq!(slides_to(0x90, 100), None, "nor does it move by the whole");
    assert_eq!(slides_to(0x97, 100), None, "a 128th of 100 is nothing");
}

#[test]
fn says_whether_a_note_ends_by_itself() {
    let holds = |writes: &[(u16, u8)], voice: usize| {
        let mut nes = playing(writes);
        nes.run_cycles(8_000);
        nes.apu.note(voice).unwrap().holds
    };
    assert!(!holds(
        &[(0x4015, 1), (0x4000, 0x9F), (0x4002, 253), (0x4003, 8)],
        PULSE1
    ));
    let triangle = |control| [(0x4015, 4), (0x4008, control), (0x400A, 253), (0x400B, 8)];
    assert!(holds(&triangle(0xFF), TRIANGLE));
    assert!(!holds(&triangle(0x7F), TRIANGLE));
}

/// Numbers that look random, and are the same every time.
fn numbers() -> impl FnMut() -> u8 {
    let mut state = 1u32;
    move || {
        state = state.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (state >> 16) as u8
    }
}

/// Whatever is in the chip, a voice that says it plays goes up and down as loud and as
/// often as it says, and one that says it is silent doesn't move.
#[test]
fn notes_are_what_is_heard() {
    let mut next = numbers();
    let (mut played, mut silent) = (0, 0);
    for _ in 0..400 {
        let mut apu = Apu {
            noise: 0x4321,
            triangle_left: next() & 3,
            ..Default::default()
        };
        for voice in &mut apu.voices {
            voice.registers = [next(), next(), next(), next()];
            // Mostly high notes, so that many waves fit.
            voice.registers[3] &= if next() < 200 { 0xF8 } else { 0xFF };
            voice.length = next() & 3;
            voice.enabled = voice.length > 0;
            voice.fade.volume = next() & 15;
        }
        let notes = [0, 1, 2, 3].map(|voice| apu.note(voice));
        let mut waves = [0; 4];
        let mut before = apu.levels();
        let (mut lowest, mut highest) = (before, before);
        const CYCLES: usize = 70_000;
        for _ in 0..CYCLES {
            // Time stands still for fading, sliding and ending.
            apu.frame_cycle = 0;
            apu.tick();
            let levels = apu.levels();
            for voice in 0..4 {
                waves[voice] += (levels[voice] > 0 && before[voice] == 0) as usize;
                lowest[voice] = lowest[voice].min(levels[voice]);
                highest[voice] = highest[voice].max(levels[voice]);
            }
            before = levels;
        }
        for (voice, note) in notes.into_iter().enumerate() {
            let what = format!("voice {voice}, {:?}: {note:?}", apu.voices[voice]);
            let Ok(note) = note else {
                silent += 1;
                assert_eq!(lowest[voice], highest[voice], "{what}");
                continue;
            };
            played += 1;
            assert_eq!((lowest[voice], highest[voice]), (0, note.volume), "{what}");
            if let Some(hertz) = note.hertz {
                let expected = hertz * CYCLES as f32 / CYCLES_PER_SECOND as f32;
                assert!((waves[voice] as f32 - expected).abs() <= 1.0, "{what}");
            }
        }
    }
    assert!(
        played > 300 && silent > 300,
        "{played} played, {silent} silent"
    );
}

#[test]
fn shows_what_is_coming_without_getting_there() {
    // Everything at once: a pulse that slides, one that fades, a triangle that ends,
    // noise, and a recording that has to be read from memory.
    let mut nes = playing(&[
        (0x4010, 0x4F),
        (0x4012, 0),
        (0x4013, 1),
        (0x4015, 0x1F),
        (0x4000, 0xBF),
        (0x4001, 0x91),
        (0x4002, 0),
        (0x4003, 1),
        (0x4004, 0x01),
        (0x4006, 100),
        (0x4007, 0),
        (0x4008, 0x03),
        (0x400A, 200),
        (0x400B, 0),
        (0x400C, 0x02),
        (0x400E, 0x05),
        (0x400F, 0),
    ]);
    std::sync::Arc::make_mut(&mut nes.cartridge.prg_rom)[0x4000..0x4011].fill(0x35);
    nes.run_cycles(3_000);
    let before = nes.clone();
    let coming = nes.levels_ahead(50, 1_000);
    assert!(nes == before, "looking changes nothing");
    let mut then: Vec<Levels> = Vec::new();
    for _ in 0..1_000 {
        then.push(nes.apu.levels());
        nes.run_cycles(50);
    }
    assert_eq!(coming, then);
    for voice in [PULSE1, PULSE2, TRIANGLE, NOISE, RECORDING] {
        let first = coming[0][voice];
        assert!(coming.iter().any(|levels| levels[voice] != first));
    }
}

#[test]
fn a_machine_without_sound_has_nothing_coming() {
    assert!(FlatMachine::new().levels_ahead(50, 10).is_empty());
}
