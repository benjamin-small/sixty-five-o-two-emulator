//! What a sound chip is playing, for `voices` at the `debug` prompt.

use std::collections::VecDeque;

use emu6502_c64::sid::{self, Sid, Stage};
use emu6502_c64::C64;
use emu6502_machine::{FlatMachine, Machine, RegisterWrite};
use emu6502_nes::apu::{Apu, Note, Silence};
use emu6502_nes::cartridge::{Board, Mmc5};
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
impl Voices for C64 {
    fn describe_voices(&self) -> Option<String> {
        let voices = self.voices().iter().enumerate();
        let mut lines: Vec<String> = voices
            .map(|(number, voice)| format!("{:<9}  {}", voice.name, singing(&self.sid, number)))
            .collect();
        lines.push(format!("Filter     {}", filter(&self.sid)));
        let volume = self.sid.registers[0x18] & 0x0F;
        lines.push(format!("Volume     {volume} of 15"));
        list_writes(&mut lines, &self.sid.writes);
        Some(lines.join("\n"))
    }
}
impl Voices for Nes {
    fn describe_voices(&self) -> Option<String> {
        let names = self.voices().iter().map(|voice| voice.name);
        let widest = names.clone().map(str::len).max().unwrap_or(0);
        let mut playing: Vec<String> = (0..self.apu.voices.len())
            .map(|number| describe_note(self.apu.note(number)))
            .collect();
        playing.push(describe_recording(&self.apu));
        if let Board::Mmc5(chip) = &self.cartridge.board {
            playing.extend((0..chip.voices.len()).map(|pulse| describe_note(chip.note(pulse))));
            playing.push(describe_level(chip));
        }
        let mut lines: Vec<String> = names
            .zip(playing)
            .map(|(name, playing)| format!("{name:<widest$}  {playing}"))
            .collect();
        list_writes(&mut lines, &self.apu.writes);
        Some(lines.join("\n"))
    }
}

/// What a voice of the C64 plays.
fn singing(sid: &Sid, number: usize) -> String {
    let note = match sid.note(number) {
        Ok(note) => note,
        Err(why) => return format!("silent: {}", why_silent(why)),
    };
    let pitch = match note.hertz {
        Some(hertz) => format!("{:<3} {hertz:>6.0} Hz", nearest(hertz)),
        None => "no note      ".into(),
    };
    let doing = match note.stage {
        Stage::Attack => "rising",
        Stage::Decay if note.holds && note.level == note.holds_at => "holding",
        Stage::Decay if note.holds => "falling",
        _ => "fading away",
    };
    let filtered = if sid.filtered()[number] {
        ", filtered"
    } else {
        ""
    };
    format!("{pitch}  level {} of 255, {doing}{filtered}", note.level)
}

fn why_silent(why: sid::Silence) -> &'static str {
    use sid::Silence::*;
    match why {
        Over => "it has no note to play",
        Faded => "its note is held, but has faded away",
        Starting => "its note is about to begin",
        NoWave => "no wave is chosen",
        Stopped => "its wave is held at its start",
        Still => "its pitch is 0",
        Flat => "its pulse is always high",
        Stuck => "the bits behind its noise are all 0",
        Off => "it is switched off, for programs that only read it",
        Filtered => "the filter lets nothing through",
        Quiet => "the chip's volume is 0",
    }
}

/// What the C64's filter lets through.
fn filter(sid: &Sid) -> String {
    if sid.filtered() == [false; 3] {
        return "no voice goes through it".into();
    }
    let mixing = sid.registers[0x18];
    let parts: Vec<_> = [(0x10, "below"), (0x20, "near"), (0x40, "above")]
        .into_iter()
        .filter(|(bit, _)| mixing & bit != 0)
        .map(|(_, part)| part)
        .collect();
    if parts.is_empty() {
        return "lets nothing through".into();
    }
    let strength = sid.registers[0x17] >> 4;
    let (parts, edge) = (parts.join(" and "), sid.filter_edge());
    format!("lets through what is {parts} {edge} Hz, strength {strength} of 15")
}

fn list_writes(lines: &mut Vec<String>, writes: &VecDeque<RegisterWrite>) {
    if !writes.is_empty() {
        lines.push("The latest writes, by clock cycle:".into());
        lines.extend(writes.iter().rev().take(8).rev().map(describe));
    }
}

/// What the NES plays of a recording.
fn describe_recording(apu: &Apu) -> String {
    let it = &apu.recording;
    if it.left == 0 && it.buffer.is_none() && it.silent {
        "silent".into()
    } else {
        format!("{} bytes left to read", it.left)
    }
}

/// An MMC5's recording is only where the speaker is, as the program sees to the rest.
fn describe_level(chip: &Mmc5) -> String {
    let follows = if chip.listens {
        ", and follows what the program reads from 8000 to BFFF"
    } else {
        ""
    };
    format!("at {} of 255{follows}", chip.level)
}

/// What a voice of the NES plays, or of a chip like it.
fn describe_note(note: Result<Note, Silence>) -> String {
    match note {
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
