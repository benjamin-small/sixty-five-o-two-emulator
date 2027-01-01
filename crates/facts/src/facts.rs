//! All the entries together, and finding the right one.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt;

use emu6502_cpu::{Mnemonic, Mode, Opcode};

use crate::text::{self, plain};
use crate::{forms, Entry, Measured, Place, TextError};

/// Our own text: the name of each file in the `text` folder, and what is in it. The order is
/// the one to show them in.
pub const TEXTS: [(&str, &str); 16] = [
    ("ideas.md", include_str!("../text/ideas.md")),
    ("registers.md", include_str!("../text/registers.md")),
    ("flags.md", include_str!("../text/flags.md")),
    ("instructions.md", include_str!("../text/instructions.md")),
    ("modes.md", include_str!("../text/modes.md")),
    ("undocumented.md", include_str!("../text/undocumented.md")),
    ("memory.md", include_str!("../text/memory.md")),
    ("c64-memory.md", include_str!("../text/c64-memory.md")),
    ("c64-video.md", include_str!("../text/c64-video.md")),
    ("c64-sound.md", include_str!("../text/c64-sound.md")),
    ("c64-timers.md", include_str!("../text/c64-timers.md")),
    ("nes-memory.md", include_str!("../text/nes-memory.md")),
    ("nes-video.md", include_str!("../text/nes-video.md")),
    ("nes-sound.md", include_str!("../text/nes-sound.md")),
    ("boards.md", include_str!("../text/boards.md")),
    ("debugger.md", include_str!("../text/debugger.md")),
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
    /// don't matter, and neither does a `$` in front.
    pub fn entry(&self, name: &str) -> Option<&Entry> {
        let name = name.trim().trim_start_matches('$');
        let is = |text: &str| text.eq_ignore_ascii_case(name);
        let last = |entry: &Entry| entry.id.rsplit('/').next().is_some_and(is);
        let mut all = self.entries.iter();
        let found = all.find(|entry| is(&entry.id));
        found
            .or_else(|| self.entries.iter().find(|entry| last(entry)))
            .or_else(|| self.entries.iter().find(|entry| is(&entry.name)))
    }

    /// The entry with this name, or else some that mention it.
    ///
    /// ```
    /// use emu6502_facts::Facts;
    ///
    /// let error = Facts::ours().find("shift left").unwrap_err();
    /// assert_eq!(error.others[0], "asl");
    /// ```
    pub fn find(&self, name: &str) -> Result<&Entry, NotFound> {
        self.entry(name).ok_or_else(|| NotFound {
            name: name.trim().to_owned(),
            others: self.search(name).iter().map(|it| it.id.clone()).collect(),
        })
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

    /// The entry for what answers at an address, given the name of what is there now: a region of
    /// the computer, or a cartridge's board for what a program stores. A register of a chip comes
    /// before the region that it is in.
    ///
    /// ```
    /// use emu6502_c64::{Machine, C64};
    /// use emu6502_facts::Facts;
    ///
    /// let facts = Facts::ours();
    /// let c64 = C64::new(emu6502_roms::open_roms());
    /// let what_is_at = |address| {
    ///     let region = c64.region_at(address)?;
    ///     Some(&*facts.at("c64", region.name, address)?.id)
    /// };
    /// assert_eq!(what_is_at(0xE000), Some("c64/kernal-rom"));
    /// // The registers of the video chip come round again every 64 bytes.
    /// assert_eq!(what_is_at(0xD051), Some("c64/d011"));
    /// ```
    pub fn at(&self, computer: &str, area: &str, address: u16) -> Option<&Entry> {
        self.nearest(address, |it| it.computer == computer && it.area == area)
    }

    /// The same, but only if there is more to say about an address than about the whole area, as
    /// for a chip's register.
    pub fn part(&self, computer: &str, area: &str, address: u16) -> Option<&Entry> {
        self.nearest(address, |it| {
            it.computer == computer && it.area == area && !it.is_whole()
        })
    }

    /// The entry with the fewest addresses around this one, among some of the places.
    fn nearest(&self, address: u16, counts: impl Fn(&Place) -> bool) -> Option<&Entry> {
        let places = self.entries.iter().flat_map(|entry| {
            let places = entry.places.iter();
            places.map(move |place| (place, entry))
        });
        places
            .filter(|(place, _)| place.contains(address) && counts(place))
            .min_by_key(|(place, _)| place.count())
            .map(|(_, entry)| entry)
    }

    /// The entry for how an instruction finds what it works on.
    pub fn mode(&self, mode: Mode) -> Option<&Entry> {
        self.entry(mode_id(mode))
    }
}

impl Facts {
    /// Everything about an entry in plain lines, for a terminal: its name, its text, what an
    /// instruction costs, and what to read next. An empty line is between the parts. The lines are
    /// as long as they are, so wrap them to fit.
    pub fn describe(&self, entry: &Entry) -> Vec<String> {
        let mut lines = Vec::new();
        let colon = if entry.meaning.is_empty() { "" } else { ": " };
        lines.push(format!("{}{colon}{}", entry.name, entry.meaning));
        for text in [&entry.short].into_iter().chain(&entry.more) {
            lines.extend([String::new(), plain(text)]);
        }
        if !entry.bits.is_empty() {
            lines.push(String::new());
        }
        for bits in &entry.bits {
            lines.push(format!("{}: {}. {}.", bits.which(), bits.name, bits.does));
        }

        let is_it = |opcode: &Opcode| entry.id.eq_ignore_ascii_case(opcode.mnemonic.name());
        if let Some(opcode) = (0..=255).map(Opcode::decode).find(is_it) {
            lines.push(String::new());
            let forms = forms(opcode.mnemonic);
            let measured: Vec<Measured> = forms.iter().filter_map(|it| it.measured).collect();
            match measured[..] {
                [] => lines.push("It never ends.".into()),
                [only] => lines.push(only.to_string()),
                [first, ..] => {
                    for form in &forms {
                        let cost = form.measured.map_or(String::new(), |it| it.cost());
                        let star = if form.undocumented { '*' } else { ' ' };
                        lines.push(format!("{star}{:<12} {cost}", form.example));
                    }
                    lines.push(first.changes());
                }
            }
        }
        if !entry.see.is_empty() {
            lines.extend([String::new(), format!("See also: {}", entry.see.join(", "))]);
        }
        lines
    }
}

/// Nothing has the name that someone asked for. Its text is ready to show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotFound {
    /// What they asked for.
    pub name: String,
    /// The entries that have it in their text, by their [`id`](Entry::id), the best first.
    pub others: Vec<String>,
}

impl fmt::Display for NotFound {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        /// More would be no help.
        const SHOWN: usize = 6;
        write!(f, "Nothing is called \"{}\"", self.name)?;
        match &self.others[..self.others.len().min(SHOWN)] {
            [] => write!(f, ", and nothing mentions it."),
            [only] => write!(f, ". Try {only}."),
            [rest @ .., last] => write!(f, ". Try {} or {last}.", rest.join(", ")),
        }
    }
}

impl core::error::Error for NotFound {}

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
