//! What the sound chip says about itself: which note each voice plays, or why it is
//! silent, and who told it what. Each is checked against what the voices then do.

use emu6502_c64::sid::{Sid, Silence, Stage};
use emu6502_c64::{Machine, Roms, C64, CYCLES_PER_SECOND};

const VOICE3: usize = 2;

/// A chip with these written to it, and the volume up.
fn chip(writes: &[(usize, u8)]) -> Sid {
    let mut c64 = C64::new(Roms::default());
    c64.bus_write(0xD418, 0x0F);
    for &(register, value) in writes {
        c64.bus_write(0xD400 + register as u16, value);
    }
    c64.sid
}

fn run(sid: &mut Sid, cycles: u32) {
    for _ in 0..cycles {
        sid.tick();
    }
}

/// 440 waves a second on the first voice, held at 8 of 15.
const CONCERT_PITCH: [(usize, u8); 5] = [(0, 0x44), (1, 0x1D), (5, 0x22), (6, 0x82), (4, 0x21)];

#[test]
fn says_which_note_a_voice_plays() {
    let mut sid = chip(&CONCERT_PITCH);
    assert_eq!(sid.note(0), Err(Silence::Starting));
    run(&mut sid, 5_000);
    let note = sid.note(0).unwrap();
    assert!((note.hertz.unwrap() - 440.0).abs() < 0.1, "{note:?}");
    assert_eq!((note.stage, note.holds_at), (Stage::Attack, 136));
    assert_eq!(note.level, sid.voices[0].envelope.level);
    assert!(note.holds);
    run(&mut sid, 200_000);
    let note = sid.note(0).unwrap();
    assert_eq!((note.stage, note.level), (Stage::Decay, 136));
    assert_eq!(sid.note(1), Err(Silence::Over));
}

#[test]
fn follows_a_note_to_its_end() {
    let mut sid = chip(&CONCERT_PITCH);
    run(&mut sid, 200_000);
    // The program lets go.
    sid.voices[0].envelope.held = false;
    sid.voices[0].envelope.held_for = 0;
    run(&mut sid, 5);
    let note = sid.note(0).unwrap();
    assert_eq!((note.stage, note.holds), (Stage::Release, false));
    run(&mut sid, 400_000);
    assert_eq!(sid.note(0), Err(Silence::Over));
}

#[test]
fn says_why_a_voice_is_silent() {
    // Each of these changes something about a note that would play.
    let why = |voice: usize, changes: &[(usize, u8)]| {
        let mut writes = vec![(0, 0x44), (1, 0x1D), (3, 8), (5, 0), (6, 0xF0), (4, 0x41)];
        for write in &mut writes {
            write.0 += voice * 7;
        }
        writes.extend(changes);
        let mut sid = chip(&writes);
        run(&mut sid, 10_000);
        sid.note(voice).err()
    };
    assert_eq!(why(0, &[]), None);
    assert_eq!(why(0, &[(4, 0x01)]), Some(Silence::NoWave));
    assert_eq!(why(0, &[(4, 0x49)]), Some(Silence::Stopped));
    assert_eq!(why(0, &[(0, 0), (1, 0)]), Some(Silence::Still));
    assert_eq!(why(0, &[(3, 0)]), Some(Silence::Flat));
    // With another wave, a pulse that is always high lets it through.
    assert_eq!(why(0, &[(3, 0), (4, 0x51)]), None);
    assert_eq!(why(0, &[(0x18, 0x10)]), Some(Silence::Quiet));
    assert_eq!(why(VOICE3, &[(0x18, 0x8F)]), Some(Silence::Off));
    assert_eq!(why(0, &[(0x18, 0x8F)]), None, "only the third can be");
    assert_eq!(why(0, &[(0x17, 1)]), Some(Silence::Filtered));
    assert_eq!(why(0, &[(0x17, 1), (0x18, 0x1F)]), None);
    // Going through the filter switches the third voice on again.
    assert_eq!(why(VOICE3, &[(0x17, 4), (0x18, 0x9F)]), None);
    assert_eq!(why(0, &[(6, 0)]), Some(Silence::Faded));
    assert_eq!(why(0, &[(4, 0xA1)]), Some(Silence::Stuck));
}

#[test]
fn a_note_below_the_level_it_should_hold_only_fades() {
    let mut sid = chip(&CONCERT_PITCH);
    run(&mut sid, 200_000);
    assert!(sid.note(0).unwrap().holds);
    sid.registers[6] = 0xF0;
    assert!(!sid.note(0).unwrap().holds);
    run(&mut sid, 2_000_000);
    assert_eq!(sid.note(0), Err(Silence::Faded));
}

/// Numbers that look random, and are the same every time.
fn numbers() -> impl FnMut() -> u8 {
    let mut state = 1u32;
    move || {
        state = state.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (state >> 16) as u8
    }
}

/// Whatever is in the chip, a voice that says it plays goes round as often as it says, and one
/// that says it is silent adds nothing to what is heard.
#[test]
fn notes_are_what_is_heard() {
    const CYCLES: u32 = 60_000;
    let mut next = numbers();
    let (mut played, mut silent) = (0, 0);
    for _ in 0..300 {
        let mut sid = Sid::default();
        for (register, value) in sid.registers.iter_mut().enumerate() {
            *value = next();
            if register % 7 == 4 && register < 21 {
                // Mostly one wave, and only now and then held at its start.
                *value &= [0x15, 0x25, 0x45, 0x85, 0xFD][next() as usize % 5];
            }
        }
        // Loudness stands still, so that nothing changes on the way.
        for voice in &mut sid.voices {
            voice.envelope.level = if next() < 200 { next() } else { 0 };
            voice.envelope.held = next() < 128;
            voice.envelope.ended = true;
        }
        run(&mut sid, 1);
        for voice in 0..3 {
            let note = sid.note(voice);
            let how = sid.registers[voice * 7 + 4];
            let mut alone = [true; 8];
            alone[voice] = false;
            let what = format!("voice {voice}, {:02X?}: {note:?}", sid.registers);

            let mut sid = sid.clone();
            let mut heard = Vec::new();
            let stands = how & 0x08 != 0 || sid.registers[voice * 7..voice * 7 + 2] == [0, 0];
            // The voice before turns a triangle over even if that stands still.
            let moving = if stands { (voice + 2) % 3 } else { voice };
            let mut rounds = 0;
            for _ in 0..CYCLES {
                let before = sid.voices[moving].phase;
                sid.tick();
                rounds += (sid.voices[moving].phase < before) as u32;
                heard.push(sid.mix(alone, &mut Default::default()));
            }
            let Ok(note) = note else {
                silent += 1;
                assert!(heard.windows(2).all(|pair| pair[0] == pair[1]), "{what}");
                continue;
            };
            played += 1;
            assert_eq!(note.level, sid.voices[voice].envelope.level, "{what}");
            assert_eq!(note.hertz.is_none(), how & 0x80 != 0, "{what}");
            if let Some(hertz) = note.hertz {
                let expected = hertz * CYCLES as f32 / CYCLES_PER_SECOND as f32;
                assert!((rounds as f32 - expected).abs() <= 2.0, "{rounds} {what}");
            }
        }
    }
    assert!(
        played > 200 && silent > 200,
        "{played} played, {silent} silent"
    );
}

/// One wave that another starts over comes round as often as that one.
#[test]
fn a_wave_started_over_has_the_others_pitch() {
    // The first voice follows the third, which takes 4,096 cycles for a wave.
    let mut sid = chip(&[
        (1, 0x37),
        (6, 0xF0),
        (4, 0x23),
        (15, 0x10),
        (20, 0xF0),
        (18, 0x21),
    ]);
    run(&mut sid, 10_000);
    let hertz = sid.note(0).unwrap().hertz.unwrap();
    assert!((hertz - CYCLES_PER_SECOND as f32 / 4_096.0).abs() < 0.01);
    let mut waves = Vec::new();
    for _ in 0..12_288 {
        sid.tick();
        waves.push(sid.voices[0].wave);
    }
    assert_eq!(waves[..4_096], waves[4_096..8_192]);
    assert_ne!(waves[..2_048], waves[2_048..4_096]);
}

/// A program at `$C000`.
fn running(program: &[u8]) -> C64 {
    let mut c64 = C64::new(Roms::default());
    c64.load(0xC000, program).unwrap();
    c64.cpu.jump_to(0xC000);
    c64
}

#[test]
fn remembers_who_told_it_what() {
    // LDX #$0F, STX $D418, INC $D418, STX $D020
    let mut c64 = running(&[
        0xA2, 0x0F, 0x8E, 0x18, 0xD4, 0xEE, 0x18, 0xD4, 0x8E, 0x20, 0xD0,
    ]);
    c64.cpu.cycles = 0;
    for _ in 0..4 {
        c64.step_instruction();
    }
    c64.bus_write(0xD404, 0x11);
    let writes: Vec<_> = c64.sid.writes.iter().collect();
    let shown: Vec<_> = writes
        .iter()
        .map(|it| (it.cycle, it.instruction, it.address, it.value))
        .collect();
    // INC reads the last thing on the chip's wires, writes that back, then writes one more.
    assert_eq!(
        shown,
        [
            (5, Some(0xC002), 0xD418, 0x0F),
            (10, Some(0xC005), 0xD418, 0x0F),
            (11, Some(0xC005), 0xD418, 0x10),
            (16, None, 0xD404, 0x11),
        ]
    );
}

#[test]
fn keeps_only_the_latest_writes() {
    // INC $D400, JMP $C000
    let mut c64 = running(&[0xEE, 0x00, 0xD4, 0x4C, 0x00, 0xC0]);
    c64.run_cycles(10_000);
    assert_eq!(c64.sid.writes.len(), 64);
    let latest = c64.sid.writes.back().unwrap().cycle;
    assert!(c64.cpu.cycles - latest < 10);
    c64.sid.most_writes = 3;
    c64.run_cycles(10);
    assert_eq!(c64.sid.writes.len(), 3);
    // They tell what led up to a reset.
    c64.reset();
    assert_eq!((c64.sid.writes.len(), c64.sid.most_writes), (3, 3));
}

/// Writing where memory is showing instead of the chips tells it nothing.
#[test]
fn memory_under_the_chip_is_not_the_chip() {
    // LDX #$2F, STX $00, LDA #$34, STA $01, STA $D418
    let mut c64 = running(&[
        0xA2, 0x2F, 0x86, 0x00, 0xA9, 0x34, 0x85, 0x01, 0x8D, 0x18, 0xD4,
    ]);
    for _ in 0..5 {
        c64.step_instruction();
    }
    assert!(c64.sid.writes.is_empty());
    assert_eq!(c64.ram[0xD418], 0x34);
}
