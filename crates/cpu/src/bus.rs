//! How the processor talks to everything else.

use alloc::vec::Vec;

use crate::cpu::Stage;

/// Whatever is wired to the processor's address and data lines: memory, and
/// any chips that answer at particular addresses.
pub trait Bus {
    /// Answer a read. Real chips can change state when read, so this may too.
    fn read(&mut self, address: u16) -> u8;
    /// Accept a write.
    fn write(&mut self, address: u16, value: u8);
}

/// Plain memory. Addresses past the end of the slice read as 0 and ignore
/// writes.
impl Bus for [u8] {
    fn read(&mut self, address: u16) -> u8 {
        self.get(address as usize).copied().unwrap_or(0)
    }

    fn write(&mut self, address: u16, value: u8) {
        if let Some(byte) = self.get_mut(address as usize) {
            *byte = value;
        }
    }
}

impl Bus for Vec<u8> {
    fn read(&mut self, address: u16) -> u8 {
        self.as_mut_slice().read(address)
    }

    fn write(&mut self, address: u16, value: u8) {
        self.as_mut_slice().write(address, value);
    }
}

/// What the processor is about to do on the bus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NextAccess {
    /// The address it will touch.
    pub address: u16,
    /// The value it will write, or `None` for a read.
    pub write: Option<u8>,
}

impl NextAccess {
    pub(crate) fn read(address: u16) -> Self {
        Self {
            address,
            write: None,
        }
    }

    pub(crate) fn write(address: u16, value: u8) -> Self {
        Self {
            address,
            write: Some(value),
        }
    }
}

/// What happened on the bus during one clock cycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BusCycle {
    /// The cycle's number, counting from the processor's first cycle.
    pub cycle: u64,
    /// The address that was read or written.
    pub address: u16,
    /// The value that was read or written.
    pub value: u8,
    /// True for a write, false for a read.
    pub is_write: bool,
    /// What the processor was doing.
    pub stage: Stage,
    /// True if the RDY line was low, so the read was repeated and nothing
    /// advanced.
    pub stalled: bool,
    /// True if this cycle fetched the opcode of an instruction that will run.
    pub is_opcode_fetch: bool,
    /// What another chip did on the bus instead, while it had the processor
    /// paused. Machines fill this in, if one of their chips copies memory.
    pub other: Option<OtherAccess>,
}

/// A read or write made by a chip other than the processor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OtherAccess {
    /// The address that was read or written.
    pub address: u16,
    /// The value that was read or written.
    pub value: u8,
    /// True for a write, false for a read.
    pub is_write: bool,
}
