//! Nintendo's MMC1, in The Legend of Zelda, Metroid and hundreds of others.

use super::{Mirroring, KB};

/// The MMC1. To save on wires it takes everything one bit at a time: a program
/// writes five times, lowest bit first, and the fifth write's address says which
/// of the chip's four registers the result goes to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mmc1 {
    /// The bits received so far, the first of them lowest.
    pub received: u8,
    /// How many bits that is, from 0 to 4.
    pub count: u8,
    /// How the banks and screens are arranged.
    pub control: u8,
    /// The bank of shapes at 0, and more on larger boards.
    pub picture_low: u8,
    /// The bank of shapes at `$1000`.
    pub picture_high: u8,
    /// The bank of the program, and whether the extra memory is off.
    pub program: u8,
    /// The cycle of the last write. The chip misses a second one right after,
    /// which instructions such as INC make.
    pub last_write: Option<u64>,
}

impl Default for Mmc1 {
    fn default() -> Self {
        Self {
            received: 0,
            count: 0,
            control: 0x0C,
            picture_low: 0,
            picture_high: 0,
            program: 0,
            last_write: None,
        }
    }
}

impl Mmc1 {
    pub(super) fn write(&mut self, address: u16, value: u8, cycle: u64) {
        let too_soon = self.last_write.is_some_and(|last| last + 1 == cycle);
        self.last_write = Some(cycle);
        if value & 0x80 != 0 {
            // The top bit starts over, and puts the last bank at $C000.
            (self.received, self.count) = (0, 0);
            self.control |= 0x0C;
            return;
        }
        if too_soon {
            return;
        }
        self.received |= (value & 1) << self.count;
        self.count += 1;
        if self.count < 5 {
            return;
        }
        let register = match address {
            0x8000..=0x9FFF => &mut self.control,
            0xA000..=0xBFFF => &mut self.picture_low,
            0xC000..=0xDFFF => &mut self.picture_high,
            _ => &mut self.program,
        };
        *register = self.received;
        (self.received, self.count) = (0, 0);
    }

    /// What one of its four registers holds, by an address that leads to it.
    pub(super) fn register_at(&self, address: u16) -> u8 {
        match address {
            0..=0x9FFF => self.control,
            0xA000..=0xBFFF => self.picture_low,
            0xC000..=0xDFFF => self.picture_high,
            _ => self.program,
        }
    }

    pub(super) fn program_bank(&self, window: usize, banks: usize) -> (usize, bool) {
        // Boards with 512 KB use a spare picture wire to choose which half.
        let half = if banks > 16 {
            self.picture_low as usize & 0x10
        } else {
            0
        };
        let last = (banks - 1) & 0x0F;
        let bank = self.program as usize & 0x0F;
        let (bank, fixed) = match (self.control >> 2 & 0b11, window) {
            // Both at once, as one large bank.
            (0 | 1, _) => (bank & !1 | window, false),
            (2, 0) => (0, true),
            (2, _) => (bank, false),
            (_, 0) => (bank, false),
            (_, _) => (last, true),
        };
        (half | bank, fixed)
    }

    /// Put a bank at `$8000`, with the last one after it.
    pub(super) fn show_program_bank(&mut self, bank: usize) {
        self.control |= 0x0C;
        self.program = self.program & 0x10 | (bank & 0x0F) as u8;
        if bank & 0x10 != self.picture_low as usize & 0x10 {
            self.picture_low ^= 0x10;
        }
    }

    pub(super) fn picture_bank(&self, window: usize) -> usize {
        match (self.control & 0x10 != 0, window) {
            // Both at once.
            (false, _) => self.picture_low as usize & !1 | window,
            (true, 0) => self.picture_low as usize,
            (true, _) => self.picture_high as usize,
        }
    }

    /// The bank of extra memory showing, or `None` if it is off.
    pub(super) fn ram_bank(&self, ram: usize, picture_ram: usize) -> Option<usize> {
        if self.program & 0x10 != 0 {
            return None;
        }
        // Boards with more memory choose with spare picture wires too, which
        // they have if the shapes need no choosing.
        let spare = self.picture_low as usize;
        Some(match ram / (8 * KB) {
            _ if picture_ram == 0 && ram <= 8 * KB => 0,
            2 => spare >> 3 & 1,
            4 => spare >> 2 & 3,
            _ => 0,
        })
    }

    pub(super) fn mirroring(&self) -> Mirroring {
        match self.control & 0b11 {
            0 => Mirroring::FirstOnly,
            1 => Mirroring::SecondOnly,
            2 => Mirroring::Vertical,
            _ => Mirroring::Horizontal,
        }
    }
}
