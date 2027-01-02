//! What the BIOS does for a program.
//!
//! Like DOS, it is written in Rust, and its routines have real addresses. It keeps its notes
//! where a real one does, at segment 40h, as programs look at them and change them.

mod keys;
mod modes;
mod screen;

use alloc::collections::BTreeMap;

pub(crate) use keys::key_for;

use crate::dos::{Answer, Otherwise};
use crate::{Pc, Request, COUNTS_PER_SECOND, MEMORY};

/// What the BIOS keeps track of beside its notes in memory.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Bios {
    /// The ticks until which routines asked to wait, by where their stacks are. An interrupt's
    /// routine can ask while the program that it interrupted waits.
    pub waits_until: BTreeMap<u32, u64>,
}

/// Places in the notes, as addresses.
mod note {
    pub const EQUIPMENT: u32 = 0x410;
    pub const MEMORY: u32 = 0x413;
    /// Which of the keys that change others are down, and which are switched on.
    pub const SHIFTS: u32 = 0x417;
    pub const MORE_SHIFTS: u32 = 0x418;
    /// The keys that wait to be read: where the first is, where the next one goes, and room
    /// for them.
    pub const FIRST_KEY: u32 = 0x41A;
    pub const NEXT_KEY: u32 = 0x41C;
    pub const MODE: u32 = 0x449;
    pub const COLUMNS: u32 = 0x44A;
    pub const PAGE_SIZE: u32 = 0x44C;
    pub const PAGE_START: u32 = 0x44E;
    /// Where the cursor is on each of eight pages: a column and a row.
    pub const CURSORS: u32 = 0x450;
    pub const CURSOR_SHAPE: u32 = 0x460;
    pub const PAGE: u32 = 0x462;
    pub const CARD_PORT: u32 = 0x463;
    /// How the first color card was set for this mode. Nothing uses it.
    pub const CARD_MODE: u32 = 0x465;
    pub const CARD_COLORS: u32 = 0x466;
    /// How many timer interrupts there were since midnight.
    pub const TIME: u32 = 0x46C;
    pub const MIDNIGHT: u32 = 0x470;
    /// Where the room for keys starts and ends.
    pub const KEYS_START: u32 = 0x480;
    pub const KEYS_END: u32 = 0x482;
    pub const LAST_ROW: u32 = 0x484;
    pub const LETTER: u32 = 0x485;
    pub const CARD: u32 = 0x487;
    pub const CARD_SWITCHES: u32 = 0x488;
    pub const CARD_MORE: u32 = 0x489;
    /// About the right-hand Ctrl and Alt, and the last number from the keyboard.
    pub const KEYBOARD: u32 = 0x496;
}

/// The flag that says whether a request failed.
const CARRY: u16 = 1;

/// How many timer interrupts a day has.
const DAY: u32 = 0x18_00B0;

/// Where the BIOS goes on after counting a timer interrupt.
const AFTER_TIMER: u16 = 0x180;
/// It calls the program's own routine and tells the interrupt controller: PUSH DS, PUSH AX,
/// PUSH DX, INT 1C, MOV AL,20, OUT 20,AL, POP DX, POP AX, POP DS, IRET.
const AFTER_TIMER_CODE: [u8; 13] = [
    0x1E, 0x50, 0x52, 0xCD, 0x1C, 0xB0, 0x20, 0xE6, 0x20, 0x5A, 0x58, 0x1F, 0xCF,
];

/// Numbers that count in decimal, a digit in each half.
fn decimal(number: u8) -> u8 {
    ((number / 10) << 4) | (number % 10)
}

fn from_decimal(number: u8) -> u8 {
    (number >> 4) * 10 + (number & 15)
}

impl Pc {
    /// Write the BIOS's notes and routines, and switch the text screen on.
    pub(crate) fn start_bios(&mut self) {
        // A color screen with 80 columns, and no math chip.
        self.poke_word(note::EQUIPMENT, 0x0021);
        self.poke_word(note::MEMORY, 640);
        self.start_keys();
        self.poke_word(note::CARD_PORT, 0x3D4);
        // A VGA card with 256 KB and a color screen, and 400 lines for text.
        self.poke_all(note::CARD, &[0x60, 0x09, 0x51, 0x0B]);
        let now = self.now();
        let seconds = now.hour as u64 * 3600 + now.minute as u64 * 60 + now.second as u64;
        self.set_time(seconds * COUNTS_PER_SECOND / 0x1_0000);
        // The kind of PC, and the BIOS's date, which are at the same place in all of them.
        self.poke_all(0xF_FFF5, b"01/01/90");
        self.poke(0xF_FFFE, 0xFC);
        let routine = crate::BIOS_SEGMENT as u32 * 16 + AFTER_TIMER as u32;
        self.poke_all(routine, &AFTER_TIMER_CODE);
        self.write_fonts();
        self.set_mode(3, true);
    }

    fn set_time(&mut self, interrupts: u64) {
        self.poke_all(note::TIME, &(interrupts as u32).to_le_bytes());
        self.poke(note::MIDNIGHT, 0);
    }

    fn time(&self) -> u32 {
        self.peek_word(note::TIME) as u32 | (self.peek_word(note::TIME + 2) as u32) << 16
    }

    /// Do what a program asks of the BIOS.
    pub(crate) fn answer_bios(&mut self, request: Request) -> Answer {
        match request.interrupt {
            0x08 => {
                let next = self.time() + 1;
                let is_midnight = next >= DAY;
                let next = if is_midnight { 0 } else { next };
                self.bus_write_word(note::TIME, next as u16);
                self.bus_write_word(note::TIME + 2, (next >> 16) as u16);
                if is_midnight {
                    self.bus_write(note::MIDNIGHT, 1);
                }
                return Err(Otherwise::GoesOn(AFTER_TIMER));
            }
            0x09 => self.take_code(),
            0x10 => return self.use_screen(request.number),
            0x11 => self.cpu.set_ax(self.peek_word(note::EQUIPMENT)),
            0x12 => self.cpu.set_ax(self.peek_word(note::MEMORY)),
            0x15 => return self.use_system(request.number),
            0x16 => return self.use_keys(request.number),
            0x1A => return self.use_clock(request.number),
            // Nothing changes, and that says that there is no mouse.
            0x33 => {}
            // Whether another program hands out memory. The number for "no such request" says no.
            0x67 if request.number == 0xDE => self.cpu.set_ah(0x84),
            _ => return Err(Otherwise::Unknown),
        }
        Ok(())
    }

    fn use_system(&mut self, number: u8) -> Answer {
        match number {
            0x86 => {
                let now = self.cpu.ticks;
                let stack = self.cpu.ss() as u32 * 16 + self.cpu.sp() as u32;
                let waits = &self.bios.waits_until;
                if !waits.contains_key(&stack) && waits.values().any(|&until| until > now) {
                    // Only one can wait at a time.
                    self.cpu.set_ah(0x83);
                    self.return_flag(CARRY, true);
                    return Ok(());
                }
                let micros = (self.cpu.cx() as u64) << 16 | self.cpu.dx() as u64;
                let ticks = micros as u128 * self.ticks_per_second as u128 / 1_000_000;
                let until = now.saturating_add(ticks as u64);
                let until = *self.bios.waits_until.entry(stack).or_insert(until);
                if now < until {
                    return Err(Otherwise::WaitsUntil(until));
                }
                self.bios.waits_until.remove(&stack);
                self.return_flag(CARRY, false);
            }
            // How much memory is above 1 MB, in KB.
            0x88 => {
                self.cpu.set_ax(((MEMORY >> 10) - 1024) as u16);
                self.return_flag(CARRY, false);
            }
            // The rest is for hardware that isn't there, and this is how to say so.
            _ => {
                self.cpu.set_ah(0x86);
                self.return_flag(CARRY, true);
            }
        }
        Ok(())
    }

    fn use_clock(&mut self, number: u8) -> Answer {
        match number {
            0 => {
                let time = self.time();
                self.cpu.set_cx((time >> 16) as u16);
                self.cpu.set_dx(time as u16);
                let is_midnight = self.peek(note::MIDNIGHT);
                self.cpu.set_al(is_midnight);
                self.bus_write(note::MIDNIGHT, 0);
            }
            1 => {
                let time = (self.cpu.cx() as u32) << 16 | self.cpu.dx() as u32;
                self.set_time(time as u64);
            }
            2 | 4 => {
                let now = self.now();
                if number == 2 {
                    self.cpu.set_ch(decimal(now.hour));
                    self.cpu.set_cl(decimal(now.minute));
                    self.cpu.set_dh(decimal(now.second));
                    self.cpu.set_dl(0);
                } else {
                    self.cpu.set_ch(decimal((now.year / 100) as u8));
                    self.cpu.set_cl(decimal((now.year % 100) as u8));
                    self.cpu.set_dh(decimal(now.month));
                    self.cpu.set_dl(decimal(now.day));
                }
                self.return_flag(CARRY, false);
            }
            3 | 5 => {
                let now = self.now();
                let [ch, cl, dh, dl] =
                    [self.cpu.ch(), self.cpu.cl(), self.cpu.dh(), self.cpu.dl()].map(from_decimal);
                let new = if number == 3 {
                    now.at(ch, cl, dh, 0)
                } else {
                    crate::DateTime::midnight(ch as u16 * 100 + cl as u16, dh, dl)
                        .and_then(|day| day.at(now.hour, now.minute, now.second, now.hundredths))
                };
                if let Some(new) = new {
                    self.dos.set = Some((new, self.cpu.ticks));
                }
                self.return_flag(CARRY, false);
            }
            _ => return Err(Otherwise::Unknown),
        }
        Ok(())
    }
}
