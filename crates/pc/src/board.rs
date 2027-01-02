//! What the processor is wired to: memory, and the other chips.

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use emu6502_x86::Bus;

use crate::video::{WINDOW, WINDOW_SIZE};
use crate::{Access, Interrupts, Keyboard, Memory, Pc, Timer, Video};

/// Everything that a program's reads and writes can reach, at one moment.
pub(crate) struct Board<'a> {
    pub memory: &'a mut Memory,
    pub video: &'a mut Video,
    pub timer: &'a mut Timer,
    pub interrupts: &'a mut Interrupts,
    pub keyboard: &'a mut Keyboard,
    pub tried_ports: &'a mut BTreeSet<u16>,
    pub now: u64,
    pub ticks_per_second: u64,
    /// The address that the program uses for what comes next, if that isn't where it is.
    pub linear: Option<u32>,
    /// Whether what comes next is only the processor looking for a page.
    pub for_pages: bool,
}

/// Borrow the parts of a PC that the processor is wired to, and leave the processor.
macro_rules! board {
    ($pc:expr) => {
        board!($pc, None)
    };
    ($pc:expr, $linear:expr) => {
        $crate::board::Board {
            memory: &mut $pc.memory,
            video: &mut $pc.video,
            timer: &mut $pc.timer,
            interrupts: &mut $pc.interrupts,
            keyboard: &mut $pc.keyboard,
            tried_ports: &mut $pc.tried_ports,
            now: $pc.cpu.ticks,
            ticks_per_second: $pc.ticks_per_second,
            linear: $linear,
            for_pages: false,
        }
    };
}
pub(crate) use board;

/// What a PC often has at a port, of the hardware that isn't here.
fn usual_hardware(port: u16) -> &'static str {
    match port {
        0x00..=0x1F | 0x80..=0x8F | 0xC0..=0xDF => "chip that copies memory (DMA)",
        0x70 | 0x71 => "clock that runs on a battery",
        0x1F0..=0x1F7 | 0x3F6 => "hard disk",
        0x200..=0x207 => "joystick",
        0x220..=0x22F | 0x240..=0x24F => "Sound Blaster sound card",
        0x278..=0x27A | 0x378..=0x37A | 0x3BC..=0x3BE => "printer",
        0x2E8..=0x2EF | 0x2F8..=0x2FF | 0x3E8..=0x3EF | 0x3F8..=0x3FF => "serial port",
        0x330 | 0x331 => "MIDI port",
        0x388..=0x38B => "AdLib sound card",
        0x3F0..=0x3F5 | 0x3F7 => "floppy disk drive",
        _ => "something unknown",
    }
}

impl Pc {
    /// The hardware that the program has tried to use and that isn't here, by what a PC often has
    /// at those ports: `AdLib sound card (port 388)`.
    pub fn missing_hardware(&self) -> Vec<String> {
        let mut found: Vec<(&str, Vec<u16>)> = Vec::new();
        for &port in &self.tried_ports {
            let name = usual_hardware(port);
            match found.iter_mut().find(|(known, _)| *known == name) {
                Some((_, ports)) => ports.push(port),
                None => found.push((name, Vec::from([port]))),
            }
        }
        let describe = |(name, ports): (&str, Vec<u16>)| {
            let first = ports.iter().take(4).map(|port| format!("{port:X}"));
            let list = first.collect::<Vec<_>>().join(", ");
            let word = if ports.len() == 1 { "port" } else { "ports" };
            match ports.len() {
                0..=4 => format!("{name} ({word} {list})"),
                all => format!("{name} ({word} {list} and {} more)", all - 4),
            }
        };
        found.into_iter().map(describe).collect()
    }
}

/// Whether the card may answer for any of a few bytes from an address on.
#[inline(always)]
fn may_be_video(address: u32) -> bool {
    address.wrapping_sub(WINDOW - 3) < WINDOW_SIZE + 3
}

/// Whether the card may answer for an address.
#[inline(always)]
pub(crate) fn is_video(address: u32) -> bool {
    address.wrapping_sub(WINDOW) < WINDOW_SIZE
}

impl Board<'_> {
    #[cold]
    #[inline(never)]
    fn note(&mut self, address: u32, len: u32, written: Option<u32>) {
        let linear = self.linear.take();
        let for_pages = core::mem::take(&mut self.for_pages);
        for offset in 0..len {
            let physical = self.memory.resolve(address.wrapping_add(offset));
            let from = if is_video(physical) {
                self.video.peek(physical)
            } else {
                self.memory.peek(physical)
            };
            let to = written.map_or(from, |value| (value >> (8 * offset)) as u8);
            if let Some(notes) = &mut self.memory.notes {
                notes.push(Access {
                    address: linear.map_or(physical, |it| it.wrapping_add(offset)),
                    physical,
                    from,
                    to,
                    is_write: written.is_some(),
                    for_pages,
                });
            }
        }
    }

    #[inline(always)]
    fn read_row<const N: usize>(&mut self, address: u32) -> [u8; N] {
        if self.memory.notes.is_some() {
            self.note(address, N as u32, None);
        }
        let at = self.memory.resolve(address);
        if may_be_video(at) {
            return self.read_video(address);
        }
        self.memory.read_row(address)
    }

    #[inline(never)]
    fn read_video<const N: usize>(&mut self, address: u32) -> [u8; N] {
        core::array::from_fn(|offset| {
            let at = self.memory.resolve(address.wrapping_add(offset as u32));
            if is_video(at) {
                self.video.read(at)
            } else {
                self.memory.peek(at)
            }
        })
    }

    #[inline(always)]
    fn write_row<const N: usize>(&mut self, address: u32, bytes: [u8; N]) {
        if self.memory.notes.is_some() {
            let mut value = [0; 4];
            value[..N].copy_from_slice(&bytes);
            self.note(address, N as u32, Some(u32::from_le_bytes(value)));
        }
        let at = self.memory.resolve(address);
        if may_be_video(at) {
            self.write_video(address, bytes);
        } else {
            self.memory.write_row(address, bytes);
        }
    }

    #[inline(never)]
    fn write_video<const N: usize>(&mut self, address: u32, bytes: [u8; N]) {
        let at = self.memory.resolve(address);
        if is_video(at) && self.video.write_row(at, bytes) {
            return;
        }
        for (offset, byte) in bytes.into_iter().enumerate() {
            let at = self.memory.resolve(address.wrapping_add(offset as u32));
            if is_video(at) {
                self.video.write(at, byte);
            } else {
                self.memory.write_row(at, [byte]);
            }
        }
    }
}

/// How programs reach it.
impl Bus for Board<'_> {
    #[inline(always)]
    fn read(&mut self, address: u32) -> u8 {
        self.read_row::<1>(address)[0]
    }

    #[inline(always)]
    fn read_word(&mut self, address: u32) -> u16 {
        u16::from_le_bytes(self.read_row(address))
    }

    #[inline(always)]
    fn read_dword(&mut self, address: u32) -> u32 {
        u32::from_le_bytes(self.read_row(address))
    }

    #[inline(always)]
    fn write(&mut self, address: u32, value: u8) {
        self.write_row(address, [value]);
    }

    #[inline(always)]
    fn write_word(&mut self, address: u32, value: u16) {
        self.write_row(address, value.to_le_bytes());
    }

    #[inline(always)]
    fn write_dword(&mut self, address: u32, value: u32) {
        self.write_row(address, value.to_le_bytes());
    }

    /// Running a byte isn't reading it, so the card doesn't notice.
    #[inline(always)]
    fn fetch(&mut self, address: u32) -> u8 {
        let at = self.memory.resolve(address);
        if is_video(at) {
            self.video.peek(at)
        } else {
            self.memory.peek(at)
        }
    }

    #[inline(always)]
    fn uses(&mut self, linear: Option<u32>) {
        if self.memory.notes.is_some() {
            self.linear = linear;
            self.for_pages = linear.is_none();
        }
    }

    #[inline(never)]
    fn input(&mut self, port: u16) -> u8 {
        let (now, rate) = (self.now, self.ticks_per_second);
        match port {
            0x20 | 0x21 => self.interrupts.input(port),
            0xA0 => 0,
            0xA1 => self.interrupts.second_masked,
            0x40..=0x43 => self.timer.input(port, now, rate),
            0x60 | 0x64 => self.keyboard.input(port),
            0x61 => self.timer.read_speaker(now, rate),
            0x92 => (!self.memory.wraps as u8) << 1,
            _ => self.video.input(port, now, rate).unwrap_or_else(|| {
                self.tried_ports.insert(port);
                0xFF
            }),
        }
    }

    #[inline(never)]
    fn output(&mut self, port: u16, value: u8) {
        match port {
            0x20 | 0x21 => self.interrupts.output(port, value),
            0xA0 => {}
            0xA1 => self.interrupts.second_masked = value,
            0x40..=0x43 => self
                .timer
                .output(port, value, self.now, self.ticks_per_second),
            0x61 => self.timer.speaker = value & 0x0F,
            // The two ways to switch address line 20, both on bit 1.
            0x92 => self.memory.wraps = value & 2 == 0,
            0x60 if self.keyboard.switches_line_20 => {
                self.keyboard.switches_line_20 = false;
                self.memory.wraps = value & 2 == 0;
            }
            0x64 if value == 0xD1 => self.keyboard.switches_line_20 = true,
            // What the chip has there now, for the program to read at port 60h.
            0x64 if value == 0xD0 => {
                self.keyboard.code = 0xDD | (!self.memory.wraps as u8) << 1;
                self.keyboard.is_full = true;
            }
            _ => {
                if !self.video.output(port, value) {
                    self.tried_ports.insert(port);
                }
            }
        }
    }
}
