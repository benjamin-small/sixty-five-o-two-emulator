//! Segments: what each one allows, and the entries in memory that describe them.

use crate::instruction::Size;

/// A segment register: a stretch of memory that offsets count from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Segment {
    /// The number that programs see.
    pub selector: u16,
    /// Where it starts in memory. In real mode, 16 times the selector.
    pub base: u32,
    /// The highest offset in it, or the lowest one less 1 if it [grows
    /// down](Rights::grows_down). In real mode, `FFFF`.
    pub limit: u32,
    /// What it is, and who may use it.
    pub rights: Rights,
}

impl Segment {
    /// None at all. A program may load it, but not use it.
    pub const NONE: Self = Self {
        selector: 0,
        base: 0,
        limit: 0,
        rights: Rights(0),
    };
}

/// What a segment is, and who may use it. The bits are in the order of its entry, and the
/// methods tell them apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rights(pub u16);

impl Rights {
    /// Those of every segment in real mode: ring 0 may read and write it.
    pub const REAL_MODE: Self = Self(0x93);

    const WRITABLE: u16 = 1 << 1;
    const DOWN: u16 = 1 << 2;
    const CODE: u16 = 1 << 3;
    const PRESENT: u16 = 1 << 7;

    /// It is in memory. If not, using its selector is an error, and the system can load it then.
    pub const fn is_present(self) -> bool {
        self.0 & Self::PRESENT != 0
    }

    /// The ring that it belongs to, from 0 to 3. Only that one and those inside may use it.
    pub const fn ring(self) -> u8 {
        (self.0 >> 5 & 3) as u8
    }

    /// It is for code or data. Otherwise it is something that only the processor uses, such as
    /// a table, a task or a gate, and [`kind`](Self::kind) says what.
    pub const fn is_segment(self) -> bool {
        self.0 & 1 << 4 != 0
    }

    /// It holds code, and can't be written.
    pub const fn is_code(self) -> bool {
        self.is_segment() && self.0 & Self::CODE != 0
    }

    /// It can be read. All data can, and code only if its entry says so.
    pub const fn is_readable(self) -> bool {
        self.is_segment() && (!self.is_code() || self.0 & 2 != 0)
    }

    /// It can be written.
    pub const fn is_writable(self) -> bool {
        self.is_segment() && !self.is_code() && self.0 & Self::WRITABLE != 0
    }

    /// Code that runs in the ring of whoever calls it, rather than in its own.
    pub const fn is_conforming(self) -> bool {
        self.is_code() && self.0 & 1 << 2 != 0
    }

    /// Data that is above the limit instead of below it, for a stack that can get more room.
    pub const fn grows_down(self) -> bool {
        self.is_segment() && !self.is_code() && self.0 & Self::DOWN != 0
    }

    /// Code in it is 32-bit code, or a stack in it uses all of ESP.
    #[inline(always)]
    pub const fn is_wide(self) -> bool {
        self.0 & 1 << 10 != 0
    }

    /// For what isn't a [segment](Self::is_segment), a number from 0 to 15: 2 is a table of
    /// segments, 5 a gate to a task, and those below with 8 added are for 32 bits.
    ///
    /// | | |
    /// |---|---|
    /// | 1, 3 | a task that is free, or busy |
    /// | 4 | a gate for calls |
    /// | 6, 7 | a gate for interrupts that holds off others, or doesn't |
    pub const fn kind(self) -> u8 {
        (self.0 & 15) as u8
    }

    /// Whether plain data that grows upwards may be read, or written. Nearly everything that
    /// a program uses is, so it is asked first.
    #[inline(always)]
    pub(crate) const fn is_plain(self, to_write: bool) -> bool {
        let code = if to_write { Self::CODE } else { 0 };
        self.0 & (Self::PRESENT | Self::DOWN | Self::WRITABLE | code)
            == Self::PRESENT | Self::WRITABLE
    }
}

pub(crate) const LOCAL_TABLE: u8 = 2;
pub(crate) const TASK_GATE: u8 = 5;
/// What to add to a kind for its 32-bit form.
pub(crate) const WIDE: u8 = 8;
pub(crate) const TASK: u8 = 1;
pub(crate) const BUSY_TASK: u8 = 3;
pub(crate) const CALL_GATE: u8 = 4;

/// An entry in one of the tables that describe segments and interrupts: eight bytes, which
/// hold a segment, or a gate that leads to one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Descriptor {
    /// The first four bytes.
    pub low: u32,
    /// The last four, which say what it is.
    pub high: u32,
}

impl Descriptor {
    /// Take one from its eight bytes in memory.
    pub fn read(address: u32, peek: impl Fn(u32) -> u8) -> Self {
        let number = |place: u32| {
            let bytes = [0, 1, 2, 3].map(|byte| peek(address.wrapping_add(place + byte)));
            u32::from_le_bytes(bytes)
        };
        Self {
            low: number(0),
            high: number(4),
        }
    }

    /// Where the segment starts. Its bits are in three places.
    pub const fn base(self) -> u32 {
        self.low >> 16 | (self.high & 0xFF) << 16 | self.high & 0xFF00_0000
    }

    /// The segment's highest offset. An entry has only 20 bits for it, so a large segment
    /// counts in steps of 4 KB.
    pub const fn limit(self) -> u32 {
        let limit = self.low & 0xFFFF | self.high & 0xF_0000;
        if self.high & 1 << 23 != 0 {
            limit << 12 | 0xFFF
        } else {
            limit
        }
    }

    /// What it is, and who may use it.
    pub const fn rights(self) -> Rights {
        Rights((self.high >> 8 & 0xFF | self.high >> 12 & 0xF00) as u16)
    }

    /// What a segment register has after loading it with this selector.
    pub const fn segment(self, selector: u16) -> Segment {
        Segment {
            selector,
            base: self.base(),
            limit: self.limit(),
            rights: self.rights(),
        }
    }

    /// Where a gate leads: a selector and an offset.
    pub const fn target(self) -> (u16, u32) {
        let above = match self.gate_size() {
            Size::Dword => self.high & 0xFFFF_0000,
            _ => 0,
        };
        ((self.low >> 16) as u16, self.low & 0xFFFF | above)
    }

    /// How wide the numbers are that a gate puts on the stack.
    pub const fn gate_size(self) -> Size {
        if self.rights().kind() & WIDE != 0 {
            Size::Dword
        } else {
            Size::Word
        }
    }
}
