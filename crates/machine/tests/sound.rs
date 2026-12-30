//! Collecting sound, with made-up waves in place of a sound chip.

use std::f64::consts::TAU;

use emu6502_machine::{ChipFilter, Cut, Filter, Levels, Sound, MOST_VOICES};

/// An NES's.
const CLOCK: u32 = 1_789_773;

fn listening(rate: u32) -> Sound {
    Sound {
        enabled: true,
        rate,
        ..Sound::new(CLOCK)
    }
}

/// Only the first voice plays.
fn one(level: u8) -> Levels {
    let mut levels = Levels::default();
    levels[0] = level;
    levels
}

/// Add the voices up, a hundred for each step of their levels.
fn add(levels: Levels) -> i32 {
    levels.iter().map(|&level| level as i32 * 100).sum()
}

/// Play a wave that is high for `high` cycles out of every `length`.
fn play(sound: &mut Sound, length: u64, high: u64, cycles: u64) {
    for cycle in 0..cycles {
        let level = if cycle % length < high { 100 } else { 0 };
        sound.hear(one(level), add);
    }
}

/// How strong each note is in some samples, from none to half the rate, evenly
/// spaced.
fn notes(samples: &[f64]) -> Vec<f64> {
    let count = samples.len();
    // Fade the ends out, or they would sound like notes of their own. (This is a
    // Blackman-Harris window)
    let faded: Vec<f64> = (0..count)
        .map(|at| {
            let turn = TAU * at as f64 / count as f64;
            let fade = 0.35875 - 0.48829 * turn.cos() + 0.14128 * (2.0 * turn).cos()
                - 0.01168 * (3.0 * turn).cos();
            samples[at] * fade
        })
        .collect();
    (0..count / 2)
        .map(|note| {
            let (sine, cosine) = (TAU * note as f64 / count as f64).sin_cos();
            // A dot that goes round, once for each wave of this note.
            let (mut x, mut y) = (1.0, 0.0);
            let (mut across, mut up) = (0.0, 0.0);
            for sample in &faded {
                across += sample * x;
                up += sample * y;
                (x, y) = (x * cosine - y * sine, x * sine + y * cosine);
            }
            across.hypot(up)
        })
        .collect()
}

/// How much louder one thing is than another, in decibels.
fn decibels(one: f64, other: f64) -> f64 {
    20.0 * (one / other).log10()
}

fn as_numbers(sound: &Sound, count: usize) -> Vec<f64> {
    let skip = sound.samples.len() - count;
    let samples = sound.samples.iter().skip(skip);
    samples.map(|&sample| sample as f64).collect()
}

#[test]
fn nothing_is_collected_until_asked_for() {
    let mut sound = Sound::new(CLOCK);
    play(&mut sound, 1000, 500, 100_000);
    assert!(sound.samples.is_empty());
    assert!(sound.recent.is_empty());
    sound.enabled = true;
    play(&mut sound, 1000, 500, 100_000);
    assert!(!sound.samples.is_empty());
}

#[test]
fn a_second_of_the_machine_gives_a_second_of_samples() {
    for rate in [8_000, 44_100, 48_000, 96_000] {
        let mut sound = listening(rate);
        sound.limit = usize::MAX;
        play(&mut sound, 1000, 500, CLOCK as u64);
        assert!(sound.samples.len().abs_diff(rate as usize) <= 1, "{rate}");
    }
}

#[test]
fn the_default_limit_holds_a_second() {
    let mut sound = listening(48_000);
    play(&mut sound, 1000, 500, CLOCK as u64);
    assert!(sound.samples.len() >= 47_999);
}

#[test]
fn it_adds_no_notes_that_people_could_hear() {
    // A pulse that is high for an eighth of the time, 1,834 times a second.
    const LENGTH: u64 = 61 * 16;
    const COUNT: usize = 8192;
    let pitch = CLOCK as f64 / LENGTH as f64;
    for rate in [44_100, 48_000] {
        let mut sound = listening(rate);
        play(&mut sound, LENGTH, LENGTH / 8, CLOCK as u64 / 4);
        let notes = notes(&as_numbers(&sound, COUNT));
        let (mut real, mut wrong) = (0.0, 0.0);
        for (at, strength) in notes.iter().enumerate() {
            let hertz = at as f64 * rate as f64 / COUNT as f64;
            let from_real = (hertz - (hertz / pitch).round() * pitch).abs();
            if hertz > 16_000.0 {
                break;
            } else if from_real < 6.0 * rate as f64 / COUNT as f64 {
                real += strength * strength;
            } else {
                wrong += strength * strength;
            }
        }
        let quieter = decibels(real.sqrt(), wrong.sqrt());
        println!("{rate}: {quieter:.1} dB quieter");
        assert!(quieter > 60.0, "at {rate}, only {quieter:.1} dB quieter");
    }
}

#[test]
fn a_steady_level_is_exact_after_any_number_of_changes() {
    let mut sound = listening(48_000);
    play(&mut sound, 37, 11, 1_000_000);
    for _ in 0..2_000 {
        sound.hear(one(123), add);
    }
    assert_eq!(sound.samples.back(), Some(&12_300));
}

#[test]
fn it_starts_without_a_click() {
    let mut sound = listening(48_000);
    sound.filters = vec![Filter::below(90), Filter::above(14_000)];
    for _ in 0..10_000 {
        sound.hear(one(200), add);
    }
    assert!(sound.samples.iter().all(|&sample| sample == 0));
    // The same if it was off for a while.
    sound.enabled = false;
    sound.hear(one(7), add);
    sound.samples.clear();
    sound.enabled = true;
    for _ in 0..10_000 {
        sound.hear(one(100), add);
    }
    assert!(sound.samples.iter().all(|&sample| sample == 0));
}

#[test]
fn only_the_latest_are_kept() {
    let mut sound = listening(48_000);
    sound.limit = 100;
    play(&mut sound, 1000, 1000, 100_000); // High all the time
    for _ in 0..100_000 {
        sound.hear(one(5), add);
    }
    assert_eq!(sound.samples.len(), 100);
    assert!(sound.samples.iter().all(|&sample| sample == 500));
    sound.limit = 0;
    sound.recent_limit = 0;
    play(&mut sound, 1000, 500, 1000);
    assert!(sound.samples.is_empty());
    assert!(sound.recent.is_empty());
}

#[test]
fn a_muted_voice_is_left_out_and_still_shown() {
    let mut levels = one(7);
    levels[MOST_VOICES - 1] = 9;
    let mut sound = listening(48_000);
    let settle = |sound: &mut Sound| {
        for _ in 0..2_000 {
            sound.hear(levels, add);
        }
        *sound.samples.back().unwrap()
    };
    assert_eq!(settle(&mut sound), 1_600);
    sound.muted[0] = true;
    assert_eq!(settle(&mut sound), 900);
    assert_eq!(sound.recent.back(), Some(&levels));
    sound.muted = [true; MOST_VOICES];
    assert_eq!(settle(&mut sound), 0);
    sound.muted = Default::default();
    assert_eq!(settle(&mut sound), 1_600);
}

#[test]
fn recent_levels_cover_a_sixtieth_of_a_second() {
    let mut sound = listening(48_000);
    play(&mut sound, 10_000, 5_000, CLOCK as u64 / 10);
    assert_eq!(sound.recent.len(), 800);
    let high = sound.recent.iter().filter(|levels| levels[0] == 100);
    assert!((300..500).contains(&high.count()));
}

#[test]
fn filters_take_away_what_the_wiring_would() {
    // How much quieter a wave gets with a filter.
    let quieter = |filter: Filter, hertz: u64| {
        let loudness = |filters: Vec<Filter>| {
            let mut sound = listening(48_000);
            sound.filters = filters;
            let length = CLOCK as u64 / hertz;
            play(&mut sound, length, length / 2, CLOCK as u64 / 2);
            // Its own note, without the higher ones that come with it.
            let notes = notes(&as_numbers(&sound, 4_800));
            notes[hertz as usize / 10]
        };
        decibels(loudness(vec![]), loudness(vec![filter]))
    };
    // They are gentle: at the edge they take away 3 dB, and more past it.
    for (filter, hertz, expected) in [
        (Filter::below(90), 90, 3.0),
        (Filter::below(90), 1_000, 0.0),
        (Filter::above(5_000), 5_000, 3.0),
        (Filter::above(5_000), 500, 0.0),
    ] {
        let quieter = quieter(filter.clone(), hertz);
        assert!(
            (quieter - expected).abs() < 0.6,
            "{filter:?} at {hertz}: {quieter:.2}"
        );
    }
    assert!(quieter(Filter::below(400), 100) > 9.0);
    assert!(quieter(Filter::above(1_000), 5_000) > 9.0);
}

#[test]
fn a_new_rate_works_at_once() {
    let mut sound = listening(48_000);
    play(&mut sound, 1000, 500, CLOCK as u64 / 10);
    let before = sound.samples.len();
    sound.rate = 96_000;
    play(&mut sound, 1000, 500, CLOCK as u64 / 10);
    assert!((sound.samples.len() - before).abs_diff(9_600) <= 1);
}

#[test]
fn it_goes_on_whatever_is_in_it() {
    let survives = |change: &dyn Fn(&mut Sound)| {
        let mut sound = listening(48_000);
        sound.filters = vec![Filter::below(90), Filter::above(14_000)];
        play(&mut sound, 100, 50, 10_000);
        change(&mut sound);
        play(&mut sound, 100, 50, 10_000);
    };
    for value in [0, 1, 89, 1_000_000, u32::MAX] {
        survives(&|sound| sound.rate = value);
        survives(&|sound| sound.clock = value);
        survives(&|sound| (sound.rate, sound.clock) = (value, value));
        for cuts in [Cut::Below, Cut::Above] {
            survives(&|sound| {
                sound.filters = vec![Filter {
                    cuts,
                    hertz: value,
                    smooth: i32::MIN,
                }]
            });
        }
    }
    for value in [i32::MIN, -1, i32::MAX] {
        survives(&|sound| sound.level = value);
        survives(&|sound| sound.filters[0].smooth = value);
    }
    for value in [i64::MIN, -1, i64::MAX] {
        survives(&|sound| sound.wave = value);
        survives(&|sound| sound.coming = [value; 16]);
    }
    survives(&|sound| sound.progress = u64::MAX);
}

/// How strong a note of 480 waves a second is after a chip's own filter, against itself without
/// one, in decibels. The three are what is below the filter's edge, near it and above it.
fn through_a_filter(edge: u32, resists: i64) -> [f64; 3] {
    // 2,048 cycles for each wave, and a whole number of waves in the samples.
    const CLOCK: u32 = 983_040;
    const COUNT: usize = 1_000;
    let strength = |part: Option<usize>| {
        let mut sound = Sound {
            enabled: true,
            rate: 48_000,
            ..Sound::new(CLOCK)
        };
        let follows = ChipFilter::follows(edge, CLOCK);
        for cycle in 0..200_000 {
            let level = ((TAU * cycle as f64 / 2_048.0).sin() * 8_000.0) as i32;
            sound.hear_mixed(Levels::default(), |_, filter| {
                let (low, middle, high) = filter.pass(level, follows, resists);
                part.map_or(level, |part| [low, middle, high][part])
            });
        }
        notes(&as_numbers(&sound, COUNT))[10]
    };
    let dry = strength(None);
    [0, 1, 2].map(|part| decibels(strength(Some(part)), dry))
}

#[test]
fn a_chips_own_filter_splits_sound_at_its_edge() {
    // Two octaves past the edge, there is 24 dB less.
    let [low, middle, high] = through_a_filter(1_920, ChipFilter::GENTLE);
    assert!(low.abs() < 0.2, "{low}");
    assert!((high + 24.0).abs() < 0.5, "{high}");
    assert!((middle + 12.0).abs() < 0.5, "{middle}");
    let [low, _, high] = through_a_filter(120, ChipFilter::GENTLE);
    assert!((low + 24.0).abs() < 0.5, "{low}");
    assert!(high.abs() < 0.2, "{high}");
    // Right at the edge it is 3 dB, or louder than it went in if it rings.
    let [low, _, high] = through_a_filter(480, ChipFilter::GENTLE);
    assert!((low + 3.0).abs() < 0.2 && (high + 3.0).abs() < 0.2);
    let [low, ..] = through_a_filter(480, 512);
    assert!((low - 6.0).abs() < 0.3, "{low}");
}

#[test]
fn a_chip_that_mixes_itself_hears_which_voices_are_muted() {
    let mut sound = listening(48_000);
    sound.muted[1] = true;
    let (second, mut asked) = (sound.muted, 0);
    for _ in 0..100 {
        sound.hear_mixed(one(7), |muted, _| {
            assert_eq!(muted, second);
            asked += 1;
            1_000
        });
    }
    assert_eq!(asked, 100, "on every cycle");
    assert_eq!(sound.recent.back(), Some(&one(7)));
    // With nobody listening it isn't asked.
    sound.enabled = false;
    sound.hear_mixed(one(7), |_, _| unreachable!());
}

#[test]
fn a_chips_filter_starts_afresh_each_time_someone_listens() {
    let mut sound = listening(48_000);
    let mix = |_, filter: &mut ChipFilter| filter.pass(9_000, 1_000, ChipFilter::GENTLE).0;
    for _ in 0..50_000 {
        sound.hear_mixed(one(1), mix);
    }
    assert_ne!(sound.chip_filter, ChipFilter::default());
    let old = sound.chip_filter;
    sound.enabled = false;
    sound.hear_mixed(one(1), mix);
    sound.enabled = true;
    sound.hear_mixed(one(1), mix);
    assert!(sound.chip_filter.low < old.low / 2);
}
