//! How the processor talks to everything else.

use alloc::vec::Vec;

/// Whatever is wired to the processor: memory, and the chips it reaches through ports.
///
/// An address is one number here. The processor has already added the segment, and looked up the
/// page if the program uses pages.
pub trait Bus {
    /// Answer a read.
    fn read(&mut self, address: u32) -> u8;
    /// Accept a write.
    fn write(&mut self, address: u32, value: u8);

    /// Read two bytes, the low one first.
    fn read_word(&mut self, address: u32) -> u16 {
        u16::from_le_bytes([self.read(address), self.read(address.wrapping_add(1))])
    }

    /// Read four bytes, the lowest one first.
    fn read_dword(&mut self, address: u32) -> u32 {
        self.read_word(address) as u32 | (self.read_word(address.wrapping_add(2)) as u32) << 16
    }

    /// Write two bytes, the low one first.
    fn write_word(&mut self, address: u32, value: u16) {
        let [low, high] = value.to_le_bytes();
        self.write(address, low);
        self.write(address.wrapping_add(1), high);
    }

    /// Write four bytes, the lowest one first.
    fn write_dword(&mut self, address: u32, value: u32) {
        self.write_word(address, value as u16);
        self.write_word(address.wrapping_add(2), (value >> 16) as u16);
    }

    /// Read an instruction's byte. Apart from [`Bus::read`], so that a debugger can tell
    /// running a byte from reading it.
    fn fetch(&mut self, address: u32) -> u8 {
        self.read(address)
    }

    /// Hear which address the program uses for the bytes that are read or written next. Only
    /// comes while it has pages, and matters only to a debugger, as the other methods get where
    /// those bytes really are.
    ///
    /// `None` is for what the processor does by itself, to find a page in the tables and to mark it as
    /// used. That is only about where bytes really are.
    #[inline(always)]
    fn uses(&mut self, _linear: Option<u32>) {}

    /// Read a port. Ports are how a PC's processor reaches its chips. Where nothing
    /// answers, every bit reads as 1.
    fn input(&mut self, _port: u16) -> u8 {
        0xFF
    }

    /// Write to a port.
    fn output(&mut self, _port: u16, _value: u8) {}
}

/// Plain memory. Addresses past the end of the slice read as 0 and ignore writes.
impl Bus for [u8] {
    fn read(&mut self, address: u32) -> u8 {
        self.get(address as usize).copied().unwrap_or(0)
    }

    fn write(&mut self, address: u32, value: u8) {
        if let Some(byte) = self.get_mut(address as usize) {
            *byte = value;
        }
    }
}

impl Bus for Vec<u8> {
    fn read(&mut self, address: u32) -> u8 {
        self.as_mut_slice().read(address)
    }

    fn write(&mut self, address: u32, value: u8) {
        self.as_mut_slice().write(address, value);
    }
}
