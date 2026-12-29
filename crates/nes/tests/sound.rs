//! What the sound chip plays, against published descriptions of the real one.
//! Programs written for the real console check more of it: see `suites.rs`.

mod common;

use common::running;
use emu6502_nes::apu::mix;
use emu6502_nes::machine::{Machine, Stop};
use emu6502_nes::{Nes, CYCLES_PER_SECOND};

const PULSE1: usize = 0;
const PULSE2: usize = 1;
const TRIANGLE: usize = 2;
const NOISE: usize = 3;
const RECORDING: usize = 4;

/// A quarter of a picture, near enough. The chip fades notes this often.
const QUARTER: u64 = 7_457;

/// An NES going round in a circle, with these written to its sound chip.
fn playing(writes: &[(u16, u8)]) -> Nes {
    let mut nes = running(&[0x4C, 0x00, 0x80]); // JMP $8000
    for &(address, value) in writes {
        nes.bus_write(address, value);
    }
    nes
}

/// The voice's level at every cycle.
fn levels(nes: &mut Nes, voice: usize, cycles: u64) -> Vec<u8> {
    let tick = |_| {
        nes.tick();
        nes.apu.levels()[voice]
    };
    (0..cycles).map(tick).collect()
}

/// The levels one after another, and how many cycles each lasted. The first and
/// last may have been cut short.
fn runs(levels: &[u8]) -> Vec<(u8, usize)> {
    let same = levels.chunk_by(|one, next| one == next);
    same.map(|run| (run[0], run.len())).collect()
}

/// How often it goes from silent to not in a second.
fn waves_a_second(nes: &mut Nes, voice: usize) -> usize {
    let levels = levels(nes, voice, CYCLES_PER_SECOND);
    let starts = levels.windows(2).filter(|pair| pair[0] == 0 && pair[1] > 0);
    starts.count()
}

/// The loudest it gets in each quarter of a picture.
fn volumes(nes: &mut Nes, voice: usize, quarters: usize) -> Vec<u8> {
    let loudest = |_| *levels(nes, voice, QUARTER).iter().max().unwrap();
    (0..quarters).map(loudest).collect()
}

#[test]
fn a_pulse_plays_concert_pitch() {
    let mut nes = playing(&[(0x4015, 1), (0x4000, 0xBF), (0x4002, 253), (0x4003, 0)]);
    assert!(waves_a_second(&mut nes, PULSE1).abs_diff(440) <= 1);
    // The triangle has 32 steps where a pulse has 16 halves, so it is an octave
    // lower.
    let mut nes = playing(&[(0x4015, 4), (0x4008, 0xFF), (0x400A, 253), (0x400B, 0)]);
    assert!(waves_a_second(&mut nes, TRIANGLE).abs_diff(220) <= 1);
}

#[test]
fn a_pulse_has_four_shapes() {
    for (shape, high, low) in [(0, 1, 7), (1, 2, 6), (2, 4, 4), (3, 6, 2)] {
        let mut nes = playing(&[
            (0x4015, 2),
            (0x4004, shape << 6 | 0x3F),
            (0x4006, 99),
            (0x4007, 0),
        ]);
        let levels = levels(&mut nes, PULSE2, 10_000);
        let runs = runs(&levels);
        // Each of its 8 steps lasts 100 of the pulse's own ticks, of 2 cycles.
        for &(level, cycles) in &runs[1..runs.len() - 1] {
            let steps = if level == 15 { high } else { low };
            assert_eq!(cycles, steps * 200, "shape {shape} at level {level}");
        }
    }
}

#[test]
fn the_triangle_goes_down_and_up() {
    let mut nes = playing(&[(0x4015, 4), (0x4008, 0xFF), (0x400A, 99), (0x400B, 0)]);
    let levels = levels(&mut nes, TRIANGLE, 20_000);
    let runs = runs(&levels);
    let start = runs.iter().skip(1).position(|run| run.0 == 15).unwrap() + 1;
    let wave: Vec<u8> = runs[start..start + 31].iter().map(|run| run.0).collect();
    let expected: Vec<u8> = (0..15).rev().chain(1..=15).collect();
    assert_eq!(wave[1..], expected[..]);
    // It stays at the top and at the bottom for two steps of 100 cycles.
    for &(level, cycles) in &runs[start..start + 31] {
        let steps = if level == 0 || level == 15 { 2 } else { 1 };
        assert_eq!(cycles, steps * 100, "level {level}");
    }
}

#[test]
fn the_triangle_stops_where_it_is() {
    let mut nes = playing(&[(0x4015, 4), (0x4008, 0xFF), (0x400A, 99), (0x400B, 0)]);
    let stop = nes.run_until(10_000, |nes| nes.apu.levels()[TRIANGLE] == 7);
    assert_eq!(stop, Stop::Condition);
    nes.bus_write(0x4015, 0);
    assert!(levels(&mut nes, TRIANGLE, 5_000).iter().all(|&it| it == 7));
}

#[test]
fn the_triangle_has_a_second_timer() {
    let ends_after = |control: u8| {
        let mut nes = playing(&[
            (0x4017, 0xC0), // Start its pattern over
            (0x4015, 4),
            (0x4008, control),
            (0x400A, 99),
            (0x400B, 0x08), // The longest note
        ]);
        let runs = runs(&levels(&mut nes, TRIANGLE, 400_000));
        let (_, still) = runs.last().unwrap();
        (400_000 - still) as u64
    };
    let six = ends_after(6);
    assert!((5 * QUARTER..7 * QUARTER).contains(&six), "{six}");
    let twenty = ends_after(20);
    assert!((18 * QUARTER..26 * QUARTER).contains(&twenty), "{twenty}");
    // With the top bit set it starts over all the time.
    let held = ends_after(0x86);
    assert!(held > 390_000, "{held}");
}

#[test]
fn noise_repeats_after_32767_steps_or_93() {
    for (mode, expected) in [(0x00, 32_767), (0x80, 93)] {
        let mut nes = playing(&[(0x4015, 8), (0x400C, 0x3F), (0x400E, mode), (0x400F, 0)]);
        nes.run_cycles(4);
        let start = nes.apu.noise;
        // The fastest noise takes a step every 4 cycles.
        let steps = (1..40_000).find(|_| {
            nes.run_cycles(4);
            nes.apu.noise == start
        });
        assert_eq!(steps, Some(expected));
    }
}

#[test]
fn noise_has_sixteen_speeds() {
    let speeds = [
        4, 8, 16, 32, 64, 96, 128, 160, 202, 254, 380, 508, 762, 1016, 2034, 4068,
    ];
    for (number, cycles) in speeds.into_iter().enumerate() {
        let mut nes = playing(&[(0x400E, number as u8)]);
        nes.run_cycles(8_000);
        // From one step to the next.
        let mut step = || {
            let before = nes.apu.noise;
            let mut taken = 0;
            while nes.apu.noise == before && taken < 10_000 {
                nes.tick();
                taken += 1;
            }
            taken
        };
        step();
        assert_eq!(step(), cycles, "speed {number}");
    }
}

#[test]
fn noise_is_silent_or_at_its_volume() {
    let mut nes = playing(&[(0x4015, 8), (0x400C, 0x39), (0x400E, 0), (0x400F, 0)]);
    let levels = levels(&mut nes, NOISE, 100_000);
    let loud = levels.iter().filter(|&&level| level == 9).count();
    let silent = levels.iter().filter(|&&level| level == 0).count();
    assert_eq!(loud + silent, 100_000);
    assert!(loud.abs_diff(silent) < 5_000, "{loud} and {silent}");
}

#[test]
fn a_note_fades_at_the_speed_it_was_given() {
    for (voice, control, registers) in [
        (PULSE1, 0x4000, [0x4002, 0x4003]),
        (NOISE, 0x400C, [0x400E, 0x400F]),
    ] {
        for wait in [0, 2] {
            let mut nes = playing(&[
                (0x4015, 0x0F),
                (control, 0x80 | wait), // Fade, and take `wait` more quarters for each step
                (registers[0], 0x20),
                (registers[1], 0x08), // The longest note
            ]);
            let mut volumes = volumes(&mut nes, voice, 60);
            volumes.dedup();
            // It may begin partway through a quarter with the volume before.
            let start = volumes.iter().position(|&it| it == 15).unwrap();
            let expected: Vec<u8> = (0..=15).rev().collect();
            assert_eq!(volumes[start..], expected[..], "voice {voice}, {wait}");
        }
    }
}

#[test]
fn a_fade_takes_a_step_every_few_quarters() {
    let mut nes = playing(&[(0x4015, 1), (0x4000, 0x83), (0x4002, 0x20), (0x4003, 0x08)]);
    let volumes = volumes(&mut nes, PULSE1, 60);
    let at = |volume| volumes.iter().position(|&it| it == volume).unwrap();
    assert!((at(5) - at(10)).abs_diff(5 * 4) <= 1, "{volumes:?}");
}

#[test]
fn a_held_note_fades_over_and_over() {
    let mut nes = playing(&[(0x4015, 1), (0x4000, 0xA0), (0x4002, 0x20), (0x4003, 0)]);
    let volumes = volumes(&mut nes, PULSE1, 80);
    assert!(
        volumes.iter().filter(|&&it| it == 15).count() >= 4,
        "{volumes:?}"
    );
}

#[test]
fn a_note_can_keep_one_volume() {
    let mut nes = playing(&[(0x4015, 1), (0x4000, 0xB6), (0x4002, 0x20), (0x4003, 0)]);
    assert_eq!(volumes(&mut nes, PULSE1, 30), [6; 30]);
}

#[test]
fn a_new_note_starts_its_wave_over() {
    let mut nes = playing(&[(0x4015, 1), (0x4000, 0xBF), (0x4002, 0xFF), (0x4003, 1)]);
    nes.run_cycles(5_000);
    assert_ne!(nes.apu.voices[PULSE1].step, 0);
    nes.bus_write(0x4003, 1);
    assert_eq!(nes.apu.voices[PULSE1].step, 0);
}

/// The pitch a pulse has after each of its slide's first steps.
fn slide(voice: usize, how: u8, pitch: u16, steps: usize) -> Vec<u16> {
    let base = 0x4000 + voice as u16 * 4;
    let mut nes = playing(&[
        (0x4015, 3),
        (base, 0xBF),
        (base + 1, how),
        (base + 2, pitch as u8),
        (base + 3, (pitch >> 8) as u8),
    ]);
    let mut pitches = vec![pitch];
    for _ in 0..QUARTER * 2 * 40 {
        nes.tick();
        let now = nes.apu.voices[voice].period();
        if now != *pitches.last().unwrap() {
            pitches.push(now);
        }
    }
    pitches.truncate(steps + 1);
    pitches
}

#[test]
fn a_pulse_slides() {
    // Lower, by a quarter each time.
    assert_eq!(slide(PULSE1, 0x82, 0x100, 3), [0x100, 0x140, 0x190, 0x1F4]);
    // Higher, by half. The two pulses take away differently, by one.
    assert_eq!(slide(PULSE1, 0x89, 0x100, 3), [0x100, 0x7F, 0x3F, 0x1F]);
    assert_eq!(slide(PULSE2, 0x89, 0x100, 3), [0x100, 0x80, 0x40, 0x20]);
    // Not if it is switched off, or slides by nothing.
    assert_eq!(slide(PULSE1, 0x02, 0x100, 3), [0x100]);
    assert_eq!(slide(PULSE1, 0x80, 0x100, 3), [0x100]);
}

#[test]
fn a_slide_waits_between_steps() {
    let mut nes = playing(&[
        (0x4015, 1),
        (0x4000, 0xBF),
        (0x4001, 0xB4), // A sixteenth, every 4 halves of a picture
        (0x4002, 0x00),
        (0x4003, 0x01),
    ]);
    let mut changes = Vec::new();
    let mut before = nes.apu.voices[PULSE1].period();
    for cycle in 0..QUARTER * 40 {
        nes.tick();
        let now = nes.apu.voices[PULSE1].period();
        if now != before {
            changes.push(cycle);
            before = now;
        }
    }
    for pair in changes.windows(2) {
        let quarters = (pair[1] - pair[0]) as f64 / QUARTER as f64;
        assert!((quarters - 8.0).abs() < 0.1, "{quarters}");
    }
    assert!(changes.len() >= 4);
}

#[test]
fn a_pulse_that_slides_too_far_is_silent() {
    let silent = |writes: &[(u16, u8)]| {
        let mut nes = playing(writes);
        levels(&mut nes, PULSE1, 40_000).iter().all(|&it| it == 0)
    };
    let note = |slide, low, high| {
        [
            (0x4015, 1),
            (0x4000, 0xBF),
            (0x4001, slide),
            (0x4002, low),
            (0x4003, high),
        ]
    };
    assert!(!silent(&note(0x08, 0xFF, 7)));
    // The chip works out where it would slide to even with sliding off, and won't
    // play if that is too low.
    assert!(silent(&note(0x00, 0x00, 4)));
    assert!(!silent(&note(0x00, 0xFF, 3)));
    // Nor if the pitch is too high.
    assert!(silent(&note(0x08, 7, 0)));
    assert!(!silent(&note(0x08, 8, 0)));
    // A slide gets there by itself.
    let mut nes = playing(&note(0x82, 0x00, 1));
    nes.run_cycles(QUARTER * 40);
    assert!(levels(&mut nes, PULSE1, 40_000).iter().all(|&it| it == 0));
    assert!(nes.apu.voices[PULSE1].length > 0, "the note goes on");
}

#[test]
fn a_recording_moves_the_speaker_a_little_for_each_bit() {
    let mut nes = playing(&[(0x4011, 64)]);
    assert_eq!(nes.apu.levels()[RECORDING], 64);
    nes.cartridge.poke(0xC000, 0b0000_0111);
    for (address, value) in [(0x4010, 0x0F), (0x4012, 0), (0x4013, 0), (0x4015, 0x10)] {
        nes.bus_write(address, value);
    }
    let levels = levels(&mut nes, RECORDING, 2_000);
    let runs: Vec<u8> = runs(&levels).iter().map(|run| run.0).collect();
    assert_eq!(runs, [64, 66, 68, 70, 68, 66, 64, 62, 60]);
}

#[test]
fn voices_hold_each_other_down() {
    let levels = |set: &[(usize, u8)]| {
        let mut levels = [0; 8];
        for &(voice, level) in set {
            levels[voice] = level;
        }
        levels
    };
    let alone = mix(levels(&[(PULSE1, 15)]));
    let both = mix(levels(&[(PULSE1, 15), (PULSE2, 15)]));
    assert!(both > alone && both < alone * 2, "{alone} and {both}");
    assert_eq!(mix(levels(&[])), 0);
}

#[test]
fn mixes_by_the_published_formulas() {
    for level in 0..16u8 {
        for other in 0..16u8 {
            for recording in [0, 1, 50, 127] {
                let levels = [level, other, level, other, recording, 0, 0, 0];
                let pulses = 95.88 / (8128.0 / (level as f64 + other as f64) + 100.0);
                let sum = level as f64 / 8227.0 + other as f64 / 12241.0;
                let rest = 159.79 / (1.0 / (sum + recording as f64 / 22638.0) + 100.0);
                let expected = (pulses + rest) * 32_767.0;
                let actual = mix(levels);
                assert!(
                    (actual as f64 - expected).abs() < 2.0,
                    "{levels:?}: {actual}"
                );
                assert!((0..=32_767).contains(&actual));
            }
        }
    }
}

#[test]
fn every_voice_has_a_name() {
    let nes = playing(&[]);
    let names: Vec<_> = nes.voices().iter().map(|voice| voice.name).collect();
    assert_eq!(
        names,
        ["Pulse 1", "Pulse 2", "Triangle", "Noise", "Recording"]
    );
    let highest: Vec<_> = nes.voices().iter().map(|voice| voice.highest).collect();
    assert_eq!(highest, [15, 15, 15, 15, 127]);
}

/// Every voice at once, with a slide and a fade.
const TUNE: [(u16, u8); 16] = [
    (0x4015, 0x0F),
    (0x4000, 0xBF),
    (0x4001, 0x08),
    (0x4002, 253),
    (0x4003, 0),
    (0x4004, 0x64),
    (0x4005, 0xA5),
    (0x4006, 0x80),
    (0x4007, 1),
    (0x4008, 0xFF),
    (0x400A, 0x80),
    (0x400B, 1),
    (0x400C, 0x25),
    (0x400E, 5),
    (0x400F, 0),
    (0x4011, 40),
];

#[test]
fn a_second_of_sound_is_a_second_long() {
    let mut nes = playing(&TUNE);
    let sound = nes.sound_mut().expect("it has a sound chip");
    sound.enabled = true;
    nes.run_cycles(CYCLES_PER_SECOND);
    let sound = nes.sound().unwrap();
    assert!(sound.samples.len().abs_diff(48_000) <= 1);
    assert!(sound.samples.iter().any(|&sample| sample > 3_000));
}

#[test]
fn samples_hold_the_note_that_was_played() {
    let mut nes = playing(&TUNE);
    nes.sound.enabled = true;
    nes.sound.muted = [false, true, true, true, true, true, true, true];
    nes.run_cycles(CYCLES_PER_SECOND);
    let samples: Vec<i16> = nes.sound.samples.drain(..).collect();
    // Skip the start, where the wiring still has to settle.
    let rises = samples[4_800..]
        .windows(2)
        .filter(|pair| pair[0] < 0 && pair[1] >= 0);
    assert!(rises.count().abs_diff(396) <= 1, "440 in a whole second");
}

#[test]
fn listening_changes_nothing() {
    let mut quiet = playing(&TUNE);
    let mut heard = quiet.clone();
    heard.sound.enabled = true;
    heard.sound.muted[TRIANGLE] = true;
    for second in 0..60 {
        heard.sound.rate = [48_000, 44_100, 480_000][second % 3];
        quiet.run_cycles(CYCLES_PER_SECOND);
        heard.run_cycles(CYCLES_PER_SECOND);
        heard.sound.samples.clear();
    }
    assert_ne!(quiet, heard);
    heard.sound = quiet.sound.clone();
    assert_eq!(quiet, heard);
}

#[test]
fn the_same_start_gives_the_same_samples() {
    let play = || {
        let mut nes = playing(&TUNE);
        nes.sound.enabled = true;
        nes.run_cycles(200_000);
        nes.sound
    };
    assert_eq!(play(), play());
}

#[test]
fn a_new_start_keeps_what_the_app_chose() {
    let mut nes = playing(&TUNE);
    nes.sound.enabled = true;
    nes.sound.rate = 44_100;
    nes.sound.muted[NOISE] = true;
    nes.run_cycles(10_000);
    let samples = nes.sound.samples.clone();
    nes.reset();
    nes.switch_off_and_on();
    assert_eq!((nes.sound.enabled, nes.sound.rate), (true, 44_100));
    assert!(nes.sound.muted[NOISE]);
    assert_eq!(nes.sound.samples, samples, "still there to take");
}

#[test]
fn the_latest_writes_say_who_made_them() {
    // LDA #$0F, STA $4015, LDX #$21, STX $4003, and wait
    let mut nes = running(&[
        0xA9, 0x0F, 0x8D, 0x15, 0x40, 0xA2, 0x21, 0x8E, 0x03, 0x40, 0x4C, 0x0A, 0x80,
    ]);
    nes.run_cycles(100);
    let writes: Vec<_> = nes
        .apu
        .writes
        .iter()
        .map(|it| (it.instruction, it.instruction_bank, it.address, it.value))
        .collect();
    assert_eq!(
        writes,
        [
            (Some(0x8002), None, 0x4015, 0x0F),
            (Some(0x8007), None, 0x4003, 0x21)
        ]
    );
    assert!(nes.apu.writes[0].cycle < nes.apu.writes[1].cycle);
}

#[test]
fn an_apps_own_writes_dont_blame_an_instruction() {
    let mut nes = playing(&[(0x4015, 1)]);
    nes.bus_write(0x4003, 0x21);
    let write = nes.apu.writes.back().unwrap();
    assert_eq!((write.address, write.value), (0x4003, 0x21));
    assert_eq!((write.instruction, write.instruction_bank), (None, None));
}

#[test]
fn only_the_latest_writes_are_kept_and_only_the_sound_chips() {
    // LDA #0, then forever: STA $4000, STA $4014, STA $4016, STA $4017
    let mut nes = running(&[
        0xA9, 0x00, 0x8D, 0x00, 0x40, 0x8D, 0x16, 0x40, 0x8D, 0x17, 0x40, 0x4C, 0x02, 0x80,
    ]);
    nes.apu.most_writes = 10;
    nes.run_cycles(1_000);
    let addresses: Vec<_> = nes.apu.writes.iter().map(|it| it.address).collect();
    assert_eq!(addresses.len(), 10);
    assert!(addresses.iter().all(|it| [0x4000, 0x4017].contains(it)));
}

#[test]
fn a_pitch_changed_by_hand_is_heard() {
    let mut nes = playing(&[(0x4015, 1), (0x4000, 0xBF), (0x4002, 253), (0x4003, 0)]);
    nes.run_cycles(10_000);
    nes.poke(0x4002, 126); // An octave up
    assert!(waves_a_second(&mut nes, PULSE1).abs_diff(880) <= 1);
    nes.poke(0x4000, 0xB5); // Quieter
    assert_eq!(volumes(&mut nes, PULSE1, 4), [5; 4]);
    assert_eq!(nes.apu.writes.len(), 4, "a poke isn't the program's doing");
}

#[test]
fn a_note_ends_by_itself() {
    let mut nes = playing(&[(0x4015, 1), (0x4000, 0x9F), (0x4002, 253), (0x4003, 0)]);
    nes.run_cycles(2);
    assert_eq!(nes.peek(0x4015) & 1, 1, "the note is on");
    nes.run_cycles(400_000);
    assert_eq!(nes.peek(0x4015) & 1, 0, "and over");
    assert!(levels(&mut nes, PULSE1, 10_000).iter().all(|&it| it == 0));
}
