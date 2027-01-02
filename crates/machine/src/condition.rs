//! Conditions for breakpoints, such as `x = 5`.

use alloc::string::String;
use core::fmt;

use crate::Machine;

/// What a condition looks at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(missing_docs)] // They are the processor's own names.
pub enum Subject {
    A,
    X,
    Y,
    Sp,
    Pc,
    Negative,
    Overflow,
    Decimal,
    InterruptDisable,
    Zero,
    Carry,
    /// A byte of memory.
    Byte(u16),
}

impl Subject {
    const NAMES: [(&'static str, Subject); 11] = [
        ("a", Subject::A),
        ("x", Subject::X),
        ("y", Subject::Y),
        ("sp", Subject::Sp),
        ("pc", Subject::Pc),
        ("n", Subject::Negative),
        ("v", Subject::Overflow),
        ("d", Subject::Decimal),
        ("i", Subject::InterruptDisable),
        ("z", Subject::Zero),
        ("c", Subject::Carry),
    ];

    /// The register or flag with these letters, in either case.
    pub fn named(name: &str) -> Option<Self> {
        let mut names = Self::NAMES.iter();
        names
            .find(|(known, _)| known.eq_ignore_ascii_case(name))
            .map(|(_, subject)| *subject)
    }

    /// The letters of a register or flag. Bytes have none.
    pub fn name(self) -> Option<&'static str> {
        let mut names = Self::NAMES.iter();
        names
            .find(|(_, subject)| *subject == self)
            .map(|(name, _)| *name)
    }

    /// Its value now. Flags are 0 or 1.
    pub fn value<M: Machine + ?Sized>(self, machine: &M) -> u16 {
        let cpu = machine.cpu();
        match self {
            Subject::A => cpu.a.into(),
            Subject::X => cpu.x.into(),
            Subject::Y => cpu.y.into(),
            Subject::Sp => cpu.sp.into(),
            Subject::Pc => cpu.pc,
            Subject::Negative => cpu.flags.negative.into(),
            Subject::Overflow => cpu.flags.overflow.into(),
            Subject::Decimal => cpu.flags.decimal.into(),
            Subject::InterruptDisable => cpu.flags.interrupt_disable.into(),
            Subject::Zero => cpu.flags.zero.into(),
            Subject::Carry => cpu.flags.carry.into(),
            Subject::Byte(address) => machine.peek(address).into(),
        }
    }

    /// Whether it is a flag, which is 0 or 1.
    pub fn is_flag(self) -> bool {
        use Subject::*;
        matches!(
            self,
            Negative | Overflow | Decimal | InterruptDisable | Zero | Carry
        )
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

/// One comparison that is true or false of a machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Condition {
    /// What to look at.
    pub subject: Subject,
    /// How to compare it.
    pub comparison: Comparison,
    /// What to compare it with.
    pub value: u16,
}

impl Condition {
    /// Whether it is true now.
    pub fn holds<M: Machine + ?Sized>(&self, machine: &M) -> bool {
        let now = self.subject.value(machine);
        match self.comparison {
            Comparison::Equal => now == self.value,
            Comparison::NotEqual => now != self.value,
            Comparison::Less => now < self.value,
            Comparison::Greater => now > self.value,
        }
    }

    /// Read one from text, such as `x = 5` or `d020 <> 0`. Numbers are
    /// hexadecimal. `find` gives the addresses of names your app knows.
    ///
    /// `a`, `c` and `d` mean the register and the flags. For the bytes at
    /// those addresses, write the zeros too: `000a`.
    pub fn parse(
        text: &str,
        find: impl Fn(&str) -> Option<u16>,
    ) -> Result<Condition, ConditionError> {
        let error = |message: String| Err(ConditionError { message });
        let sign = |c| matches!(c, '=' | '<' | '>' | '!');
        let Some(start) = text.find(sign) else {
            return error("a condition is a comparison, such as x = 5".into());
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

        let byte = || {
            find(left)
                .or_else(|| hexadecimal(left, 4))
                .map(Subject::Byte)
        };
        let Some(subject) = Subject::named(left).or_else(byte) else {
            return error(alloc::format!(
                "'{left}' is not a register, a flag or an address"
            ));
        };

        let digits = if subject == Subject::Pc { 4 } else { 2 };
        let Some(value) = hexadecimal(right, digits) else {
            let most = "F".repeat(digits);
            let least = "0".repeat(digits);
            return error(alloc::format!(
                "'{right}' is not a hexadecimal number from {least} to {most}"
            ));
        };
        if subject.is_flag() && value > 1 {
            return error("a flag can only be 0 or 1".into());
        }
        Ok(Condition {
            subject,
            comparison,
            value,
        })
    }
}

/// Up to that many hexadecimal digits, with or without a `$`.
fn hexadecimal(text: &str, digits: usize) -> Option<u16> {
    let text = text.strip_prefix('$').unwrap_or(text);
    let good = (1..=digits).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_hexdigit());
    good.then(|| u16::from_str_radix(text, 16).ok()).flatten()
}

impl fmt::Display for Condition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Subject::Byte(address) = self.subject {
            write!(f, "${address:04X}")?;
        }
        f.write_str(self.subject.name().unwrap_or_default())?;
        let sign = match self.comparison {
            Comparison::Equal => "=",
            Comparison::NotEqual => "<>",
            Comparison::Less => "<",
            Comparison::Greater => ">",
        };
        let value = self.value;
        if self.subject.is_flag() {
            write!(f, " {sign} {value}")
        } else if self.subject == Subject::Pc {
            write!(f, " {sign} {value:04X}")
        } else {
            write!(f, " {sign} {value:02X}")
        }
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

impl core::str::FromStr for Condition {
    type Err = ConditionError;

    /// [`Condition::parse`], without any names.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Condition::parse(text, |_| None)
    }
}
