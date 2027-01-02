//! The PC's own memory.

use alloc::vec::Vec;

use crate::Pages;

/// How much memory a PC has here: 16 MB.
pub const MEMORY: usize = 16 << 20;

/// Where the BIOS is, from here up to 1 MB. Programs can't write there.
const BIOS: u32 = 0xF_0000;
const MEGABYTE: u32 = 0x10_0000;

/// A byte that was read or written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Access {
    /// Its address, as the program used it.
    pub address: u32,
    /// Where it is in memory. That is only another place while the program has pages, or while
    /// [line 20](Memory::wraps) is off.
    pub physical: u32,
    /// Its value before.
    pub from: u8,
    /// Its value after. The same as before for a read.
    pub to: u8,
    /// Whether it was written.
    pub is_write: bool,
    /// Whether the processor did it to find a page in the program's tables, and to mark it as used.
    /// The program has no part in that, so `address` is where the byte really is, like `physical`.
    pub for_pages: bool,
}

/// A PC's memory. What the video card answers for isn't in here, but in its
/// [`planes`](crate::Video::planes). [`Pc::peek`](crate::Pc::peek) looks in both.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Memory {
    /// All of it, by address.
    pub bytes: Pages,
    /// Whether address line 20 is off, so that addresses from 1 MB up lead back to 0, as on the
    /// first PCs. Programs could reach a little past 1 MB with a high segment, and some counted
    /// on this. One that wants the memory above switches the line on.
    pub wraps: bool,
    /// While this has a list, every byte that a program or DOS reads or writes is added to
    /// it. Reading an instruction to run it doesn't count.
    pub notes: Option<Vec<Access>>,
}

impl Default for Memory {
    fn default() -> Self {
        Self {
            bytes: Pages::zeros(MEMORY),
            wraps: true,
            notes: None,
        }
    }
}

impl Memory {
    /// The address that an address leads to, which is another one if it wraps. Pages come before
    /// this, and [`Pc::physical`](crate::Pc::physical) does both.
    #[inline(always)]
    pub fn resolve(&self, address: u32) -> u32 {
        if self.wraps {
            address & !MEGABYTE
        } else {
            address
        }
    }

    /// Look at a byte, without a note. Where there is no memory, every bit is 1.
    #[inline(always)]
    pub fn peek(&self, address: u32) -> u8 {
        let address = self.resolve(address) as usize;
        self.bytes.get(address).unwrap_or(0xFF)
    }

    /// Look at two bytes, the low one first.
    pub fn peek_word(&self, address: u32) -> u16 {
        u16::from_le_bytes([self.peek(address), self.peek(address.wrapping_add(1))])
    }

    /// Change a byte, even in the BIOS, without a note.
    pub fn poke(&mut self, address: u32, value: u8) {
        let address = self.resolve(address) as usize;
        self.bytes.set(address, value);
    }

    /// Change two bytes, the low one first.
    pub fn poke_word(&mut self, address: u32, value: u16) {
        let [low, high] = value.to_le_bytes();
        self.poke(address, low);
        self.poke(address.wrapping_add(1), high);
    }

    /// Change several bytes in a row.
    pub fn poke_all(&mut self, address: u32, bytes: &[u8]) {
        for (offset, byte) in bytes.iter().enumerate() {
            self.poke(address.wrapping_add(offset as u32), *byte);
        }
    }

    #[inline(always)]
    fn is_fixed(address: u32) -> bool {
        address.wrapping_sub(BIOS) < MEGABYTE - BIOS
    }

    #[inline(always)]
    pub(crate) fn read_row<const N: usize>(&self, address: u32) -> [u8; N] {
        let at = self.resolve(address);
        self.bytes.row(at as usize).unwrap_or_else(|| {
            core::array::from_fn(|offset| self.peek(address.wrapping_add(offset as u32)))
        })
    }

    #[inline(always)]
    pub(crate) fn write_row<const N: usize>(&mut self, address: u32, bytes: [u8; N]) {
        let at = self.resolve(address);
        if !Self::is_fixed(at) && self.bytes.set_row(at as usize, bytes) {
            return;
        }
        for (offset, byte) in bytes.into_iter().enumerate() {
            let address = self.resolve(address.wrapping_add(offset as u32));
            if !Self::is_fixed(address) {
                self.bytes.set(address as usize, byte);
            }
        }
    }
}
