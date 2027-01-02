//! The keyboard, and the chip that passes its numbers on.

use alloc::collections::VecDeque;
use alloc::vec::Vec;

macro_rules! keys {
    ($($name:ident $text:literal $code:literal $($after:ident)?),+ $(,)?) => {
        /// A key, by where it is on a US keyboard. What it types depends on the program.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        #[allow(missing_docs)] // Their names say it.
        pub enum Key {
            $($name),+
        }

        impl Key {
            /// Every key.
            pub const ALL: &'static [Self] = &[$(Self::$name),+];

            /// Its name in lower case, such as `left shift`.
            pub fn name(self) -> &'static str {
                match self { $(Self::$name => $text),+ }
            }

            /// Its number, and whether E0h comes in front of it. Letting go of it sends the same
            /// with 80h added.
            pub fn code(self) -> (u8, bool) {
                match self { $(Self::$name => ($code, false $(|| stringify!($after) == "E0")?)),+ }
            }
        }
    };
}

keys! {
    Escape "escape" 0x01,
    Digit1 "1" 0x02, Digit2 "2" 0x03, Digit3 "3" 0x04, Digit4 "4" 0x05, Digit5 "5" 0x06,
    Digit6 "6" 0x07, Digit7 "7" 0x08, Digit8 "8" 0x09, Digit9 "9" 0x0A, Digit0 "0" 0x0B,
    Minus "-" 0x0C, Equal "=" 0x0D, Backspace "backspace" 0x0E, Tab "tab" 0x0F,
    Q "q" 0x10, W "w" 0x11, E "e" 0x12, R "r" 0x13, T "t" 0x14, Y "y" 0x15, U "u" 0x16,
    I "i" 0x17, O "o" 0x18, P "p" 0x19, LeftBracket "[" 0x1A, RightBracket "]" 0x1B,
    Enter "enter" 0x1C, LeftControl "ctrl" 0x1D,
    A "a" 0x1E, S "s" 0x1F, D "d" 0x20, F "f" 0x21, G "g" 0x22, H "h" 0x23, J "j" 0x24,
    K "k" 0x25, L "l" 0x26, Semicolon ";" 0x27, Quote "'" 0x28, Backquote "`" 0x29,
    LeftShift "shift" 0x2A, Backslash "\\" 0x2B,
    Z "z" 0x2C, X "x" 0x2D, C "c" 0x2E, V "v" 0x2F, B "b" 0x30, N "n" 0x31, M "m" 0x32,
    Comma "comma" 0x33, Period "." 0x34, Slash "/" 0x35, RightShift "right shift" 0x36,
    KeypadStar "keypad *" 0x37, LeftAlt "alt" 0x38, Space "space" 0x39,
    CapsLock "caps lock" 0x3A,
    F1 "f1" 0x3B, F2 "f2" 0x3C, F3 "f3" 0x3D, F4 "f4" 0x3E, F5 "f5" 0x3F, F6 "f6" 0x40,
    F7 "f7" 0x41, F8 "f8" 0x42, F9 "f9" 0x43, F10 "f10" 0x44, F11 "f11" 0x57, F12 "f12" 0x58,
    NumLock "num lock" 0x45, ScrollLock "scroll lock" 0x46,
    Keypad7 "keypad 7" 0x47, Keypad8 "keypad 8" 0x48, Keypad9 "keypad 9" 0x49,
    KeypadMinus "keypad -" 0x4A,
    Keypad4 "keypad 4" 0x4B, Keypad5 "keypad 5" 0x4C, Keypad6 "keypad 6" 0x4D,
    KeypadPlus "keypad plus" 0x4E,
    Keypad1 "keypad 1" 0x4F, Keypad2 "keypad 2" 0x50, Keypad3 "keypad 3" 0x51,
    Keypad0 "keypad 0" 0x52, KeypadPeriod "keypad ." 0x53,
    KeypadEnter "keypad enter" 0x1C E0, RightControl "right ctrl" 0x1D E0,
    KeypadSlash "keypad /" 0x35 E0, RightAlt "right alt" 0x38 E0,
    Home "home" 0x47 E0, Up "up" 0x48 E0, PageUp "page up" 0x49 E0,
    Left "left" 0x4B E0, Right "right" 0x4D E0,
    End "end" 0x4F E0, Down "down" 0x50 E0, PageDown "page down" 0x51 E0,
    Insert "insert" 0x52 E0, Delete "delete" 0x53 E0,
}

impl Key {
    /// The key with a name, in any case. See [`Key::name`].
    pub fn named(name: &str) -> Option<Self> {
        let mut all = Self::ALL.iter().copied();
        all.find(|key| key.name().eq_ignore_ascii_case(name))
    }

    /// The key that types a character on a US keyboard, and whether shift has to be held.
    ///
    /// ```
    /// use emu6502_pc::Key;
    ///
    /// assert_eq!(Key::for_char('a'), Some((Key::A, false)));
    /// assert_eq!(Key::for_char('"'), Some((Key::Quote, true)));
    /// assert_eq!(Key::for_char('é'), None);
    /// ```
    pub fn for_char(character: char) -> Option<(Self, bool)> {
        let letter = u8::try_from(character).ok().filter(u8::is_ascii)?;
        let (code, needs_shift) = crate::bios::key_for(match letter {
            b'\n' => b'\r',
            _ => letter,
        })?;
        let mut all = Self::ALL.iter().copied();
        let key = all.find(|key| key.code() == (code, false))?;
        Some((key, needs_shift))
    }
}

/// How long a keyboard takes to send a number, as a part of a second.
const SENDS_PER_SECOND: u64 = 1000;

/// The keyboard.
///
/// It sends a number for each key that goes down, and another when it comes up. A program finds
/// them at port 60h, one by one, and an interrupt says when there is a new one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Keyboard {
    /// The keys that are down.
    pub held: Vec<Key>,
    /// Numbers that the program hasn't been given yet.
    pub sending: VecDeque<u8>,
    /// The number at port 60h.
    pub code: u8,
    /// Whether the program hasn't read that yet. The next one waits until it has.
    pub is_full: bool,
    /// Whether the next number that the program writes to port 60h switches address line 20, which
    /// this chip does too. Command D1h at port 64h asks for that.
    pub switches_line_20: bool,
    /// The tick from which the next number can come.
    pub next: u64,
    /// Whether someone may press a key at any moment. Then a program that waits for one just
    /// lets time pass. If not, waiting is an [`Event::Waiting`](crate::Event::Waiting), so that
    /// an app that only has text to give knows when to give it. An app with a screen should set
    /// this.
    pub is_live: bool,
}

impl Default for Keyboard {
    fn default() -> Self {
        Self {
            held: Vec::new(),
            sending: VecDeque::new(),
            code: 0,
            switches_line_20: false,
            is_full: false,
            next: u64::MAX,
            is_live: false,
        }
    }
}

impl Keyboard {
    /// Have a key go down. A real keyboard repeats that while it is held, and so may an app.
    pub fn press(&mut self, key: Key) {
        if !self.held.contains(&key) {
            self.held.push(key);
        }
        self.send(key, 0);
    }

    /// Let go of a key. If it isn't down, nothing happens.
    pub fn release(&mut self, key: Key) {
        if self.held.contains(&key) {
            self.held.retain(|&held| held != key);
            self.send(key, 0x80);
        }
    }

    fn send(&mut self, key: Key, up: u8) {
        // Far more than a program that still runs would leave.
        if self.sending.len() > 100 {
            return;
        }
        let (code, has_prefix) = key.code();
        if has_prefix {
            self.sending.push_back(0xE0);
        }
        self.sending.push_back(code | up);
        if self.next == u64::MAX {
            self.next = 0;
        }
    }

    /// Put the next number at port 60h, if it is time. Returns whether there is a new one.
    /// It waits until the program has read the last one, whether or not that was interrupted.
    pub fn take(&mut self, now: u64, ticks_per_second: u64) -> bool {
        if now < self.next || self.is_full {
            return false;
        }
        let Some(code) = self.sending.pop_front() else {
            self.next = u64::MAX;
            return false;
        };
        self.code = code;
        self.is_full = true;
        self.next = now + (ticks_per_second / SENDS_PER_SECOND).max(1);
        true
    }

    /// Read port 60h or 64h.
    pub fn input(&mut self, port: u16) -> u8 {
        if port == 0x64 {
            return 0x14 | self.is_full as u8;
        }
        self.is_full = false;
        self.code
    }
}
