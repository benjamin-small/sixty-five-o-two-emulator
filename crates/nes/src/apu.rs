//! The sound part of the processor's chip, which Nintendo calls the APU.
//!
//! It makes no sound yet. It does keep time, as games rely on that: notes have a
//! length and end by themselves, and two of its parts can interrupt the
//! processor. One of those plays recorded sound, and pauses the processor to
//! read it.

/// How many quarters of a picture each kind of note lasts, by the number
/// programs give.
const LENGTHS: [u8; 32] = [
    10, 254, 20, 2, 40, 4, 80, 6, 160, 8, 60, 10, 14, 12, 26, 14, 12, 16, 24, 18, 48, 20, 96, 22,
    192, 24, 72, 26, 16, 28, 32, 30,
];

/// How many cycles each bit of a recording lasts, by the number programs give.
const RATES: [u16; 16] = [
    428, 380, 340, 320, 286, 254, 226, 214, 190, 160, 142, 128, 106, 84, 72, 54,
];

/// One of the four parts that play notes: two pulses, a triangle and noise.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Voice {
    /// Its four registers, as programs last wrote them.
    pub registers: [u8; 4],
    /// Whether it is switched on.
    pub enabled: bool,
    /// How much longer its note lasts. It is silent at 0.
    pub length: u8,
    /// Whether its note goes on until it is told to stop.
    pub holds: bool,
    /// A change to `holds` that takes effect after this cycle.
    pub next_holds: bool,
    /// A new length that takes effect after this cycle, unless it was just
    /// counting.
    pub next_length: Option<u8>,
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
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Apu {
    /// Two pulses, a triangle and noise.
    pub voices: [Voice; 4],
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
}

impl Apu {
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
        for voice in &mut self.voices {
            voice.holds = voice.next_holds;
            if let Some(length) = voice.next_length.take() {
                voice.length = length;
            }
        }
    }

    fn tick_frame(&mut self) {
        if self.restart_in > 0 {
            self.restart_in -= 1;
            if self.restart_in == 0 {
                self.frame_cycle = 0;
                if self.is_longer() {
                    self.count_lengths();
                }
                return;
            }
        }
        self.frame_cycle = self.frame_cycle.saturating_add(1);
        let ends_at = if self.is_longer() { 37_282 } else { 29_830 };
        match self.frame_cycle {
            14_913 => self.count_lengths(),
            29_829 if !self.is_longer() => self.count_lengths(),
            37_281 => self.count_lengths(),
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

    pub(crate) fn write(&mut self, address: u16, value: u8) {
        let (number, register) = ((address as usize - 0x4000) / 4, address as usize % 4);
        match address {
            0x4000..=0x400F => {
                let voice = &mut self.voices[number];
                voice.registers[register] = value;
                match register {
                    // The triangle keeps this in another bit.
                    0 => voice.next_holds = value & if number == 2 { 0x80 } else { 0x20 } != 0,
                    3 if voice.enabled => {
                        voice.next_length = Some(LENGTHS[value as usize >> 3]);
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

    /// Whether writing this value there starts a note or a recording.
    pub(crate) fn plays(&self, address: u16, value: u8) -> bool {
        match address {
            0x4003 | 0x4007 | 0x400B | 0x400F => {
                self.voices[(address as usize - 0x4000) / 4].enabled
            }
            0x4015 => value & 0x10 != 0,
            _ => false,
        }
    }
}
