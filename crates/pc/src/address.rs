//! Places in memory, as DOS programs name them.

use core::fmt;

use emu6502_x86::Segment;

/// A place, as a segment and how far into it.
///
/// In real mode, the segment's number says where it starts: at 16 times the number. So many
/// pairs lead to the same place.
///
/// ```
/// use emu6502_pc::Address;
///
/// let start = Address::real(0x0742, 0x0100);
/// assert_eq!(start.linear(), 0x7520);
/// assert_eq!(start.to_string(), "0742:0100");
/// ```
///
/// In protected mode a table says where it starts, and a program can change the table. So an address
/// keeps what was true when it was noted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Address {
    /// The segment's number. In protected mode, its selector.
    pub segment: u16,
    /// How many bytes from its start.
    pub offset: u32,
    /// Where it starts.
    pub base: u32,
    /// Whether it is a 32-bit segment. Offsets in it have eight digits, and code there is 32-bit
    /// code.
    pub is_wide: bool,
}

impl Address {
    /// A place in real mode.
    pub const fn real(segment: u16, offset: u16) -> Self {
        Self {
            segment,
            offset: offset as u32,
            base: segment as u32 * 16,
            is_wide: false,
        }
    }

    /// A place in a segment that the processor has in a register, in either mode.
    #[inline(always)]
    pub const fn in_segment(segment: &Segment, offset: u32) -> Self {
        Self {
            segment: segment.selector,
            offset,
            base: segment.base,
            is_wide: segment.rights.is_wide(),
        }
    }

    /// The address as one number. This is what the program uses. With pages, it can be somewhere
    /// else in memory, and [`Pc::physical`](crate::Pc::physical) says where.
    #[inline(always)]
    pub const fn linear(self) -> u32 {
        self.base.wrapping_add(self.offset)
    }

    /// The place this many bytes further. At the end of the segment it goes on at its start,
    /// as it does for programs. In protected mode a 16-bit segment can be longer than 64 KB, so from
    /// beyond that it just goes on.
    pub const fn plus(self, distance: u32) -> Self {
        let offset = self.offset.wrapping_add(distance);
        Self {
            offset: if self.is_wide || self.offset > 0xFFFF {
                offset
            } else {
                offset & 0xFFFF
            },
            ..self
        }
    }

    /// How far it is from here to another place in the same segment. It is negative if that is
    /// nearer the other way around, as a stack can go past the bottom of its segment and on from the top.
    #[inline(always)]
    pub(crate) fn distance_to(self, other: Self) -> i32 {
        let distance = other.offset.wrapping_sub(self.offset);
        if self.is_wide {
            distance as i32
        } else {
            distance as i16 as i32
        }
    }

    /// How many digits an offset in its segment has.
    pub(crate) fn digits(self) -> usize {
        if self.is_wide || self.offset > 0xFFFF {
            8
        } else {
            4
        }
    }
}

impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let digits = self.digits();
        write!(f, "{:04X}:{:0digits$X}", self.segment, self.offset)
    }
}
