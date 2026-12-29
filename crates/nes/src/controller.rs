//! The controllers.

/// The buttons on a controller. True means held down.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)]
pub struct Buttons {
    /// The A button, on the right.
    pub a: bool,
    /// The B button, on its left.
    pub b: bool,
    /// The Select button.
    pub select: bool,
    /// The Start button.
    pub start: bool,
    /// Up on the direction pad.
    pub up: bool,
    /// Down on the direction pad.
    pub down: bool,
    /// Left on the direction pad.
    pub left: bool,
    /// Right on the direction pad.
    pub right: bool,
}

impl Buttons {
    /// One bit for each button, in the order the controller sends them, with A
    /// lowest.
    pub fn bits(&self) -> u8 {
        [
            self.a,
            self.b,
            self.select,
            self.start,
            self.up,
            self.down,
            self.left,
            self.right,
        ]
        .into_iter()
        .rev()
        .fold(0, |bits, held| bits << 1 | held as u8)
    }
}

/// A controller and the chip in it, which sends its buttons one at a time.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Controller {
    /// What is held down. Set this to play.
    pub buttons: Buttons,
    /// The buttons still to be sent, next one lowest.
    pub waiting: u8,
    /// While true, it keeps looking at the buttons and can only send A.
    pub looking: bool,
    /// The cycle in which it was last read. Reads right after one another reach
    /// it as a single long one.
    pub last_read: Option<u64>,
    /// What that read gave.
    pub sent: u8,
}

impl Controller {
    /// What the next read gives.
    pub fn peek(&self) -> u8 {
        if self.looking {
            self.buttons.a as u8
        } else {
            self.waiting & 1
        }
    }

    pub(crate) fn read(&mut self, cycle: u64) -> u8 {
        let is_same_read = self.last_read.is_some_and(|last| last + 1 == cycle);
        self.last_read = Some(cycle);
        if !is_same_read {
            self.look();
            self.sent = self.peek();
            // After the eighth button it sends ones.
            self.waiting = self.waiting >> 1 | 0x80;
        }
        self.sent
    }

    pub(crate) fn set_looking(&mut self, looking: bool) {
        self.look();
        self.looking = looking;
        self.look();
    }

    fn look(&mut self) {
        if self.looking {
            self.waiting = self.buttons.bits();
        }
    }
}
