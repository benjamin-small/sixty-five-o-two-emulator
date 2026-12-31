//! One thing, explained.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// What there is to say about one thing.
///
/// The words can have `` `code` `` and `*titles*` in them. [`spans`](crate::spans) takes those
/// apart, and [`plain`](crate::plain) leaves the marks out.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Entry {
    /// What other entries call it: `lda`, or `flag/z`.
    pub id: String,
    /// Which part of the text it is in, such as `Flags`.
    pub subject: String,
    /// `LDA`, or `The stack`.
    pub name: String,
    /// What the name is short for, such as `load A`. Empty if it isn't.
    pub meaning: String,
    /// What it is, in a sentence or two. This is enough by itself.
    pub short: String,
    /// The rest, a paragraph each.
    pub more: Vec<String>,
    /// What each bit does, for a register of a chip.
    pub bits: Vec<Bits>,
    /// Where it answers, for something that has addresses. Empty for anything else.
    pub places: Vec<Place>,
    /// The entries to read next, by their [`id`](Self::id).
    pub see: Vec<String>,
    /// A part of a guide in this project's `docs` folder, such as
    /// `debugging.md#who-called-it`. Empty if there is none.
    pub guide: String,
    /// Things to run, and what has to come of them. The tests run these.
    pub checks: Vec<String>,
    /// Pairs of instructions. The first takes one cycle less than the second.
    pub quicker: Vec<(String, String)>,
}

impl Entry {
    /// What each part of a register says when it holds this, such as `Bits 0-2, Down: 3`. Empty if this
    /// isn't about a register.
    pub fn describe_value(&self, value: u8) -> Vec<String> {
        let describe = |it: &Bits| format!("{}, {}: {}", it.which(), it.name, it.of(value));
        self.bits.iter().map(describe).collect()
    }

    /// Whether two values say the same, going by the bits that do something. The others often read as
    /// 1, whatever was stored in them.
    pub fn is_same(&self, one: u8, other: u8) -> bool {
        self.bits.iter().all(|it| it.of(one) == it.of(other))
    }
}

/// Some neighboring bits of a register.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bits {
    /// The highest of them, from 0 to 7.
    pub high: u8,
    /// The lowest. The same as `high` if there is only one.
    pub low: u8,
    /// What they are called.
    pub name: String,
    /// What they do.
    pub does: String,
}

impl Bits {
    /// Which they are, in words: `Bit 7` or `Bits 0-2`.
    pub fn which(&self) -> String {
        if self.high == self.low {
            format!("Bit {}", self.high)
        } else {
            format!("Bits {}-{}", self.low, self.high)
        }
    }

    /// What these bits are in a value, as a number of their own.
    pub fn of(&self, value: u8) -> u8 {
        let count = self.high - self.low + 1;
        (value >> self.low) & (0xFF >> (8 - count))
    }
}

/// Some addresses of a computer, and what has to be there for an entry to be about them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    /// `c64`, `nes`, or `flat` for a processor with nothing but memory.
    pub computer: String,
    /// The name of a region, such as `KERNAL ROM`, as the computer has it. For what listens to
    /// a program's stores in a cartridge, it is the name of the board, such as `MMC1`.
    pub area: String,
    /// The first address in that area. 0 for all of it.
    pub first: u16,
    /// The last address. FFFF for all of it.
    pub last: u16,
    /// How far each address is from the next: 1 for all of them, 2 for every other one, and 40
    /// in hexadecimal for a register that comes round again that often.
    pub by: u16,
}

impl Place {
    /// Whether an address in that area is one of these.
    pub fn contains(&self, address: u16) -> bool {
        (self.first..=self.last).contains(&address)
            && (address - self.first).is_multiple_of(self.by)
    }

    /// Whether this is all of an area, however large that is.
    pub fn is_whole(&self) -> bool {
        self.count() == 0x10000
    }

    /// How many addresses these are.
    pub fn count(&self) -> usize {
        usize::from((self.last - self.first) / self.by) + 1
    }
}
