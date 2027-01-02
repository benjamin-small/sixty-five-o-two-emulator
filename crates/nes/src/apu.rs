//! The sound part of the processor's chip, which Nintendo calls the APU.
//!
//! It has five voices: two pulses, a triangle, noise, and recorded sound. Each is
//! a few counters. A timer counts down over and over, and each time it runs
//! out, the voice takes the next step of its wave. So a higher number in the timer
//! gives a lower note.
//!
//! The chip also keeps slower time, four beats to a picture, to end notes, fade
//! them and slide them. Two of its parts can interrupt the processor. One of
//! those plays recorded sound, and pauses the processor to read it.
//!
//! What it plays is collected in [`Nes::sound`](crate::Nes::sound).

use alloc::collections::VecDeque;

use emu6502_machine::{Levels, RegisterWrite, SoundVoice};

use crate::CYCLES_PER_SECOND;

/// The voices, in the order of [`Apu::levels`].
pub const VOICES: [SoundVoice; 5] = [
    voice("Pulse 1", 15),
    voice("Pulse 2", 15),
    voice("Triangle", 15),
    voice("Noise", 15),
    voice("Recording", 127),
];

/// The same with an MMC5 in the cartridge, which has three of its own.
pub const VOICES_WITH_MMC5: [SoundVoice; 8] = {
    let [pulse1, pulse2, triangle, noise, recording] = VOICES;
    [
        pulse1,
        pulse2,
        triangle,
        noise,
        recording,
        voice("Pulse 3", 15),
        voice("Pulse 4", 15),
        voice("Recording 2", 255),
    ]
};

const fn voice(name: &'static str, highest: u8) -> SoundVoice {
    SoundVoice { name, highest }
}

const TRIANGLE: usize = 2;
const NOISE: usize = 3;

/// The four shapes a pulse can have. Each is 8 steps, high or low, and the
/// highest bit is the first. (Known as its duty)
const SHAPES: [u8; 4] = [0b0100_0000, 0b0110_0000, 0b0111_1000, 0b1001_1111];

/// How many cycles each step of the noise lasts, by the number programs give.
const NOISE_PERIODS: [u16; 16] = [
    4, 8, 16, 32, 64, 96, 128, 160, 202, 254, 380, 508, 762, 1016, 2034, 4068,
];

/// The lowest pitch a pulse can play, as its period.
const LONGEST_PERIOD: u16 = 0x7FF;
/// The highest. The chip leaves out anything higher.
const SHORTEST_PERIOD: u16 = 8;

/// How many halves of a picture each kind of note lasts, by the number
/// programs give.
pub(crate) const LENGTHS: [u8; 32] = [
    10, 254, 20, 2, 40, 4, 80, 6, 160, 8, 60, 10, 14, 12, 26, 14, 12, 16, 24, 18, 48, 20, 96, 22,
    192, 24, 72, 26, 16, 28, 32, 30,
];

/// How many cycles each bit of a recording lasts, by the number programs give.
const RATES: [u16; 16] = [
    428, 380, 340, 320, 286, 254, 226, 214, 190, 160, 142, 128, 106, 84, 72, 54,
];

/// One of the four parts that play notes: two pulses, a triangle and noise. The MMC5 has two
/// more pulses.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Voice {
    /// Its four registers, as programs last wrote them. A slide changes the pitch
    /// here too, in the last two.
    pub registers: [u8; 4],
    /// Whether it is switched on.
    pub enabled: bool,
    /// How many halves of a picture its note has left, or quarters for the MMC5's. It is
    /// silent at 0.
    pub length: u8,
    /// Whether its note goes on until it is told to stop.
    pub holds: bool,
    /// A change to `holds` that takes effect after this cycle.
    pub next_holds: Option<bool>,
    /// A new length that takes effect after this cycle, unless it was just
    /// counting.
    pub next_length: Option<u8>,
    /// How long until its wave takes a step. The pulses count this every other
    /// cycle, and the rest every cycle.
    pub timer: u16,
    /// Which step of its wave it is at: one of 8 for a pulse, or of 32 for the
    /// triangle. Noise has none, and uses [`Apu::noise`].
    pub step: u8,
    /// How its note fades. The triangle can't.
    pub fade: Fade,
}

impl Voice {
    /// The 11-bit number that sets its pitch. Its timer starts from there, so a
    /// higher number is a lower note. Noise doesn't use this.
    pub fn period(&self) -> u16 {
        u16::from_le_bytes([self.registers[2], self.registers[3] & 0x07])
    }

    fn set_period(&mut self, period: u16) {
        let [low, high] = period.to_le_bytes();
        self.registers[2] = low;
        self.registers[3] = self.registers[3] & 0xF8 | high & 0x07;
    }

    /// How loud its note is now, from 0 to 15: a fixed volume, or wherever its fade
    /// has got to. The triangle has only one volume.
    pub fn volume(&self) -> u8 {
        let control = self.registers[0];
        if control & 0x10 != 0 {
            control & 0x0F
        } else {
            self.fade.volume.min(15)
        }
    }

    /// Whether a pulse is told to slide.
    fn slides(&self) -> bool {
        self.registers[1] & 0x80 != 0 && self.registers[1] & 7 != 0
    }

    /// Whether a pulse's wave is up at the step it is at, and not down.
    pub(crate) fn is_up(&self) -> bool {
        let shape = SHAPES[self.registers[0] as usize >> 6];
        shape << (self.step & 7) & 0x80 != 0
    }

    /// Move a pulse's wave along. This is for every other cycle.
    pub(crate) fn tick_pulse(&mut self) {
        if self.is_due(self.period()) {
            self.step = self.step.wrapping_add(1) & 7;
        }
    }

    /// Count down, and say whether it is time for a step.
    fn is_due(&mut self, period: u16) -> bool {
        let is_due = self.timer == 0;
        self.timer = if is_due { period } else { self.timer - 1 };
        is_due
    }
}

/// What a voice is playing, from [`Apu::note`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Note {
    /// How many waves a second, which is its pitch. Noise has none.
    pub hertz: Option<f32>,
    /// How loud it is, from 1 to 15.
    pub volume: u8,
    /// Whether it goes on until a program stops it. Otherwise it ends by itself.
    pub holds: bool,
    /// How many waves a second it will have after its next slide, if it is sliding.
    pub slides_to: Option<f32>,
}

/// How many waves of this many cycles fit in a second. `cycles` is for each step of its timer.
pub(crate) fn hertz(cycles: f32, period: u16) -> f32 {
    CYCLES_PER_SECOND as f32 / (cycles * (period as f32 + 1.0))
}

/// Why nothing is heard from a voice, from [`Apu::note`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Silence {
    /// It is switched off, at `$4015`, or at `$5015` for the MMC5's.
    Off,
    /// Its note has ended, or none has begun.
    Over,
    /// A program has just started a note, and the chip hasn't got to it yet. That takes it
    /// a cycle for some parts of a note, and up to a quarter of a picture for others.
    Starting,
    /// The triangle's second timer has run out.
    Stopped,
    /// A pulse can't play so high.
    TooHigh,
    /// Where a pulse would slide to is too low for the chip to count. It is silent
    /// even if it isn't sliding.
    TooLow,
    /// Its volume is 0. It may have faded that far.
    Quiet,
    /// The bits behind the noise are all 0, so nothing can come of them.
    Stuck,
}

/// Makes a note fade away. (Known as the envelope)
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Fade {
    /// How loud the note still is, from 15 down to 0.
    pub volume: u8,
    /// How many quarters of a picture until it gets quieter.
    pub timer: u8,
    /// A new note has begun, so the next quarter starts again from 15.
    pub restarts: bool,
}

impl Fade {
    /// Count a quarter of a picture. `control` is the voice's first register,
    /// which says how fast to fade and whether to do it again.
    pub(crate) fn count(&mut self, control: u8) {
        if self.restarts {
            self.restarts = false;
            self.volume = 15;
        } else if self.timer > 0 {
            self.timer -= 1;
            return;
        } else if self.volume > 0 {
            self.volume = self.volume.min(15) - 1;
        } else if control & 0x20 != 0 {
            self.volume = 15;
        }
        self.timer = control & 0x0F;
    }
}

/// Slides a pulse's pitch up or down. (Known as the sweep)
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Slide {
    /// How many halves of a picture until the pitch changes again.
    pub timer: u8,
    /// A program has just changed how it slides, so the next half starts its
    /// timer over.
    pub restarts: bool,
}

/// Plays recorded sound, one bit at a time. (Known as the DMC)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recording {
    /// Its four registers, as programs last wrote them.
    pub registers: [u8; 4],
    /// Where the next byte is.
    pub address: u16,
    /// How many bytes are left.
    pub left: u16,
    /// The byte it plays after this one, if it has it yet.
    pub buffer: Option<u8>,
    /// The bits it is playing, next one lowest.
    pub bits: u8,
    /// How many of those are left.
    pub bits_left: u8,
    /// It had no byte to play.
    pub silent: bool,
    /// How many cycles until the next bit.
    pub timer: u16,
    /// Where the speaker would be, from 0 to 127.
    pub level: u8,
    /// It is asking to interrupt the processor, as the recording is over.
    pub interrupting: bool,
    /// How many cycles until it asks for its first byte.
    pub start_in: u8,
}

impl Default for Recording {
    fn default() -> Self {
        Self {
            registers: [0; 4],
            address: 0xC000,
            left: 0,
            buffer: None,
            bits: 0,
            bits_left: 8,
            silent: true,
            timer: RATES[0],
            level: 0,
            interrupting: false,
            start_in: 0,
        }
    }
}

impl Recording {
    /// Whether it needs a byte from memory.
    pub fn wants_byte(&self) -> bool {
        self.buffer.is_none() && self.left > 0 && self.start_in == 0
    }

    /// Give it the byte it wanted.
    pub(crate) fn take(&mut self, byte: u8) {
        self.buffer = Some(byte);
        // The end of memory leads back to $8000.
        self.address = self.address.checked_add(1).unwrap_or(0x8000);
        self.left = self.left.saturating_sub(1);
        if self.left == 0 {
            if self.registers[0] & 0x40 != 0 {
                self.start();
            } else if self.registers[0] & 0x80 != 0 {
                self.interrupting = true;
            }
        }
    }

    fn start(&mut self) {
        self.address = 0xC000 | (self.registers[2] as u16) << 6;
        self.left = (self.registers[3] as u16) << 4 | 1;
    }

    fn tick(&mut self) {
        self.start_in = self.start_in.saturating_sub(1);
        self.timer = self.timer.saturating_sub(1);
        if self.timer > 0 {
            return;
        }
        self.timer = RATES[self.registers[0] as usize & 0x0F];
        self.level = self.level.min(127);
        if !self.silent {
            if self.bits & 1 != 0 && self.level <= 125 {
                self.level += 2;
            } else if self.bits & 1 == 0 && self.level >= 2 {
                self.level -= 2;
            }
        }
        self.bits >>= 1;
        self.bits_left = self.bits_left.saturating_sub(1);
        if self.bits_left == 0 {
            self.bits_left = 8;
            let next = self.buffer.take();
            self.silent = next.is_none();
            self.bits = next.unwrap_or(0);
        }
    }
}

/// The sound chip.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Apu {
    /// Two pulses, a triangle and noise.
    pub voices: [Voice; 4],
    /// How each of the pulses slides.
    pub slides: [Slide; 2],
    /// The triangle's second timer: how many quarters of a picture until it stops.
    /// It has this in place of a fade. (Known as its linear counter)
    pub triangle_left: u8,
    /// The next quarter starts that timer over.
    pub triangle_restarts: bool,
    /// The 15 bits behind the noise, whose lowest says whether it is silent. Each
    /// step moves them along and makes a new one out of two of them. It is never 0
    /// in a real one, and would stay 0. (Known as its shift register)
    pub noise: u16,
    /// The recorded sound.
    pub recording: Recording,
    /// The register at `$4017`: how it divides up time, and whether it may
    /// interrupt.
    pub frame_control: u8,
    /// How many cycles into its own pattern it is.
    pub frame_cycle: u32,
    /// How many cycles until it starts that over, if a program asked for it.
    pub restart_in: u8,
    /// It is asking to interrupt the processor, as it does 60 times a second.
    pub interrupting: bool,
    /// Every other cycle is one in which it can read from memory.
    pub can_read: bool,
    /// What was last written to it, oldest first. Writes to the MMC5's voices are here too.
    pub writes: VecDeque<RegisterWrite>,
    /// How many writes to keep.
    pub most_writes: usize,
}

impl Default for Apu {
    fn default() -> Self {
        Self {
            voices: Default::default(),
            slides: Default::default(),
            triangle_left: 0,
            triangle_restarts: false,
            noise: 1,
            recording: Recording::default(),
            frame_control: 0,
            frame_cycle: 0,
            restart_in: 0,
            interrupting: false,
            can_read: false,
            writes: VecDeque::new(),
            most_writes: 64,
        }
    }
}

impl Apu {
    /// How high each voice's wave is right now, in the order of [`VOICES`].
    pub fn levels(&self) -> Levels {
        let mut levels = Levels::default();
        levels[0] = self.pulse(0);
        levels[1] = self.pulse(1);
        // Down from 15 to 0, then up again. When its note ends it stays where
        // it is, which makes no click.
        let step = self.voices[TRIANGLE].step & 31;
        levels[TRIANGLE] = if step < 16 { 15 - step } else { step - 16 };
        let noise = &self.voices[NOISE];
        if noise.length > 0 && self.noise & 1 == 0 {
            levels[NOISE] = noise.volume();
        }
        levels[4] = self.recording.level.min(127);
        levels
    }

    fn pulse(&self, number: usize) -> u8 {
        let voice = &self.voices[number];
        if voice.is_up() && voice.length > 0 && self.out_of_range(number).is_none() {
            voice.volume()
        } else {
            0
        }
    }

    /// Why a pulse can't play its pitch, if it can't.
    fn out_of_range(&self, pulse: usize) -> Option<Silence> {
        // It works out where it would slide to even when it isn't sliding.
        if self.voices[pulse].period() < SHORTEST_PERIOD {
            Some(Silence::TooHigh)
        } else if self.slides_to(pulse) > LONGEST_PERIOD {
            Some(Silence::TooLow)
        } else {
            None
        }
    }

    /// What one of the four voices in `voices` is playing, or why it is silent. This
    /// is worked out from its registers and counters, as the chip does it.
    pub fn note(&self, voice: usize) -> Result<Note, Silence> {
        let it = &self.voices[voice];
        let mut note = Note {
            hertz: None,
            volume: it.volume(),
            holds: it.holds,
            slides_to: None,
        };
        if it.length == 0 {
            return Err(if it.next_length.is_some() {
                Silence::Starting
            } else if it.enabled {
                Silence::Over
            } else {
                Silence::Off
            });
        }
        // A wave of the triangle has 32 steps. One of a pulse has 8, of 2 cycles each.
        if voice == TRIANGLE {
            if self.triangle_left == 0 {
                let starts = self.triangle_restarts && it.registers[0] & 0x7F != 0;
                return Err(if starts {
                    Silence::Starting
                } else {
                    Silence::Stopped
                });
            }
            note.volume = 15;
            note.hertz = Some(hertz(32.0, it.period()));
            // Its second timer ends it too, unless that keeps starting over.
            note.holds &= self.triangle_restarts;
            return Ok(note);
        }
        if voice == NOISE {
            if self.noise == 0 {
                return Err(Silence::Stuck);
            }
        } else {
            if let Some(why) = self.out_of_range(voice) {
                return Err(why);
            }
            note.hertz = Some(hertz(16.0, it.period()));
            let target = self.slides_to(voice);
            if it.slides() && target != it.period() {
                note.slides_to = Some(hertz(16.0, target));
            }
        }
        if note.volume == 0 {
            let starts = it.fade.restarts && it.registers[0] & 0x10 == 0;
            return Err(if starts {
                Silence::Starting
            } else {
                Silence::Quiet
            });
        }
        Ok(note)
    }

    /// The period a pulse would slide to next, 0 for the first and 1 for the
    /// second. If it is over `$7FF`, which is too low to play, the pulse is
    /// silent.
    pub fn slides_to(&self, pulse: usize) -> u16 {
        let voice = &self.voices[pulse];
        let how = voice.registers[1];
        let period = voice.period();
        let change = period >> (how & 7);
        if how & 8 == 0 {
            period + change
        } else {
            // The first pulse takes away one more, as its adder is wired
            // differently.
            period.saturating_sub(change + (pulse == 0) as u16)
        }
    }

    /// Press the reset button. Everything stops, and time starts over.
    pub fn reset(&mut self) {
        self.write_status(0);
        self.write_frame_control(self.frame_control);
        self.interrupting = false;
    }

    /// Run one of the processor's cycles.
    pub fn tick(&mut self) {
        self.can_read = !self.can_read;
        self.recording.tick();
        self.tick_frame();
        self.tick_waves();
        for voice in &mut self.voices {
            if let Some(holds) = voice.next_holds.take() {
                voice.holds = holds;
            }
            if let Some(length) = voice.next_length.take() {
                voice.length = length;
            }
        }
    }

    /// Move each voice's wave along.
    fn tick_waves(&mut self) {
        let [pulse1, pulse2, triangle, noise] = &mut self.voices;
        if self.can_read {
            pulse1.tick_pulse();
            pulse2.tick_pulse();
        }
        let is_playing = triangle.length > 0 && self.triangle_left > 0;
        if triangle.is_due(triangle.period()) && is_playing {
            triangle.step = triangle.step.wrapping_add(1) & 31;
        }
        let how = noise.registers[2];
        if noise.is_due(NOISE_PERIODS[how as usize & 0x0F] - 1) {
            // Using the seventh bit makes a pattern so short that it hums.
            let other = if how & 0x80 != 0 { 6 } else { 1 };
            let new = (self.noise ^ self.noise >> other) & 1;
            self.noise = self.noise >> 1 | new << 14;
        }
    }

    fn tick_frame(&mut self) {
        if self.restart_in > 0 {
            self.restart_in -= 1;
            if self.restart_in == 0 {
                self.frame_cycle = 0;
                if self.is_longer() {
                    self.count_quarter();
                    self.count_half();
                }
                return;
            }
        }
        self.frame_cycle = self.frame_cycle.saturating_add(1);
        let ends_at = if self.is_longer() { 37_282 } else { 29_830 };
        match self.frame_cycle {
            7_457 | 22_371 => self.count_quarter(),
            14_913 | 37_281 => {
                self.count_quarter();
                self.count_half();
            }
            29_829 if !self.is_longer() => {
                self.count_quarter();
                self.count_half();
            }
            _ => {}
        }
        if !self.is_longer() && self.frame_cycle >= 29_828 && self.frame_control & 0x40 == 0 {
            self.interrupting = true;
        }
        if self.frame_cycle >= ends_at {
            self.frame_cycle = 0;
        }
    }

    fn is_longer(&self) -> bool {
        self.frame_control & 0x80 != 0
    }

    /// Fade notes, and count the triangle's second timer.
    fn count_quarter(&mut self) {
        for number in [0, 1, NOISE] {
            let voice = &mut self.voices[number];
            voice.fade.count(voice.registers[0]);
        }
        let control = self.voices[TRIANGLE].registers[0];
        if self.triangle_restarts {
            self.triangle_left = control & 0x7F;
        } else {
            self.triangle_left = self.triangle_left.saturating_sub(1);
        }
        if control & 0x80 == 0 {
            self.triangle_restarts = false;
        }
    }

    /// Slide notes, and count how long they have left.
    fn count_half(&mut self) {
        for number in 0..self.slides.len() {
            self.count_slide(number);
        }
        self.count_lengths();
    }

    fn count_slide(&mut self, number: usize) {
        let target = self.slides_to(number);
        let can_play = self.out_of_range(number).is_none();
        let voice = &mut self.voices[number];
        let slide = &mut self.slides[number];
        let how = voice.registers[1];
        if slide.timer == 0 && voice.slides() && can_play {
            voice.set_period(target);
        }
        if slide.timer == 0 || slide.restarts {
            slide.timer = how >> 4 & 7;
            slide.restarts = false;
        } else {
            slide.timer -= 1;
        }
    }

    fn count_lengths(&mut self) {
        for voice in &mut self.voices {
            if !voice.holds && voice.length > 0 {
                voice.length -= 1;
                // A new length in the same cycle as a count is lost.
                voice.next_length = None;
            }
        }
    }

    /// What reading `$4015` would give: what is playing, and what is asking to
    /// interrupt. Changes nothing.
    pub fn peek_status(&self) -> u8 {
        let playing = (0..4).fold(0, |bits, number| {
            bits | ((self.voices[number].length > 0) as u8) << number
        });
        playing
            | ((self.recording.left > 0) as u8) << 4
            | (self.interrupting as u8) << 6
            | (self.recording.interrupting as u8) << 7
    }

    pub(crate) fn read_status(&mut self) -> u8 {
        let status = self.peek_status();
        self.interrupting = false;
        status
    }

    /// Note a write, and forget the oldest one if there are too many.
    pub fn remember(&mut self, write: RegisterWrite) {
        self.writes.push_back(write);
        while self.writes.len() > self.most_writes {
            self.writes.pop_front();
        }
    }

    pub(crate) fn write(&mut self, address: u16, value: u8) {
        let (number, register) = ((address as usize - 0x4000) / 4, address as usize % 4);
        match address {
            0x4000..=0x400F => {
                let voice = &mut self.voices[number];
                voice.registers[register] = value;
                match register {
                    // The triangle keeps this in another bit.
                    0 => {
                        let holds = if number == TRIANGLE { 0x80 } else { 0x20 };
                        voice.next_holds = Some(value & holds != 0);
                    }
                    1 if number < 2 => self.slides[number].restarts = true,
                    // Writing the last one starts a note.
                    3 => {
                        if voice.enabled {
                            voice.next_length = Some(LENGTHS[value as usize >> 3]);
                        }
                        voice.fade.restarts = true;
                        if number < 2 {
                            voice.step = 0;
                        } else if number == TRIANGLE {
                            self.triangle_restarts = true;
                        }
                    }
                    _ => {}
                }
            }
            0x4010..=0x4013 => {
                self.recording.registers[register] = value;
                match register {
                    0 if value & 0x80 == 0 => self.recording.interrupting = false,
                    1 => self.recording.level = value & 0x7F,
                    _ => {}
                }
            }
            0x4015 => self.write_status(value),
            0x4017 => self.write_frame_control(value),
            _ => {}
        }
    }

    fn write_status(&mut self, value: u8) {
        for (number, voice) in self.voices.iter_mut().enumerate() {
            voice.enabled = value >> number & 1 != 0;
            if !voice.enabled {
                voice.length = 0;
                voice.next_length = None;
            }
        }
        self.recording.interrupting = false;
        if value & 0x10 == 0 {
            self.recording.left = 0;
        } else if self.recording.left == 0 {
            self.recording.start();
            self.recording.start_in = if self.can_read { 2 } else { 3 };
        }
    }

    fn write_frame_control(&mut self, value: u8) {
        self.frame_control = value;
        if value & 0x40 != 0 {
            self.interrupting = false;
        }
        self.restart_in = if self.can_read { 4 } else { 3 };
    }
}

/// Mix the voices into one level, from -32,768 to 32,767 with 0 for silence, as the console's wiring
/// does.
///
/// It has one wire for the pulses and one for the rest, and what is on a wire
/// already holds down whatever is added. So two voices together are less than
/// twice as loud. These are the usual formulas for it, in whole numbers:
///
/// ```text
/// pulses = 95.88 / (8128 / (pulse 1 + pulse 2) + 100)
/// rest   = 159.79 / (1 / (triangle / 8227 + noise / 12241 + recording / 22638) + 100)
/// ```
///
/// Voices in the cartridge come in by a wire of their own, and pull the other way. At the same level
/// each is as loud as the console's of its kind. How much louder a recording gets with the
/// extra bit of the MMC5's has only been estimated.
pub fn mix(levels: Levels) -> i32 {
    /// What a level of 1 in the formulas is here.
    const LOUDEST: u64 = 32_767;
    /// So that a small part of 1 is a whole number.
    const ONE: u64 = 1 << 32;
    let pulses = |one: u64, other: u64| {
        let both = one + other;
        (9588 * LOUDEST * both / (100 * (8128 + 100 * both))) as i32
    };
    let rest = |triangle: u64, noise: u64, recording: u64| {
        let sum = triangle * ONE / 8227 + noise * ONE / 12241 + recording * ONE / 22638;
        (15979 * LOUDEST * sum / (100 * (ONE + 100 * sum))) as i32
    };
    let [pulse1, pulse2, triangle, noise, recording, pulse3, pulse4, recording2] =
        levels.map(u64::from);
    let console = pulses(pulse1, pulse2) + rest(triangle, noise, recording);
    let cartridge = pulses(pulse3, pulse4) + rest(0, 0, recording2);
    // Only everything at its loudest is over, and no speaker follows that.
    (console - cartridge).clamp(i16::MIN.into(), i16::MAX.into())
}
