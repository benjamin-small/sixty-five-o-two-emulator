//! What a sound chip is playing, for `voices` at the `debug` prompt.

use emu6502_c64::C64;
use emu6502_machine::{FlatMachine, Machine, RegisterWrite};
use emu6502_nes::apu::{Apu, Note, Silence};
use emu6502_nes::Nes;

use crate::format;

/// A machine that may have a sound chip.
pub trait Voices {
    /// What each voice plays, and the latest writes to the chip.
    fn describe_voices(&self) -> Option<String> {
        None
    }
}

impl Voices for FlatMachine {}
impl Voices for C64 {}
impl Voices for Nes {
    fn describe_voices(&self) -> Option<String> {
        let mut lines: Vec<String> = self
            .voices()
            .iter()
            .enumerate()
            .map(|(number, voice)| format!("{:<9}  {}", voice.name, playing(&self.apu, number)))
            .collect();
        let recent = self.apu.writes.iter().rev().take(8).rev();
        let writes: Vec<String> = recent.map(describe).collect();
        if !writes.is_empty() {
            lines.push("The latest writes, by clock cycle:".into());
            lines.extend(writes);
        }
        Some(lines.join("\n"))
    }
}

fn playing(apu: &Apu, number: usize) -> String {
    if number >= apu.voices.len() {
        let it = &apu.recording;
        let is_silent = it.left == 0 && it.buffer.is_none() && it.silent;
        return if is_silent {
            "silent".into()
        } else {
            format!("{} bytes left to read", it.left)
        };
    }
    match apu.note(number) {
        Ok(Note {
            hertz: Some(hertz),
            volume,
            ..
        }) => format!("{:<3} {hertz:>6.0} Hz  volume {volume}", nearest(hertz)),
        Ok(note) => format!("no note        volume {}", note.volume),
        Err(why) => format!("silent: {}", reason(why)),
    }
}

fn reason(why: Silence) -> &'static str {
    match why {
        Silence::Off => "it is switched off",
        Silence::Over => "it has no note to play",
        Silence::Starting => "its note is about to begin",
        Silence::Stopped => "its second timer ran out",
        Silence::TooHigh => "its note is too high for the chip",
        Silence::TooLow => "a slide from here would go too low",
        Silence::Quiet => "its volume is 0",
        Silence::Stuck => "its bits are all 0",
    }
}

/// The nearest note, such as `G4`, or nothing where people can't hear one.
fn nearest(hertz: f32) -> String {
    const NAMES: [&str; 12] = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ];
    if !(20.0..=20_000.0).contains(&hertz) {
        return String::new();
    }
    // A4 has 440 waves a second, and is the 57th note up from C0. Twelve notes up is twice as many.
    let note = (57.0 + 12.0 * (hertz / 440.0).log2()).round() as usize;
    format!("{}{}", NAMES[note % 12], note / 12)
}

fn describe(it: &RegisterWrite) -> String {
    let by = match it.instruction {
        Some(instruction) => format::place(it.instruction_bank, instruction),
        None => "hand".into(),
    };
    format!(
        "  {:>10}  {:04X} = {:02X}, by {by}",
        it.cycle, it.address, it.value
    )
}
