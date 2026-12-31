//! Places in memory, as DOS programs name them.

use core::fmt;

/// A place, as a segment and how far into it. The address is `segment * 16 + offset`, so
/// many pairs lead to the same one.
///
/// ```
/// use emu6502_pc::Address;
///
/// let start = Address { segment: 0x0742, offset: 0x0100 };
/// assert_eq!(start.linear(), 0x7520);
/// assert_eq!(start.to_string(), "0742:0100");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Address {
    /// Where it counts from, in units of 16 bytes.
    pub segment: u16,
    /// How many bytes from there.
    pub offset: u16,
}

impl Address {
    /// The address as one number.
    pub fn linear(self) -> u32 {
        self.segment as u32 * 16 + self.offset as u32
    }

    /// The place this many bytes further. At the end of the segment it goes on at its start,
    /// as it does for programs.
    pub fn plus(self, distance: u16) -> Self {
        Self {
            offset: self.offset.wrapping_add(distance),
            ..self
        }
    }
}

impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04X}:{:04X}", self.segment, self.offset)
    }
}
