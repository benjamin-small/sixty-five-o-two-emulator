//! The keyboard and joysticks.

/// A key on the C64's keyboard.
///
/// Shift is a key like any other: hold [`Key::LeftShift`] and press
/// [`Key::Two`] for a quote mark, or let [`Key::for_char`] work it out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[rustfmt::skip]
#[allow(missing_docs)] // The names say it all.
pub enum Key {
    // In the order the keyboard is wired: eight keys to a column.
    Delete, Return, CursorRight, F7, F1, F3, F5, CursorDown,
    Three, W, A, Four, Z, S, E, LeftShift,
    Five, R, D, Six, C, F, T, X,
    Seven, Y, G, Eight, B, H, U, V,
    Nine, I, J, Zero, M, K, O, N,
    Plus, P, L, Minus, Period, Colon, At, Comma,
    Pound, Asterisk, Semicolon, Home, RightShift, Equals, UpArrow, Slash,
    One, LeftArrow, Control, Two, Space, Commodore, Q, RunStop,
    /// Not part of the grid: it is wired to the processor's NMI line.
    Restore,
}

impl Key {
    /// The key's column and row in the grid programs scan, each 0 to 7.
    /// `None` for RESTORE.
    pub const fn position(self) -> Option<(u8, u8)> {
        match self {
            Key::Restore => None,
            _ => Some((self as u8 / 8, self as u8 % 8)),
        }
    }

    /// The key that types a character, and whether to hold shift. Letters
    /// give the same key in either case.
    ///
    /// ```
    /// use emu6502_c64::Key;
    ///
    /// assert_eq!(Key::for_char('a'), Some((Key::A, false)));
    /// assert_eq!(Key::for_char('"'), Some((Key::Two, true)));
    /// assert_eq!(Key::for_char('é'), None);
    /// ```
    #[rustfmt::skip]
    pub const fn for_char(character: char) -> Option<(Key, bool)> {
        use Key::*;
        Some(match character.to_ascii_uppercase() {
            'A' => (A, false), 'B' => (B, false), 'C' => (C, false),
            'D' => (D, false), 'E' => (E, false), 'F' => (F, false),
            'G' => (G, false), 'H' => (H, false), 'I' => (I, false),
            'J' => (J, false), 'K' => (K, false), 'L' => (L, false),
            'M' => (M, false), 'N' => (N, false), 'O' => (O, false),
            'P' => (P, false), 'Q' => (Q, false), 'R' => (R, false),
            'S' => (S, false), 'T' => (T, false), 'U' => (U, false),
            'V' => (V, false), 'W' => (W, false), 'X' => (X, false),
            'Y' => (Y, false), 'Z' => (Z, false),
            '0' => (Zero, false), '1' => (One, false), '2' => (Two, false),
            '3' => (Three, false), '4' => (Four, false), '5' => (Five, false),
            '6' => (Six, false), '7' => (Seven, false), '8' => (Eight, false),
            '9' => (Nine, false),
            '!' => (One, true), '"' => (Two, true), '#' => (Three, true),
            '$' => (Four, true), '%' => (Five, true), '&' => (Six, true),
            '\'' => (Seven, true), '(' => (Eight, true), ')' => (Nine, true),
            '+' => (Plus, false), '-' => (Minus, false), '*' => (Asterisk, false),
            '/' => (Slash, false), '=' => (Equals, false), '@' => (At, false),
            '.' => (Period, false), ',' => (Comma, false),
            ':' => (Colon, false), ';' => (Semicolon, false),
            '<' => (Comma, true), '>' => (Period, true), '?' => (Slash, true),
            '[' => (Colon, true), ']' => (Semicolon, true),
            '£' => (Pound, false), '^' | '↑' => (UpArrow, false),
            '←' => (LeftArrow, false),
            ' ' => (Space, false), '\n' | '\r' => (Return, false),
            _ => return None,
        })
    }
}

/// Which keys are down.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Keyboard {
    /// One byte per column, with a bit set for each row whose key is down.
    pub columns: [u8; 8],
    /// Whether RESTORE is down.
    pub restore: bool,
}

impl Keyboard {
    /// Push a key down. It stays down until released.
    pub fn press(&mut self, key: Key) {
        self.set(key, true);
    }

    /// Let a key go.
    pub fn release(&mut self, key: Key) {
        self.set(key, false);
    }

    /// Let every key go.
    pub fn release_all(&mut self) {
        *self = Self::default();
    }

    fn set(&mut self, key: Key, down: bool) {
        let Some((column, row)) = key.position() else {
            self.restore = down;
            return;
        };
        if down {
            self.columns[column as usize] |= 1 << row;
        } else {
            self.columns[column as usize] &= !(1 << row);
        }
    }

    /// Pressing a key joins a column wire to a row wire, so a low signal on
    /// either pulls down the other. Takes the signals put on the wires and
    /// returns what they settle to.
    pub(crate) fn settle(&self, mut columns: u8, mut rows: u8) -> (u8, u8) {
        if self.columns == [0; 8] {
            return (columns, rows);
        }
        loop {
            let before = (columns, rows);
            for (column, &pressed) in self.columns.iter().enumerate() {
                if columns & (1 << column) == 0 {
                    rows &= !pressed;
                }
                if pressed & !rows != 0 {
                    columns &= !(1 << column);
                }
            }
            if (columns, rows) == before {
                return before;
            }
        }
    }
}

/// A joystick. Set a field to true to push it that way.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(missing_docs)]
pub struct Joystick {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub fire: bool,
}

impl Joystick {
    /// The signals it puts on its five wires: 0 for each switch that is
    /// closed, as programs see them.
    pub fn signals(&self) -> u8 {
        let closed = [self.up, self.down, self.left, self.right, self.fire];
        closed
            .iter()
            .enumerate()
            .fold(0xFF, |wires, (bit, &on)| wires & !((on as u8) << bit))
    }
}
