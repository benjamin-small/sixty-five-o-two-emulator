//! What the BIOS makes of the keyboard.

use super::note;
use crate::dos::{Answer, Otherwise};
use crate::Pc;

/// Bits of [`note::SHIFTS`].
const RIGHT_SHIFT: u8 = 1;
const LEFT_SHIFT: u8 = 2;
const CONTROL: u8 = 4;
const ALT: u8 = 8;
const SCROLL_LOCK: u8 = 0x10;
const NUM_LOCK: u8 = 0x20;
const CAPS_LOCK: u8 = 0x40;
const INSERT: u8 = 0x80;

/// Bits of [`note::KEYBOARD`]: which right-hand keys are down, that it has 101 keys, and that
/// the last number was the prefix E0h.
const RIGHT_CONTROL: u8 = 4;
const RIGHT_ALT: u8 = 8;
const HAS_101_KEYS: u8 = 0x10;
const HAS_PREFIX: u8 = 2;

/// Where the keys that wait are at first, from the start of segment 40h.
const ROOM: (u16, u16) = (0x1E, 0x3E);

/// What the keys 02 to 35 type without shift, and with it.
const PLAIN: &[u8; 52] = b"1234567890-=\x08\tqwertyuiop[]\r\0asdfghjkl;'`\0\\zxcvbnm,./";
const SHIFTED: &[u8; 52] = b"!@#$%^&*()_+\x08\0QWERTYUIOP{}\r\0ASDFGHJKL:\"~\0|ZXCVBNM<>?";
/// What the keys 47 to 53 type with Num Lock.
const KEYPAD: &[u8; 13] = b"789-456+1230.";

/// A key as the BIOS gives it: what it types, or 0, and its number.
type Typed = (u8, u8);

/// What a key with a number types. `is_extra` if it is one of those with a prefix.
fn typed(code: u8, is_extra: bool, shifts: u8) -> Option<Typed> {
    let has_shift = shifts & (LEFT_SHIFT | RIGHT_SHIFT) != 0;
    let (has_control, has_alt) = (shifts & CONTROL != 0, shifts & ALT != 0);
    if is_extra {
        // For the keys that aren't on the oldest keyboards, E0h says so.
        return Some(match code {
            0x1C if has_alt => (0, 0xA6),
            0x1C if has_control => (0x0A, 0xE0),
            0x1C => (b'\r', 0xE0),
            0x35 if has_alt => (0, 0xA4),
            0x35 if has_control => (0, 0x95),
            0x35 => (b'/', 0xE0),
            0x47..=0x53 if has_alt => (0, code + 0x50),
            0x47..=0x53 if has_control => (0xE0, with_control(code)?),
            0x47..=0x53 => (0xE0, code),
            _ => return None,
        });
    }
    let index = (code as usize).wrapping_sub(2);
    match code {
        0x01 if has_alt => Some((0, code)),
        0x01 => Some((0x1B, code)),
        0x39 => Some((b' ', code)),
        0x37 if has_alt => Some((0, code)),
        0x37 if has_control => Some((0, 0x96)),
        0x37 => Some((b'*', code)),
        0x02..=0x35 if has_alt => match code {
            0x02..=0x0D => Some((0, code + 0x76)),
            _ if PLAIN[index] == 0 => None,
            _ => Some((0, if code == 0x0F { 0xA5 } else { code })),
        },
        0x02..=0x35 if has_control => {
            let letter = PLAIN[index];
            let made = match (letter, code) {
                (b'a'..=b'z', _) => letter & 0x1F,
                (b'[' | b'\\' | b']', _) => letter & 0x1F,
                (_, 0x03) => return Some((0, code)),
                (_, 0x07) => 0x1E,
                (_, 0x0C) => 0x1F,
                (_, 0x0E) => 0x7F,
                (_, 0x0F) => return Some((0, 0x94)),
                (_, 0x1C) => 0x0A,
                _ => return None,
            };
            Some((made, code))
        }
        0x02..=0x35 => {
            let letter = PLAIN[index];
            let is_letter = letter.is_ascii_lowercase();
            let is_upper = has_shift != (is_letter && shifts & CAPS_LOCK != 0);
            let letter = if is_upper { SHIFTED[index] } else { letter };
            (letter != 0 || code == 0x0F).then_some((letter, code))
        }
        0x3B..=0x44 => {
            // Shift, Ctrl and Alt each have numbers of their own.
            let first = match () {
                _ if has_alt => 0x68,
                _ if has_control => 0x5E,
                _ if has_shift => 0x54,
                _ => 0x3B,
            };
            Some((0, code - 0x3B + first))
        }
        0x57 | 0x58 => {
            let first = match () {
                _ if has_alt => 0x8B,
                _ if has_control => 0x89,
                _ if has_shift => 0x87,
                _ => 0x85,
            };
            Some((0, code - 0x57 + first))
        }
        0x4A | 0x4E if has_control => Some((0, if code == 0x4A { 0x8E } else { 0x90 })),
        0x4A | 0x4E if has_alt => Some((0, code)),
        0x4A | 0x4E => Some((KEYPAD[code as usize - 0x47], code)),
        // Alt and digits would make a character by its number.
        0x47..=0x53 if has_alt => None,
        0x47..=0x53 if has_control => Some((0, with_control(code)?)),
        0x47..=0x53 if has_shift != (shifts & NUM_LOCK != 0) => {
            Some((KEYPAD[code as usize - 0x47], code))
        }
        0x47..=0x53 => Some((0, code)),
        _ => None,
    }
}

/// The numbers that arrows and their like have with Ctrl.
fn with_control(code: u8) -> Option<u8> {
    Some(match code {
        0x47 => 0x77,
        0x48 => 0x8D,
        0x49 => 0x84,
        0x4B => 0x73,
        0x4C => 0x8F,
        0x4D => 0x74,
        0x4F => 0x75,
        0x50 => 0x91,
        0x51 => 0x76,
        0x52 => 0x92,
        0x53 => 0x93,
        _ => return None,
    })
}

impl Pc {
    pub(super) fn start_keys(&mut self) {
        self.poke_word(note::KEYS_START, ROOM.0);
        self.poke_word(note::KEYS_END, ROOM.1);
        self.poke(note::KEYBOARD, HAS_101_KEYS);
        self.forget_keys();
    }

    /// Drop the keys that nobody has read.
    pub(crate) fn forget_keys(&mut self) {
        let start = self.peek_word(note::KEYS_START);
        self.poke_word(note::FIRST_KEY, start);
        self.poke_word(note::NEXT_KEY, start);
    }

    /// Take a number from the keyboard, when it interrupts.
    pub(super) fn take_code(&mut self) {
        let code = self.input(0x60);
        self.note_code(code);
        self.interrupts.finish();
    }

    fn note_code(&mut self, code: u8) {
        let about = self.peek(note::KEYBOARD);
        if code == 0xE0 {
            self.bus_write(note::KEYBOARD, about | HAS_PREFIX);
            return;
        }
        let is_extra = about & HAS_PREFIX != 0;
        let mut about = about & !HAS_PREFIX;
        let (is_up, code) = (code & 0x80 != 0, code & 0x7F);
        let mut shifts = self.peek(note::SHIFTS);
        let mut more = self.peek(note::MORE_SHIFTS);
        let hold = |all: &mut u8, bit: u8| {
            *all = if is_up { *all & !bit } else { *all | bit };
        };
        let mut switches = 0;
        match (code, is_extra) {
            (0x2A, false) => hold(&mut shifts, LEFT_SHIFT),
            (0x36, false) => hold(&mut shifts, RIGHT_SHIFT),
            (0x1D, true) => hold(&mut about, RIGHT_CONTROL),
            (0x38, true) => hold(&mut about, RIGHT_ALT),
            (0x1D, false) => hold(&mut more, 1),
            (0x38, false) => hold(&mut more, 2),
            (0x46, false) => switches = SCROLL_LOCK,
            (0x45, false) => switches = NUM_LOCK,
            (0x3A, false) => switches = CAPS_LOCK,
            (0x52, _) => switches = INSERT,
            _ => {}
        }
        if switches != 0 {
            // Held down it repeats, but that only counts once.
            if !is_up && more & switches == 0 {
                shifts ^= switches;
            }
            hold(&mut more, switches);
        }
        if matches!(code, 0x1D | 0x38) {
            let is_down = |left, right| more & left != 0 || about & right != 0;
            shifts &= !(CONTROL | ALT);
            shifts |= CONTROL * is_down(1, RIGHT_CONTROL) as u8;
            shifts |= ALT * is_down(2, RIGHT_ALT) as u8;
        }
        self.bus_write(note::KEYBOARD, about);
        self.bus_write(note::SHIFTS, shifts);
        self.bus_write(note::MORE_SHIFTS, more);
        if !is_up {
            if let Some(key) = typed(code, is_extra, shifts) {
                self.keep_key(key);
            }
        }
    }

    /// The place after another in the room for keys.
    fn after(&self, place: u16) -> u16 {
        if place + 2 >= self.peek_word(note::KEYS_END) {
            self.peek_word(note::KEYS_START)
        } else {
            place + 2
        }
    }

    /// Keep a key until a program reads it. Returns whether there was room.
    fn keep_key(&mut self, (letter, code): Typed) -> bool {
        let next = self.peek_word(note::NEXT_KEY);
        let after = self.after(next);
        if after == self.peek_word(note::FIRST_KEY) {
            return false;
        }
        self.bus_write_word(0x400 + next as u32, u16::from_le_bytes([letter, code]));
        self.bus_write_word(note::NEXT_KEY, after);
        true
    }

    /// The first key that waits. What an app typed as text comes first.
    fn first_key(&self) -> Option<Typed> {
        if let Some(&letter) = self.typed.front() {
            return Some((letter, code_for(letter)));
        }
        let first = self.peek_word(note::FIRST_KEY);
        if first == self.peek_word(note::NEXT_KEY) {
            return None;
        }
        let [letter, code] = self.peek_word(0x400 + first as u32).to_le_bytes();
        Some((letter, code))
    }

    fn drop_key(&mut self) {
        if self.typed.pop_front().is_none() {
            let first = self.peek_word(note::FIRST_KEY);
            let after = self.after(first);
            self.bus_write_word(note::FIRST_KEY, after);
        }
    }

    /// The first key as the oldest requests give it, which drop those that only newer keyboards
    /// have.
    pub(crate) fn first_old_key(&mut self) -> Option<Typed> {
        loop {
            let (letter, code) = self.first_key()?;
            match (letter, code) {
                (0xE0, 1..) => return Some((0, code)),
                (b'/', 0xE0) => return Some((letter, 0x35)),
                (_, 0xE0) => return Some((letter, 0x1C)),
                (0, 0x85..) => self.drop_key(),
                _ => return Some((letter, code)),
            }
        }
    }

    pub(crate) fn take_old_key(&mut self) -> Option<Typed> {
        let key = self.first_old_key()?;
        self.drop_key();
        Some(key)
    }

    pub(super) fn use_keys(&mut self, number: u8) -> Answer {
        match number {
            0x00 | 0x01 | 0x10 | 0x11 => {
                let key = if number & 0x10 == 0 {
                    self.first_old_key()
                } else {
                    self.first_key()
                };
                let is_asking = number & 1 != 0;
                if is_asking {
                    self.return_flag(1 << 6, key.is_none());
                }
                match key {
                    Some((letter, code)) => {
                        self.cpu.set_ax(u16::from_le_bytes([letter, code]));
                        if !is_asking {
                            self.drop_key();
                        }
                    }
                    None if is_asking => {}
                    None => return Err(Otherwise::WaitsForKey),
                }
            }
            0x02 => self.cpu.set_al(self.peek(note::SHIFTS)),
            0x12 => {
                let more = self.peek(note::MORE_SHIFTS);
                let right = self.peek(note::KEYBOARD) & (RIGHT_CONTROL | RIGHT_ALT);
                self.cpu.set_al(self.peek(note::SHIFTS));
                self.cpu.set_ah(more & 0x73 | right);
            }
            // How fast a held key repeats, which is up to the app.
            0x03 => {}
            0x05 => {
                let key = self.cpu.cx().to_le_bytes();
                let is_kept = self.keep_key(key.into());
                self.cpu.set_al(!is_kept as u8);
            }
            _ => return Err(Otherwise::Unknown),
        }
        Ok(())
    }
}

/// The number of the key that types a letter, and whether that needs shift.
pub(crate) fn key_for(letter: u8) -> Option<(u8, bool)> {
    match letter {
        0 => return None,
        0x1B => return Some((0x01, false)),
        b' ' => return Some((0x39, false)),
        _ => {}
    }
    let place = |letters: &[u8; 52]| letters.iter().position(|&it| it == letter);
    let plain = place(PLAIN).map(|index| (index, false));
    let (index, needs_shift) = plain.or_else(|| Some((place(SHIFTED)?, true)))?;
    Some((index as u8 + 2, needs_shift))
}

/// The number of the key that types a letter, also with Ctrl, or 0.
fn code_for(letter: u8) -> u8 {
    match letter {
        0x01..=0x1A if !matches!(letter, 8 | 9 | 13) => code_for(letter + 0x60),
        _ => key_for(letter).map_or(0, |(code, _)| code),
    }
}
