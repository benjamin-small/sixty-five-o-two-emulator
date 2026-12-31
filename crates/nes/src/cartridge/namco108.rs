//! Namco's 108, which came before Nintendo's MMC3.

/// The Namco 108. Its eight registers for banks work as the MMC3's do, which was
/// made after it. It can't count lines, arrange the screens, or lay out its
/// windows in any other way.
///
/// Tengen's MIMIC-1, in Gauntlet, is the same.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Namco108 {
    /// Which of `banks` the next bank number is for.
    pub select: u8,
    /// The bank numbers: six for shapes, then two for the program.
    pub banks: [u8; 8],
}

impl Default for Namco108 {
    fn default() -> Self {
        Self {
            select: 0,
            banks: [0, 2, 4, 5, 6, 7, 0, 1],
        }
    }
}

impl Namco108 {
    pub(super) fn write(&mut self, address: u16, value: u8) {
        match (address & 0xE000, address & 1 != 0) {
            (0x8000, false) => self.select = value & 0x07,
            (0x8000, true) => self.banks[self.select as usize & 0x07] = value,
            _ => {}
        }
    }

    /// What a program last told it at an address, as far as it keeps that.
    pub(super) fn register_at(&self, address: u16) -> Option<u8> {
        match (address & 0xE000, address & 1 != 0) {
            (0x8000, false) => Some(self.select),
            (0x8000, true) => Some(self.banks[self.select as usize & 0x07]),
            _ => None,
        }
    }

    pub(super) fn program_bank(&self, window: usize, banks: usize) -> (usize, bool) {
        match window {
            0 | 1 => (self.banks[6 + window] as usize & 0x0F, false),
            _ => ((banks + window).saturating_sub(4), true),
        }
    }

    pub(super) fn picture_bank(&self, window: usize) -> usize {
        let bank = match window {
            // Two registers choose pairs, and four choose single banks.
            0..=3 => self.banks[window / 2] & !1 | (window as u8 & 1),
            _ => self.banks[window - 2],
        };
        bank as usize & 0x3F
    }
}
