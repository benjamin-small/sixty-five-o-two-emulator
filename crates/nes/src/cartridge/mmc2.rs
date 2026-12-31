//! Nintendo's MMC2, in Punch-Out!!, and the MMC4, which came after it.

use super::Mirroring;

/// The MMC2 or the MMC4, which have the same registers.
///
/// They can change the shapes partway through a line, with no help from the
/// program. Each half of the shapes has two banks to choose from. Reading shape
/// `$FD` picks the first, and shape `$FE` the second, from the next shape on. A
/// game puts those two in its picture wherever it wants the change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mmc2 {
    /// The bank of the program at `$8000`.
    pub program_bank: u8,
    /// The two banks of shapes for the left half, then the two for the right.
    pub picture_banks: [[u8; 2]; 2],
    /// Whether the second of those two was picked last, for each half.
    pub second: [bool; 2],
    /// How the screens are arranged, once a program has said.
    pub mirroring: Option<Mirroring>,
}

impl Default for Mmc2 {
    fn default() -> Self {
        Self {
            program_bank: 0,
            picture_banks: [[0; 2]; 2],
            second: [true; 2],
            mirroring: None,
        }
    }
}

impl Mmc2 {
    pub(super) fn write(&mut self, address: u16, value: u8) {
        match address >> 12 {
            0xA => self.program_bank = value & 0x0F,
            register @ 0xB..=0xE => {
                let register = register as usize - 0xB;
                self.picture_banks[register / 2][register % 2] = value & 0x1F;
            }
            0xF => {
                self.mirroring = Some(if value & 1 != 0 {
                    Mirroring::Horizontal
                } else {
                    Mirroring::Vertical
                });
            }
            _ => {}
        }
    }

    /// What a program last told it at an address, as far as it keeps that.
    pub(super) fn register_at(&self, address: u16) -> Option<u8> {
        match address >> 12 {
            0xA => Some(self.program_bank),
            register @ 0xB..=0xE => {
                let register = register as usize - 0xB;
                Some(self.picture_banks[register / 2][register % 2])
            }
            0xF => Some((self.mirroring? == Mirroring::Horizontal).into()),
            _ => None,
        }
    }

    pub(super) fn picture_bank(&self, half: usize) -> usize {
        self.picture_banks[half][self.second[half] as usize] as usize
    }

    /// The video chip has read a shape. In the left half, the MMC2 only listens
    /// for one address of each shape, and the MMC4 for eight.
    pub(super) fn picture_was_read(&mut self, address: u16, left_mask: u16) {
        let half = (address >> 12) as usize;
        let mask = if half == 0 { left_mask } else { 0x0FF8 };
        match address & mask {
            0x0FD8 => self.second[half] = false,
            0x0FE8 => self.second[half] = true,
            _ => {}
        }
    }
}
