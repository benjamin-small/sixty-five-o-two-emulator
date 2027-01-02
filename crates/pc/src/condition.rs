//! Conditions for breakpoints, such as `ax = 5`.

use alloc::format;
use alloc::string::String;
use core::fmt;

use emu6502_x86::{Flags, Size, REGISTER_NAMES, SEGMENT_NAMES};

use crate::Pc;

/// What a condition looks at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Subject {
    /// A register, or half of one, by the number that instructions have for it.
    Register(u8, Size),
    /// A segment register, by its number.
    Segment(u8),
    /// The offset of the next instruction: all of it, or the low half, which is all that 16-bit code
    /// has.
    Ip(Size),
    /// A flag, by its bit.
    Flag(u8),
    /// A byte of memory.
    Byte(u32),
    /// Two bytes of memory, the low one first.
    Word(u32),
}

/// The registers with one byte, in the order that instructions number them.
const HALVES: [&str; 8] = ["AL", "CL", "DL", "BL", "AH", "CH", "DH", "BH"];

/// The flags, as Intel names them.
const FLAGS: [(&str, u8); 9] = [
    ("cf", 0),
    ("pf", 2),
    ("af", 4),
    ("zf", 6),
    ("sf", 7),
    ("tf", 8),
    ("if", 9),
    ("df", 10),
    ("of", 11),
];

impl Subject {
    /// The register or flag with this name, in either case.
    pub fn named(name: &str) -> Option<Self> {
        let place = |names: &[&str]| {
            let mut names = names.iter();
            let index = names.position(|known| known.eq_ignore_ascii_case(name));
            index.map(|index| index as u8)
        };
        for (size, names) in [(Size::Byte, HALVES), (Size::Word, REGISTER_NAMES)] {
            if let Some(register) = place(&names) {
                return Some(Self::Register(register, size));
            }
        }
        if let Some(whole) = name.strip_prefix(['e', 'E']) {
            let mut names = REGISTER_NAMES.iter();
            if let Some(index) = names.position(|known| known.eq_ignore_ascii_case(whole)) {
                return Some(Self::Register(index as u8, Size::Dword));
            }
        }
        if let Some(segment) = place(&SEGMENT_NAMES) {
            return Some(Self::Segment(segment));
        }
        if name.eq_ignore_ascii_case("ip") {
            return Some(Self::Ip(Size::Word));
        }
        if name.eq_ignore_ascii_case("eip") {
            return Some(Self::Ip(Size::Dword));
        }
        let mut flags = FLAGS.iter();
        flags
            .find(|(known, _)| known.eq_ignore_ascii_case(name))
            .map(|(_, bit)| Self::Flag(*bit))
    }

    /// Its value now. Flags are 0 or 1.
    pub fn value(self, pc: &Pc) -> u32 {
        match self {
            Self::Register(register, size) => pc.cpu.register(register, size),
            Self::Segment(segment) => pc.cpu.segments[segment as usize].selector as u32,
            Self::Ip(size) => pc.cpu.ip & size.mask(),
            Self::Flag(bit) => pc.cpu.flags.to_bits() >> bit & 1,
            Self::Byte(address) => pc.peek(address) as u32,
            Self::Word(address) => pc.peek_word(address) as u32,
        }
    }

    /// Change it, as far as the value fits. A flag is set by anything but 0. A segment goes with
    /// its register, as when a program loads that. If [its number isn't one](Pc::segment), that changes
    /// nothing.
    pub fn set(self, pc: &mut Pc, value: u32) {
        match self {
            Self::Register(register, size) => pc.cpu.set_register(register, value, size),
            Self::Segment(register) => {
                if let Some(segment) = pc.segment(value as u16) {
                    pc.cpu.segments[register as usize] = segment;
                }
            }
            Self::Ip(size) => {
                pc.cpu.ip = value & size.mask();
                pc.cpu.halted = false;
            }
            Self::Flag(bit) => {
                let others = pc.cpu.flags.to_bits() & !(1 << bit);
                pc.cpu.flags = Flags::from_bits(others | ((value != 0) as u32) << bit);
            }
            Self::Byte(address) => pc.poke(address, value as u8),
            Self::Word(address) => pc.poke_word(address, value as u16),
        }
    }

    /// How many hexadecimal digits it has. 0 for a flag.
    fn digits(self) -> usize {
        match self {
            Self::Register(_, Size::Byte) | Self::Byte(_) => 2,
            Self::Register(_, Size::Dword) | Self::Ip(Size::Dword) => 8,
            Self::Flag(_) => 0,
            _ => 4,
        }
    }
}

impl fmt::Display for Subject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match *self {
            Self::Register(register, Size::Byte) => HALVES[register as usize & 7],
            Self::Register(register, Size::Word) => REGISTER_NAMES[register as usize & 7],
            Self::Register(register, Size::Dword) => {
                return write!(f, "E{}", REGISTER_NAMES[register as usize & 7]);
            }
            Self::Segment(segment) => SEGMENT_NAMES[segment as usize % 6],
            Self::Ip(Size::Dword) => "EIP",
            Self::Ip(_) => "IP",
            Self::Flag(bit) => {
                let known = FLAGS.iter().find(|(_, it)| *it == bit);
                return write!(f, "{}", known.map_or("?", |it| it.0).to_ascii_uppercase());
            }
            Self::Byte(address) => return write!(f, "${address:05X}"),
            Self::Word(address) => return write!(f, "word ${address:05X}"),
        };
        f.write_str(name)
    }
}

/// How a condition compares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum Comparison {
    Equal,
    NotEqual,
    Less,
    Greater,
}

/// One comparison that is true or false of a PC.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Condition {
    /// What to look at.
    pub subject: Subject,
    /// How to compare it.
    pub comparison: Comparison,
    /// What to compare it with.
    pub value: u32,
}

impl Condition {
    /// Whether it is true now.
    pub fn holds(&self, pc: &Pc) -> bool {
        let now = self.subject.value(pc);
        match self.comparison {
            Comparison::Equal => now == self.value,
            Comparison::NotEqual => now != self.value,
            Comparison::Less => now < self.value,
            Comparison::Greater => now > self.value,
        }
    }

    /// Read one from text, such as `ax = 5`, `zf = 1` or `word 0742:0200 > 1000`. Numbers are
    /// hexadecimal. `find` gives the address for text that names one, such as `ds:0080` or names
    /// that your app knows. It isn't asked about registers and flags.
    pub fn parse(
        text: &str,
        find: impl Fn(&str) -> Option<u32>,
    ) -> Result<Condition, ConditionError> {
        let error = |message: String| Err(ConditionError { message });
        let sign = |c| matches!(c, '=' | '<' | '>' | '!');
        let Some(start) = text.find(sign) else {
            return error("a condition is a comparison, such as ax = 5".into());
        };
        let (left, rest) = (text[..start].trim(), &text[start..]);
        // The longer ones first, as some start with the shorter ones.
        let signs = [
            ("==", Comparison::Equal),
            ("<>", Comparison::NotEqual),
            ("!=", Comparison::NotEqual),
            ("=", Comparison::Equal),
            ("<", Comparison::Less),
            (">", Comparison::Greater),
        ];
        let Some((right, comparison)) = signs
            .iter()
            .find_map(|(sign, comparison)| Some((rest.strip_prefix(sign)?.trim(), *comparison)))
        else {
            return error("compare with =, <>, < or >".into());
        };

        let subject = match left.split_once(' ') {
            Some((size, place)) if size.eq_ignore_ascii_case("word") => {
                find(place.trim()).map(Subject::Word)
            }
            _ => Subject::named(left).or_else(|| find(left).map(Subject::Byte)),
        };
        let Some(subject) = subject else {
            return error(format!("'{left}' is not a register, a flag or an address"));
        };
        let digits = subject.digits().max(1);
        let number = right.strip_prefix('$').unwrap_or(right);
        let is_good =
            (1..=digits).contains(&number.len()) && number.bytes().all(|it| it.is_ascii_hexdigit());
        let value = u32::from_str_radix(number, 16).ok().filter(|_| is_good);
        let Some(value) = value.filter(|value| subject.digits() > 0 || *value < 2) else {
            return if subject.digits() == 0 {
                error("a flag can only be 0 or 1".into())
            } else {
                let (least, most) = ("0".repeat(digits), "F".repeat(digits));
                error(format!(
                    "'{right}' is not a hexadecimal number from {least} to {most}"
                ))
            };
        };
        Ok(Condition {
            subject,
            comparison,
            value,
        })
    }
}

impl fmt::Display for Condition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = match self.comparison {
            Comparison::Equal => "=",
            Comparison::NotEqual => "<>",
            Comparison::Less => "<",
            Comparison::Greater => ">",
        };
        let digits = self.subject.digits();
        write!(f, "{} {sign} {:0digits$X}", self.subject, self.value)
    }
}

/// What is wrong with a condition's text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConditionError {
    /// In words, for the person who typed it.
    pub message: String,
}

impl fmt::Display for ConditionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl core::error::Error for ConditionError {}
