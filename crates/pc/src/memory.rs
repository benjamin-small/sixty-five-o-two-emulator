//! What the processor sees at each address.

use alloc::vec::Vec;

use emu6502_x86::Bus;

use crate::Pages;

/// How much memory a PC has here: 8 MB.
pub const MEMORY: usize = 8 << 20;

/// Where the BIOS is, from here up to 1 MB. Programs can't write there.
const BIOS: u32 = 0xF_0000;
const MEGABYTE: u32 = 0x10_0000;

/// A byte that was read or written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Access {
    /// Where it is.
    pub address: u32,
    /// Its value before.
    pub from: u8,
    /// Its value after. The same as before for a read.
    pub to: u8,
    /// Whether it was written.
    pub is_write: bool,
}

/// A PC's memory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Memory {
    /// All of it, by address.
    pub bytes: Pages,
    /// Whether addresses from 1 MB up lead back to 0, as on the first PCs. Programs could
    /// reach a little past 1 MB with a high segment, and some counted on this.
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
    /// The address that an address leads to, which is another one if it wraps.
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

    #[cold]
    #[inline(never)]
    fn note(&mut self, address: u32, len: u32, written: Option<u32>) {
        for offset in 0..len {
            let address = self.resolve(address.wrapping_add(offset));
            let from = self.peek(address);
            let to = written.map_or(from, |value| (value >> (8 * offset)) as u8);
            if let Some(notes) = &mut self.notes {
                notes.push(Access {
                    address,
                    from,
                    to,
                    is_write: written.is_some(),
                });
            }
        }
    }

    #[inline(always)]
    fn is_fixed(address: u32) -> bool {
        address.wrapping_sub(BIOS) < MEGABYTE - BIOS
    }

    #[inline(always)]
    fn read_row<const N: usize>(&mut self, address: u32) -> [u8; N] {
        if self.notes.is_some() {
            self.note(address, N as u32, None);
        }
        let at = self.resolve(address);
        self.bytes.row(at as usize).unwrap_or_else(|| {
            core::array::from_fn(|offset| self.peek(address.wrapping_add(offset as u32)))
        })
    }

    #[inline(always)]
    fn write_row<const N: usize>(&mut self, address: u32, bytes: [u8; N]) {
        if self.notes.is_some() {
            let mut value = [0; 4];
            value[..N].copy_from_slice(&bytes);
            self.note(address, N as u32, Some(u32::from_le_bytes(value)));
        }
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

/// How programs reach it.
impl Bus for Memory {
    #[inline(always)]
    fn read(&mut self, address: u32) -> u8 {
        self.read_row::<1>(address)[0]
    }

    #[inline(always)]
    fn read_word(&mut self, address: u32) -> u16 {
        u16::from_le_bytes(self.read_row(address))
    }

    #[inline(always)]
    fn read_dword(&mut self, address: u32) -> u32 {
        u32::from_le_bytes(self.read_row(address))
    }

    #[inline(always)]
    fn write(&mut self, address: u32, value: u8) {
        self.write_row(address, [value]);
    }

    #[inline(always)]
    fn write_word(&mut self, address: u32, value: u16) {
        self.write_row(address, value.to_le_bytes());
    }

    #[inline(always)]
    fn write_dword(&mut self, address: u32, value: u32) {
        self.write_row(address, value.to_le_bytes());
    }

    #[inline(always)]
    fn fetch(&mut self, address: u32) -> u8 {
        self.peek(address)
    }
}
