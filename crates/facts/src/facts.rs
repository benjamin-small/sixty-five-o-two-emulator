//! All the entries together, and finding the right one.

use alloc::string::String;
use alloc::vec::Vec;

use emu6502_cpu::{Mnemonic, Mode};

use crate::text::{self, plain};
use crate::{Entry, TextError};

/// Our own text: the name of each file in the `text` folder, and what is in it. The order is
/// the one to show them in.
pub const TEXTS: [(&str, &str); 7] = [
    ("ideas.md", include_str!("../text/ideas.md")),
    ("registers.md", include_str!("../text/registers.md")),
    ("flags.md", include_str!("../text/flags.md")),
    ("instructions.md", include_str!("../text/instructions.md")),
    ("modes.md", include_str!("../text/modes.md")),
    ("undocumented.md", include_str!("../text/undocumented.md")),
    ("computers.md", include_str!("../text/computers.md")),
];

/// A set of entries.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Facts {
    /// Every entry, in the order they are in the text.
    pub entries: Vec<Entry>,
}

impl Facts {
    /// Read entries from Markdown. Files can be put one after the other.
    pub fn read(text: &str) -> Result<Self, TextError> {
        let entries = text::read(text)?;
        Ok(Self { entries })
    }

    /// Everything that comes with this project.
    pub fn ours() -> Self {
        let read = |(file, text)| match text::read(text) {
            Ok(entries) => entries,
            // The tests read them all, so no release gets here.
            Err(error) => panic!("{file}, {error}"),
        };
        let entries = TEXTS.into_iter().flat_map(read).collect();
        Self { entries }
    }

    /// The entry with this name: `lda`, `flag/z`, or just `z` or `zero page`. Capital letters
    /// don't matter.
    pub fn entry(&self, name: &str) -> Option<&Entry> {
        let name = name.trim();
        let is = |text: &str| text.eq_ignore_ascii_case(name);
        let last = |entry: &Entry| entry.id.rsplit('/').next().is_some_and(is);
        let mut all = self.entries.iter();
        let found = all.find(|entry| is(&entry.id));
        found
            .or_else(|| self.entries.iter().find(|entry| last(entry)))
            .or_else(|| self.entries.iter().find(|entry| is(&entry.name)))
    }

    /// Every entry with all of these words in it. Those with them in their name come first, and
    /// then those that say them at once.
    pub fn search(&self, words: &str) -> Vec<&Entry> {
        let words: Vec<String> = words.split_whitespace().map(str::to_lowercase).collect();
        if words.is_empty() {
            return Vec::new();
        }
        let has = |texts: &[&str]| {
            let texts: Vec<String> = texts.iter().map(|it| plain(it).to_lowercase()).collect();
            words
                .iter()
                .all(|word| texts.iter().any(|text| text.contains(word.as_str())))
        };
        let rank = |entry: &Entry| {
            let mut texts = Vec::from([&*entry.id, &*entry.name, &*entry.meaning]);
            if has(&texts) {
                return Some(0);
            }
            texts.push(&entry.short);
            if has(&texts) {
                return Some(1);
            }
            texts.extend(entry.more.iter().map(|it| &**it));
            for bits in &entry.bits {
                texts.extend([&*bits.name, &*bits.does]);
            }
            has(&texts).then_some(2)
        };
        let mut found: Vec<(u8, &Entry)> = self
            .entries
            .iter()
            .filter_map(|entry| Some((rank(entry)?, entry)))
            .collect();
        found.sort_by_key(|(rank, _)| *rank);
        found.into_iter().map(|(_, entry)| entry).collect()
    }

    /// The entry for an instruction.
    pub fn instruction(&self, mnemonic: Mnemonic) -> Option<&Entry> {
        self.entry(mnemonic.name())
    }

    /// The entry for how an instruction finds what it works on.
    pub fn mode(&self, mode: Mode) -> Option<&Entry> {
        self.entry(mode_id(mode))
    }
}

/// What the text calls each addressing mode.
const fn mode_id(mode: Mode) -> &'static str {
    match mode {
        Mode::Implied => "mode/implied",
        Mode::Accumulator => "mode/accumulator",
        Mode::Immediate => "mode/immediate",
        Mode::ZeroPage => "mode/zero-page",
        Mode::ZeroPageX => "mode/zero-page-x",
        Mode::ZeroPageY => "mode/zero-page-y",
        Mode::Absolute => "mode/absolute",
        Mode::AbsoluteX => "mode/absolute-x",
        Mode::AbsoluteY => "mode/absolute-y",
        Mode::Indirect => "mode/indirect",
        Mode::IndirectX => "mode/indirect-x",
        Mode::IndirectY => "mode/indirect-y",
        Mode::Relative => "mode/relative",
    }
}
