//! What the chips' registers hold.

use crate::memory::Shown;
use crate::C64;

/// One register of a chip.
///
/// Storing in a register and reading it back don't always go to the same place. Reading `$D012` gives
/// the line that is being drawn, and storing there sets the one to interrupt at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Register {
    /// What reading it gives. `None` if it can only be told things, as with most of the sound chip:
    /// reading those gives whatever is left on the wires.
    pub reads: Option<u8>,
    /// What the chip was last told there, by a program or an app, as far as it keeps that. For a timer
    /// this is what it starts again from, and for a timer chip's interrupts which of them are allowed.
    /// For a clock it is the alarm, while storing there sets that.
    /// `None` if it keeps nothing, as when storing only clears something.
    pub stored: Option<u8>,
}

impl C64 {
    /// The register at an address, if the processor sees one there now. This changes nothing.
    ///
    /// ```
    /// use emu6502_c64::{Machine, Roms, C64};
    ///
    /// let mut c64 = C64::new(Roms::default());
    /// // Full volume. A program can't read that back, but you can.
    /// c64.bus_write(0xD418, 0x0F);
    /// let volume = c64.register_at(0xD418).unwrap();
    /// assert_eq!((volume.reads, volume.stored), (None, Some(0x0F)));
    /// ```
    pub fn register_at(&self, address: u16) -> Option<Register> {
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
            reads: can_read.then(|| emu6502_machine::Machine::peek(self, address)),
            stored,
        })
    }
}
