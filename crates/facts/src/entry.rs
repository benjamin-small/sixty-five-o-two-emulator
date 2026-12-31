//! One thing, explained.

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
    /// What these bits are in a value, as a number of their own.
    pub fn of(&self, value: u8) -> u8 {
        let count = self.high - self.low + 1;
        (value >> self.low) & (0xFF >> (8 - count))
    }
}
