//! How loud and how bright notes are, next to what VICE plays.
//!
//! `notes/notes.txt` has the notes, as numbers for the sound chip. VICE played each, and
//! `notes/vice.txt` has how loud it was in each octave. After adding or changing a note, run
//! `scripts/vice/measure-notes.sh`, which does that again. The recordings aren't kept.

mod common;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::{env, fs};

use common::octaves;
use emu6502_c64::{Machine, Roms, C64};

/// A note, and what a program writes to the chip for it, one after another.
struct Note {
    name: &'static str,
    writes: Vec<(u8, u8)>,
    /// Go on writing 15 and then 0 to the volume, this many times 5 cycles apart. It makes a
    /// tone without any voice, as programs that play recordings do.
    speech: Option<u8>,
}

fn notes() -> Vec<Note> {
    let lines = include_str!("notes/notes.txt").lines();
    lines
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let mut words = line.split_whitespace();
            let name = words.next().expect("a name first");
            let mut note = Note {
                name,
                writes: Vec::new(),
                speech: None,
            };
            for word in words {
                let (what, value) = word.split_once('=').expect("what=value");
                if what == "speech" {
                    note.speech = Some(value.parse().unwrap());
                } else {
                    let hex = |text| u8::from_str_radix(text, 16).unwrap();
                    note.writes.push((hex(what), hex(value)));
                }
            }
            note
        })
        .collect()
}

impl Note {
    /// A program that plays it for about two seconds, then tells VICE to stop.
    fn program(&self) -> Vec<u8> {
        // Loads at $0801: 10 SYS 2064, then nothing up to there
        let mut program = b"\x01\x08\x0B\x08\x0A\x00\x9E2064\0\0\0\0\0\0".to_vec();
        program.push(0x78); // SEI
        for &(register, value) in &self.writes {
            program.extend([0xA9, value, 0x8D, register, 0xD4]); // LDA, STA
        }
        // Loops in loops, for around 2,000,000 cycles either way.
        if let Some(wait) = self.speech {
            program.extend([0xA9, 8, 0x85, 2, 0xA2, 0]); // LDA #8, STA $02, LDX #0
            for volume in [15, 0] {
                program.extend([0xA9, volume, 0x8D, 0x18, 0xD4]); // LDA, STA $D418
                program.extend([0xA0, wait, 0x88, 0xD0, 0xFD]); // LDY, DEY, BNE
            }
            program.extend([0xCA, 0xD0, 0xE9]); // DEX, BNE
            program.extend([0xC6, 2, 0xD0, 0xE5]); // DEC $02, BNE
        } else {
            program.extend([0xA9, 6, 0x85, 2, 0xA2, 0, 0xA0, 0]); // LDA #6, STA $02, LDX, LDY
            program.extend([0x88, 0xD0, 0xFD, 0xCA, 0xD0, 0xFA]); // DEY, BNE, DEX, BNE
            program.extend([0xC6, 2, 0xD0, 0xF6]); // DEC $02, BNE
        }
        program.extend([0xA9, 0, 0x8D, 0xFF, 0xD7]); // LDA #0, STA $D7FF
        program
    }

    /// What we play, 48,000 samples a second.
    fn samples(&self) -> Vec<i16> {
        let mut c64 = C64::new(Roms::default());
        c64.load_program(&self.program()).unwrap();
        c64.sound.enabled = true;
        c64.sound.limit = usize::MAX;
        while !matches!(c64.tick(), cycle if cycle.is_write && cycle.address == 0xD7FF) {}
        c64.sound.samples.into()
    }
}

/// How loud the end of it is in each octave, and over all of them, in decibels. The end is where
/// the note is steady.
fn measure(samples: &[i16]) -> Vec<f64> {
    const COUNT: usize = 32_768;
    let end = samples.len() - 2_400;
    octaves(&samples[end - COUNT..end])
}

fn vice() -> BTreeMap<&'static str, Vec<f64>> {
    let lines = include_str!("notes/vice.txt").lines();
    lines
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let mut words = line.split_whitespace();
            let name = words.next().expect("a name first");
            (name, words.map(|word| word.parse().unwrap()).collect())
        })
        .collect()
}

/// Ours and VICE's, for each note.
fn both() -> BTreeMap<&'static str, (Vec<f64>, Vec<f64>)> {
    let vice = vice();
    let all: BTreeMap<_, _> = notes()
        .into_iter()
        .map(|note| {
            (
                note.name,
                (measure(&note.samples()), vice[note.name].clone()),
            )
        })
        .collect();
    for (name, (ours, theirs)) in &all {
        let pairs = ours.iter().zip(theirs);
        let pairs: Vec<String> = pairs.map(|(a, b)| format!("{a:6.1}/{b:<6.1}")).collect();
        println!("{name:12} {}", pairs.join(" "));
    }
    all
}

#[test]
fn each_wave_is_as_loud_as_vices_next_to_the_others() {
    let both = both();
    let louder = |name: &str| both[name].0[0] - both[name].1[0];
    let waves = ["triangle", "sawtooth", "pulse", "noise"];
    let average = waves.iter().map(|wave| louder(wave)).sum::<f64>() / 4.0;
    println!("ours are {average:.1} dB louder");
    assert!(average.abs() < 1.5);
    for name in waves {
        let off = louder(name) - average;
        assert!(off.abs() < 1.0, "{name} is {off:.1} dB off");
    }
    // Notes at half their loudness or a quarter of the volume, bells, growls and speech.
    for name in ["half", "quiet", "ringing", "synced", "speech"] {
        let off = louder(name) - average;
        assert!(off.abs() < 1.5, "{name} is {off:.1} dB off");
    }

    // The filter, in every octave that is loud enough to matter. Real chips differ from each
    // other by more than this.
    for (name, (ours, theirs)) in &both {
        let is_low = name.starts_with("low-") || name.starts_with("strong-");
        for (octave, (ours, theirs)) in ours.iter().zip(theirs).enumerate() {
            let off = ours - theirs - average;
            let is_right = !is_low || *theirs < 25.0 || off.abs() < 5.0;
            assert!(is_right, "{name} is {off:.1} dB off in octave {octave}");
        }
    }
}

/// The folder that `measure-notes.sh` works in.
fn work() -> PathBuf {
    env::var_os("NOTES")
        .expect("run scripts/vice/measure-notes.sh")
        .into()
}

#[test]
#[ignore = "for scripts/vice/measure-notes.sh"]
fn write_programs() {
    for note in notes() {
        let path = work().join(note.name).with_extension("prg");
        fs::write(path, note.program()).unwrap();
    }
}

#[test]
#[ignore = "for scripts/vice/measure-notes.sh"]
fn measure_recordings() {
    let mut lines = String::from(
        "# How loud each note in notes.txt is in VICE, in decibels: over all, then in each octave\n\
         # from the one around 63 waves a second up to 16,000. Made by scripts/vice/measure-notes.sh.\n",
    );
    for note in notes() {
        let path = work().join(note.name).with_extension("wav");
        let file = fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        let samples = file[44..].chunks_exact(2);
        let samples: Vec<i16> = samples
            .map(|two| i16::from_le_bytes([two[0], two[1]]))
            .collect();
        let loudness = measure(&samples);
        let numbers: Vec<String> = loudness.iter().map(|part| format!("{part:.1}")).collect();
        lines += &format!("{} {}\n", note.name, numbers.join(" "));
    }
    let to = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/notes/vice.txt");
    fs::write(to, lines).unwrap();
}
