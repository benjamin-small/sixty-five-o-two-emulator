//! Nintendo's MMC3, in Super Mario Bros. 3 and hundreds of others.

use super::Mirroring;

/// The chip has to see its counting wire low for this many dots, or it takes a
/// rise for noise. That is a little over three of the processor's cycles.
const LOW_DOTS: u64 = 10;

/// The MMC3. It has eight registers for banks, and a counter that interrupts the
/// processor after a number of the picture's lines, so that a program can change
/// something partway down.
///
/// Nothing tells it about lines. It listens to one wire of the video chip's
/// addresses, A12, which rises once in each line as the chip goes from reading
/// the background's shapes to the sprites'.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mmc3 {
    /// Which of `banks` the next bank number is for, and how windows are laid
    /// out.
    pub select: u8,
    /// The bank numbers: six for shapes, then two for the program.
    pub banks: [u8; 8],
    /// How the screens are arranged, once a program has said.
    pub mirroring: Option<Mirroring>,
    /// Whether the extra memory answers.
    pub ram_enabled: bool,
    /// Whether the extra memory ignores writes.
    pub ram_protected: bool,
    /// What the counter starts from.
    pub latch: u8,
    /// How many lines are left.
    pub counter: u8,
    /// The counter starts over at the next line.
    pub reload: bool,
    /// Whether it may interrupt.
    pub enabled: bool,
    /// It is asking to interrupt the processor.
    pub interrupting: bool,
    /// Whether the wire it listens to is high.
    pub wire: bool,
    /// The dot in which that wire last went low.
    pub low_since: u64,
}

impl Default for Mmc3 {
    fn default() -> Self {
        Self {
            select: 0,
            banks: [0, 2, 4, 5, 6, 7, 0, 1],
            mirroring: None,
            ram_enabled: true,
            ram_protected: false,
            latch: 0,
            counter: 0,
            reload: false,
            enabled: false,
            interrupting: false,
            wire: false,
            low_since: 0,
        }
    }
}

impl Mmc3 {
    pub(super) fn write(&mut self, address: u16, value: u8) {
        // It looks at only a few of the address wires.
        match (address & 0xE000, address & 1 != 0) {
            (0x8000, false) => self.select = value,
            (0x8000, true) => self.banks[self.select as usize & 0x07] = value,
            (0xA000, false) => {
                self.mirroring = Some(if value & 1 != 0 {
                    Mirroring::Horizontal
                } else {
                    Mirroring::Vertical
                });
            }
            (0xA000, true) => {
                self.ram_enabled = value & 0x80 != 0;
                self.ram_protected = value & 0x40 != 0;
            }
            (0xC000, false) => self.latch = value,
            (0xC000, true) => {
                self.counter = 0;
                self.reload = true;
            }
            (_, false) => {
                self.enabled = false;
                self.interrupting = false;
            }
            (_, true) => self.enabled = true,
        }
    }

    /// What a program last told it at an address, as far as it keeps that.
    pub(super) fn register_at(&self, address: u16) -> Option<u8> {
        match (address & 0xE000, address & 1 != 0) {
            (0x8000, false) => Some(self.select),
            (0x8000, true) => Some(self.banks[self.select as usize & 0x07]),
            (0xA000, false) => Some((self.mirroring? == Mirroring::Horizontal).into()),
            (0xA000, true) => {
                Some(u8::from(self.ram_enabled) << 7 | u8::from(self.ram_protected) << 6)
            }
            (0xC000, false) => Some(self.latch),
            _ => None,
        }
    }

    pub(super) fn program_bank(&self, window: usize, banks: usize) -> (usize, bool) {
        let swapped = self.select & 0x40 != 0;
        match window {
            1 => (self.banks[7] as usize & 0x3F, false),
            3 => (banks - 1, true),
            _ if (window == 0) != swapped => (self.banks[6] as usize & 0x3F, false),
            _ => (banks.saturating_sub(2), true),
        }
    }

    pub(super) fn picture_bank(&self, window: usize) -> usize {
        let window = if self.select & 0x80 != 0 {
            window ^ 4
        } else {
            window
        };
        match window {
            // Two registers choose pairs, and four choose single banks.
            0 | 1 => self.banks[0] as usize & !1 | window,
            2 | 3 => self.banks[1] as usize & !1 | (window & 1),
            _ => self.banks[window - 2] as usize,
        }
    }

    pub(super) fn hear_picture_address(&mut self, address: u16, dots: u64) {
        let high = address & 0x1000 != 0;
        if high && !self.wire && dots.saturating_sub(self.low_since) >= LOW_DOTS {
            self.count_line();
        }
        if !high && self.wire {
            self.low_since = dots;
        }
        self.wire = high;
    }

    fn count_line(&mut self) {
        if self.counter == 0 || self.reload {
            self.counter = self.latch;
            self.reload = false;
        } else {
            self.counter -= 1;
        }
        if self.counter == 0 && self.enabled {
            self.interrupting = true;
        }
    }
}
