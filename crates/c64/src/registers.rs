//! What the chips' registers hold.

use emu6502_machine::{Machine, Register};

use crate::memory::Shown;
use crate::C64;

impl C64 {
    /// The register that the processor sees at an address now.
    pub(crate) fn find_register(&self, address: u16) -> Option<Register> {
        let (can_read, stored) = match address {
            0x0000 => (true, Some(self.port.direction)),
            0x0001 => (true, Some(self.port.data)),
            _ if self.port.at_d000() != Shown::Chips => return None,
            0xD000..=0xD3FF => {
                let register = address & 0x3F;
                let is_kept = !matches!(register, 0x13 | 0x14 | 0x19 | 0x1E | 0x1F);
                let stored = self.vic.registers[usize::from(register)];
                (register < 0x2F).then_some((true, is_kept.then_some(stored)))?
            }
            0xD400..=0xD7FF => match address & 0x1F {
                register @ 0x00..=0x18 => (false, Some(self.sid.registers[usize::from(register)])),
                0x19..=0x1C => (true, None),
                _ => return None,
            },
            0xDC00..=0xDCFF => (true, self.cia1.stored(address as u8)),
            0xDD00..=0xDDFF => (true, self.cia2.stored(address as u8)),
            _ => return None,
        };
        Some(Register {
            reads: can_read.then(|| self.peek(address)),
            answers: if can_read { 0xFF } else { 0 },
            stored,
        })
    }
}
