//! What the sound chip plays, against published descriptions of the real one. Programs written for
//! the real computer check more of it: see `vice_sound.rs` and `against_vice.rs`.

mod common;

use common::octaves;
use emu6502_c64::machine::{Debugger, History};
use emu6502_c64::sid::{Sid, Stage};
use emu6502_c64::{Machine, Roms, C64, CYCLES_PER_SECOND};

/// The three voices' registers begin here.
const VOICES: [u16; 3] = [0xD400, 0xD407, 0xD40E];
const TRIANGLE: u8 = 0x11;
const SAWTOOTH: u8 = 0x21;
const PULSE: u8 = 0x41;
const NOISE: u8 = 0x81;

/// A C64 going round in a circle, with the volume up and these written to its sound chip.
fn playing(writes: &[(u16, u8)]) -> C64 {
    let mut c64 = C64::new(Roms::default());
    c64.load(0x1000, &[0x4C, 0x00, 0x10]).unwrap(); // JMP $1000
    c64.cpu.jump_to(0x1000);
    c64.bus_write(0xD418, 0x0F);
    for &(address, value) in writes {
        c64.bus_write(address, value);
    }
    c64
}

/// A note at full loudness on one voice.
fn note(voice: usize, pitch: u16, control: u8) -> [(u16, u8); 5] {
    let [low, high] = pitch.to_le_bytes();
    let first = VOICES[voice];
    [
        (first, low),
        (first + 1, high),
        (first + 3, 0x08), // Half of each pulse is high
        (first + 6, 0xF0),
        (first + 4, control),
    ]
}

/// The voice's wave at every cycle.
fn waves(c64: &mut C64, voice: usize, cycles: u64) -> Vec<u16> {
    let tick = |_| {
        c64.tick();
        c64.sid.voices[voice].wave
    };
    (0..cycles).map(tick).collect()
}

/// How often it goes from the lower half to the upper half in a second.
fn waves_a_second(c64: &mut C64, voice: usize) -> usize {
    let waves = waves(c64, voice, CYCLES_PER_SECOND);
    let pairs = waves.windows(2);
    pairs
        .filter(|pair| pair[0] < 0x800 && pair[1] >= 0x800)
        .count()
}

/// A tenth of a second to settle, then this many samples.
fn listen(c64: &mut C64, count: usize) -> Vec<i16> {
    c64.sound.enabled = true;
    c64.sound.limit = count;
    c64.run_cycles(CYCLES_PER_SECOND / 10 + CYCLES_PER_SECOND * count as u64 / 48_000);
    c64.sound.samples.iter().copied().collect()
}

#[test]
fn each_wave_plays_concert_pitch() {
    for voice in 0..3 {
        for control in [TRIANGLE, SAWTOOTH, PULSE] {
            let mut c64 = playing(&note(voice, 7_492, control));
            let hertz = waves_a_second(&mut c64, voice);
            assert!(hertz.abs_diff(440) <= 1, "{control:02X} plays {hertz}");
        }
    }
}

#[test]
fn a_wave_has_its_shape() {
    // 4,096 a cycle goes round in 4,096 cycles, a step for each.
    let shape = |control| {
        let mut c64 = playing(&note(0, 0x1000, control));
        c64.sid.voices[0].phase = 0xFF_F000;
        waves(&mut c64, 0, 4_096)
    };
    let sawtooth = shape(SAWTOOTH);
    assert!((0..4_096).all(|at| sawtooth[at] == at as u16));
    let triangle = shape(TRIANGLE);
    assert_eq!(triangle[0], 0);
    assert_eq!(triangle[1_024], 2_048);
    assert_eq!(triangle[2_047..2_050], [4_094, 4_094, 4_092]);
    assert_eq!(triangle[4_095], 0);
    // The pulse is a cycle late.
    let pulse = shape(PULSE);
    assert!(pulse[1..2_049].iter().all(|&wave| wave == 0));
    assert!(pulse[2_049..].iter().all(|&wave| wave == 0xFFF));
}

#[test]
fn a_pulse_can_be_any_width() {
    for (width, high) in [(0x000, 4_096), (0x400, 3_072), (0xC00, 1_024), (0xFFF, 1)] {
        let mut c64 = playing(&note(1, 0x1000, PULSE));
        let [low, top] = u16::to_le_bytes(width);
        c64.bus_write(0xD409, low);
        c64.bus_write(0xD40A, top);
        c64.run_cycles(4);
        let waves = waves(&mut c64, 1, 4_096);
        assert_eq!(waves.iter().filter(|&&wave| wave > 0).count(), high);
    }
}

#[test]
fn programs_roll_dice_with_noise() {
    // LDX #0, then LDA $D41B, STA $2000,X, INX, BNE
    let code = [0xA2, 0, 0xAD, 0x1B, 0xD4, 0x9D, 0, 0x20, 0xE8, 0xD0, 0xF7];
    let mut c64 = playing(&note(2, 0xFFFF, NOISE));
    c64.load(0x1000, &code).unwrap();
    c64.cpu.jump_to(0x1000);
    c64.run_cycles(256 * 20);
    let mut dice = c64.ram[0x2000..0x2100].to_vec();
    dice.sort_unstable();
    assert!(dice[0] < 8 && dice[255] > 247);
    dice.dedup();
    assert!(dice.len() > 100, "only {} different numbers", dice.len());
}

#[test]
fn one_voice_can_start_anothers_wave_over() {
    let mut writes = note(0, 0x5000, SAWTOOTH).to_vec();
    writes.extend(note(1, 0x7300, SAWTOOTH | 0x02));
    let mut c64 = playing(&writes);
    let mut restarts = 0;
    for _ in 0..10_000 {
        let before = c64.sid.voices.map(|voice| voice.phase);
        c64.tick();
        let after = c64.sid.voices.map(|voice| voice.phase);
        if before[0] < 0x80_0000 && after[0] >= 0x80_0000 {
            assert_eq!(after[1], 0);
            restarts += 1;
        }
    }
    assert!((11..=13).contains(&restarts), "{restarts}");
}

#[test]
fn one_voice_can_turn_anothers_triangle_over() {
    let mut writes = note(2, 0x0300, SAWTOOTH).to_vec();
    writes.extend(note(0, 0x1000, TRIANGLE | 0x04));
    let mut c64 = playing(&writes);
    c64.run_cycles(4);
    let mut turned = 0;
    for _ in 0..50_000 {
        c64.tick();
        let [first, _, third] = c64.sid.voices;
        let climbs = first.phase >= 0x80_0000;
        let up = (first.phase >> 11 & 0xFFE) as u16;
        let is_turned = third.phase < 0x80_0000;
        turned += is_turned as u32;
        let expected = if climbs != is_turned { up ^ 0xFFE } else { up };
        assert_eq!(first.wave & 0xFFE, expected);
    }
    assert!((15_000..35_000).contains(&turned));
}

#[test]
fn programs_read_the_third_voice_and_whatever_was_last_on_the_wires() {
    let mut c64 = playing(&note(2, 0x1234, SAWTOOTH));
    c64.run_cycles(5_000);
    let third = c64.sid.voices[2];
    assert_eq!(c64.peek(0xD41B), (third.wave >> 4) as u8);
    assert_eq!(c64.peek(0xD41C), third.envelope.shown);
    assert_eq!(c64.bus_read(0xD419), 0xFF, "no paddles");

    c64.bus_write(0xD400, 0x5A);
    assert_eq!(c64.bus_read(0xD400), 0x5A);
    assert_eq!(
        c64.bus_read(0xD407),
        0x5A,
        "it is on the wires, not in there"
    );
    c64.run_cycles(100_000);
    assert_eq!(c64.bus_read(0xD407), 0);
    // It shows at 32 places.
    assert_eq!(c64.peek(0xD5FC), c64.peek(0xD41C));
}

#[test]
fn a_note_rises_falls_and_holds() {
    let mut writes = note(0, 0x1000, SAWTOOTH).to_vec();
    writes.splice(3..4, [(0xD405, 0x22), (0xD406, 0x83)]);
    let mut c64 = playing(&writes);
    let mut levels = vec![];
    for _ in 0..100_000 {
        c64.tick();
        levels.push(c64.sid.voices[0].envelope.level);
    }
    let top = levels.iter().position(|&level| level == 255).unwrap();
    // 63 cycles for each step
    assert!(top.abs_diff(255 * 63) < 70, "{top}");
    assert!(levels[..top].is_sorted());
    assert!(levels[top..].is_sorted_by(|one, next| one >= next));
    assert_eq!(levels.last(), Some(&0x88));
    let holds_from = levels.iter().rposition(|&level| level == 0x89).unwrap();
    assert!((holds_from - top).abs_diff(119 * 63) < 70);

    // Let go, and it fades to nothing and stays there.
    c64.bus_write(0xD404, SAWTOOTH & !1);
    c64.run_cycles(100_000);
    let envelope = c64.sid.voices[0].envelope;
    assert_eq!((envelope.level, envelope.stage), (0, Stage::Release));
    assert!(envelope.ended);
}

#[test]
fn a_fade_gets_slower_as_it_gets_quieter() {
    let mut c64 = playing(&note(0, 0x1000, SAWTOOTH));
    c64.run_cycles(20_000);
    c64.bus_write(0xD404, SAWTOOTH & !1); // 9 cycles a step
    let mut reached = [0; 256];
    for cycle in 0..60_000 {
        c64.tick();
        let level = c64.sid.voices[0].envelope.level as usize;
        if reached[level] == 0 {
            reached[level] = cycle;
        }
    }
    let each = |from: usize, to: usize| (reached[to] - reached[from]) as usize / (from - to);
    assert_eq!(each(254, 93), 9);
    assert_eq!(each(92, 54), 18);
    assert_eq!(each(53, 26), 36);
    assert_eq!(each(25, 14), 72);
    assert_eq!(each(13, 6), 144);
    assert_eq!(each(5, 0), 270);
}

/// How many cycles a note takes to reach a level of 100, if it starts just after a slow
/// fade has counted this far.
fn rises_after(timer: u16) -> u64 {
    let mut c64 = playing(&note(0, 0x1000, SAWTOOTH & !1));
    c64.sid.voices[0].envelope.timer = timer;
    c64.bus_write(0xD404, SAWTOOTH);
    let start = c64.cpu.cycles;
    while c64.sid.voices[0].envelope.level < 100 {
        c64.tick();
    }
    c64.cpu.cycles - start
}

#[test]
fn a_note_can_start_late() {
    let normal = rises_after(0);
    assert!((900..930).contains(&normal), "{normal}");
    // The timer is past 9 already, so it has to go all the way round.
    let late = rises_after(20);
    assert!((32_000..33_700).contains(&(late - normal + 20)), "{late}");
}

#[test]
fn two_waves_at_once_are_mostly_silent() {
    let loudest = |control| {
        let mut c64 = playing(&note(0, 0x1000, control));
        c64.bus_write(0xD403, 0); // The pulse is always high
        c64.run_cycles(4);
        *waves(&mut c64, 0, 4_096).iter().max().unwrap()
    };
    // What a real chip shows, in the recordings of VICE's test programs, in 256 steps
    assert_eq!(loudest(SAWTOOTH | TRIANGLE) >> 4, 0x3F);
    assert_eq!(loudest(PULSE | TRIANGLE) >> 4, 0xFF);
    assert_eq!(loudest(PULSE | SAWTOOTH) >> 4, 0x7F);
}

#[test]
fn noise_dies_when_mixed_with_another_wave() {
    let mut c64 = playing(&note(0, 0xFFFF, NOISE | SAWTOOTH));
    c64.run_cycles(20_000);
    c64.bus_write(0xD404, NOISE);
    assert!(waves(&mut c64, 0, 5_000).iter().all(|&wave| wave == 0));
    // Holding the wave at its start for a while brings it back.
    c64.bus_write(0xD404, NOISE | 0x08);
    c64.run_cycles(200_000);
    c64.bus_write(0xD404, NOISE);
    assert!(waves(&mut c64, 0, 5_000).iter().any(|&wave| wave > 0));
}

#[test]
fn the_volume_and_each_voice_can_be_heard() {
    let loudness = |c64: &mut C64| octaves(&listen(c64, 4_096))[0];
    let mut c64 = playing(&[]);
    assert!(loudness(&mut c64) < 0.0, "silence");
    for voice in 0..3 {
        let mut c64 = playing(&note(voice, 7_492, SAWTOOTH));
        let full = loudness(&mut c64);
        assert!(full > 50.0);
        c64.bus_write(0xD418, 0x07);
        let half = full - loudness(&mut c64);
        assert!((half - 6.6).abs() < 0.3, "{half}");
        c64.sound.muted[voice] = true;
        assert!(loudness(&mut c64) < 0.0, "muted");
    }
    // Programs that only read the third voice can switch off its sound.
    let mut c64 = playing(&note(2, 7_492, SAWTOOTH));
    c64.bus_write(0xD418, 0x8F);
    assert!(loudness(&mut c64) < 0.0);
}

#[test]
fn a_recording_plays_through_the_volume() {
    // 8,000 times a second, 16 to each wave: 500 waves a second.
    let mut c64 = playing(&[]);
    c64.sound.enabled = true;
    for step in 0..8_000 {
        let volume = 7.5 + 7.5 * (step as f64 * std::f64::consts::TAU / 16.0).sin();
        c64.bus_write(0xD418, volume.round() as u8);
        c64.run_cycles(CYCLES_PER_SECOND / 8_000);
    }
    let samples: Vec<i16> = c64
        .sound
        .samples
        .iter()
        .copied()
        .skip(4_096)
        .take(8_192)
        .collect();
    let octaves = octaves(&samples);
    assert!(octaves[4] > 50.0, "{octaves:.0?}");
    assert!(octaves[4] > octaves[3] + 40.0 && octaves[4] > octaves[5] + 20.0);
}

/// Noise on the first voice, through the filter.
fn filtered_noise(edge: u8, how: u8) -> C64 {
    let mut writes = note(0, 0xFFFF, NOISE).to_vec();
    writes.extend([(0xD416, edge), (0xD417, 0x01), (0xD418, how)]);
    playing(&writes)
}

/// How strong noise is around some pitches, a little to each side.
fn around(c64: &mut C64, pitches: [f64; 6]) -> [f64; 6] {
    const COUNT: usize = 65_536;
    let notes = common::notes(&listen(c64, COUNT));
    pitches.map(|pitch| {
        let at = |hertz: f64| (hertz * COUNT as f64 / 48_000.0) as usize;
        let near = &notes[at(pitch * 0.93)..at(pitch * 1.07)];
        10.0 * (near.iter().sum::<f64>() / near.len() as f64).log10()
    })
}

#[test]
fn the_filter_takes_away_high_or_low_notes() {
    let edge = filtered_noise(0x40, 0).sid.filter_edge() as f64;
    let pitches = [0.125, 0.25, 0.5, 1.0, 2.0, 4.0].map(|part| part * edge);
    let dry = around(&mut playing(&note(0, 0xFFFF, NOISE)), pitches);
    let quieter = |how| {
        let wet = around(&mut filtered_noise(0x40, how), pitches);
        let quieter = [0, 1, 2, 3, 4, 5].map(|at| dry[at] - wet[at]);
        println!("{how:02X}: {quieter:.1?}");
        // Which is what the chip says about itself
        let sid = filtered_noise(0x40, how).sid;
        for (pitch, quieter) in pitches.into_iter().zip(quieter) {
            let says = -10.0 * sid.filter_passes(pitch as f32).log10() as f64;
            // The gap between low and high is deeper than noise around it can show.
            let near = (says - quieter).abs() < 1.5 || says.min(quieter) > 25.0;
            assert!(near, "{pitch}: {says} {quieter}");
        }
        quieter
    };
    // Everything loses a little. Past the edge it is 12 dB more for each octave.
    let near = |one: f64, other: f64| (one - other).abs() < 1.5;
    let low = quieter(0x1F);
    let lost = low[0];
    assert!(near(low[1], lost) && near(low[3], lost + 3.0));
    assert!(near(low[4], lost + 12.0) && near(low[5], lost + 24.0));
    let high = quieter(0x4F);
    assert!(near(high[5], lost) && near(high[3], lost + 3.0));
    assert!(near(high[2], lost + 12.0) && near(high[1], lost + 24.0));
    let middle = quieter(0x2F);
    assert!(middle[3] + 5.0 < middle[1] && middle[3] + 5.0 < middle[5]);
    // All three together let most of everything through, and low with high leave a gap between.
    quieter(0x7F);
    let gap = quieter(0x5F);
    assert!(gap[3] > gap[1] + 15.0 && gap[3] > gap[5] + 15.0);
    // Strong makes what is at the edge louder than the rest.
    let mut strong = filtered_noise(0x40, 0x1F);
    strong.bus_write(0xD417, 0xF1);
    let strong = around(&mut strong, pitches);
    assert!(dry[3] - strong[3] + 4.0 < dry[0] - strong[0]);
}

#[test]
fn opening_the_filter_makes_a_note_brighter_without_a_click() {
    let mut writes = note(0, 1_000, SAWTOOTH).to_vec();
    writes.extend([(0xD416, 0), (0xD417, 0x01), (0xD418, 0x1F)]);
    let mut c64 = playing(&writes);
    let dark = octaves(&listen(&mut c64, 8_192));
    c64.sound.limit = 48_000;
    c64.sound.samples.clear();
    for edge in 0..200 {
        c64.bus_write(0xD416, edge);
        c64.run_cycles(4_000);
    }
    // A click would be a bigger jump between two samples than the open wave has itself.
    let jump = |samples: &[i16]| {
        let jumps = samples.windows(2).map(|two| two[1].abs_diff(two[0]));
        jumps.max().unwrap()
    };
    let opening: Vec<i16> = c64.sound.samples.iter().copied().collect();
    let open = listen(&mut c64, 8_192);
    assert!(jump(&opening) as f64 <= jump(&open) as f64 * 1.1);
    let open = octaves(&open);
    assert!(open[7] > dark[7] + 20.0);
}

#[test]
fn high_notes_are_clean() {
    // This pitch goes round in exactly 512 cycles, so what isn't part of it is our fault.
    const COUNT: usize = 8_192;
    let pitch = CYCLES_PER_SECOND as f64 / 512.0;
    for control in [SAWTOOTH, PULSE, TRIANGLE] {
        let samples = listen(&mut playing(&note(0, 0x8000, control)), COUNT);
        let notes = common::notes(&samples);
        let (mut real, mut wrong) = (0.0, 0.0);
        for (at, power) in notes.iter().enumerate() {
            let hertz = at as f64 * 48_000.0 / COUNT as f64;
            let away = (hertz - (hertz / pitch).round() * pitch).abs();
            if hertz > 16_000.0 {
                break;
            } else if away < 30.0 {
                real += power;
            } else {
                wrong += power;
            }
        }
        let quieter = 10.0 * f64::log10(real / wrong);
        println!("{control:02X}: {quieter:.1} dB");
        assert!(
            quieter > 60.0,
            "{control:02X}: only {quieter:.1} dB quieter"
        );
    }
}

#[test]
fn listening_changes_nothing() {
    let mut writes = note(0, 7_492, SAWTOOTH).to_vec();
    writes.extend(note(2, 3_000, NOISE));
    writes.extend([(0xD416, 0x40), (0xD417, 0xF5), (0xD418, 0x3F)]);
    let mut silent = playing(&writes);
    let mut heard = silent.clone();
    heard.sound.enabled = true;
    heard.sound.muted[0] = true;
    let mut again = heard.clone();
    for c64 in [&mut silent, &mut heard, &mut again] {
        c64.run_cycles(CYCLES_PER_SECOND);
    }
    assert!(
        heard.sound == again.sound,
        "the same start gives the same samples"
    );
    assert!(!heard.sound.samples.is_empty());
    heard.sound = silent.sound.clone();
    assert!(heard == silent);
}

#[test]
fn going_back_adds_no_samples() {
    let mut c64 = playing(&filtered_note());
    c64.sound.enabled = true;
    c64.sound.muted[1] = true;
    let (mut history, mut debugger) = (History::default(), Debugger::default());
    history.run(&mut debugger, &mut c64, 20_000);
    let before = c64.sound.clone();
    let cycles = c64.cpu.cycles;
    assert_eq!(history.back(&mut debugger, &mut c64, 100), 100);
    assert!(c64.cpu.cycles < cycles);
    assert!(c64.sound == before);
}

fn filtered_note() -> Vec<(u16, u8)> {
    let mut writes = note(0, 7_492, SAWTOOTH).to_vec();
    writes.extend([(0xD417, 0x01), (0xD418, 0x1F)]);
    writes
}

#[test]
fn a_pitch_changed_by_hand_is_heard() {
    let mut c64 = playing(&note(0, 7_492, SAWTOOTH));
    c64.poke(0xD401, c64.sid.registers[1] * 2);
    c64.poke(0xD400, 0);
    assert!(waves_a_second(&mut c64, 0).abs_diff(872) <= 2);
}

#[test]
fn the_waves_ahead_are_the_ones_that_come() {
    let mut c64 = playing(&note(1, 7_492, TRIANGLE));
    c64.run_cycles(5_000);
    let ahead = c64.levels_ahead(7, 50);
    for levels in ahead {
        assert_eq!(levels, c64.sid.levels());
        c64.run_cycles(7);
    }
}

#[test]
fn reset_silences_it() {
    let mut c64 = playing(&note(0, 7_492, SAWTOOTH));
    c64.run_cycles(20_000);
    c64.reset();
    c64.run_cycles(20_000);
    assert_eq!(c64.sid.registers, [0; 32]);
    assert_eq!(c64.sid.levels(), [0; 8]);
}

#[test]
fn it_goes_on_whatever_is_in_it() {
    let mut c64 = playing(&filtered_note());
    c64.sound.enabled = true;
    let survives = |change: &dyn Fn(&mut Sid)| {
        let mut c64 = c64.clone();
        change(&mut c64.sid);
        c64.run_cycles(3_000);
    };
    for control in 0..=255 {
        survives(&|sid| {
            for voice in &mut sid.voices {
                voice.phase = u32::MAX;
                voice.noise = u32::MAX;
                voice.wave = u16::MAX;
                voice.noise_moving = 255;
                voice.held_at_start = u32::MAX;
            }
            sid.registers = [control; 32];
        });
        survives(&|sid| {
            let envelope = &mut sid.voices[0].envelope;
            envelope.timer = u16::MAX - control as u16;
            envelope.held_for = control;
            envelope.slowed = control;
            envelope.slowed_by = control;
            envelope.steps_in = control;
            envelope.acts_in = control;
        });
    }
    for value in [i64::MIN, -1, i64::MAX] {
        c64.sound.chip_filter.low = value;
        c64.sound.chip_filter.middle = value;
        c64.run_cycles(3_000);
    }
}
