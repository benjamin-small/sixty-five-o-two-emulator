//! What a step waits for.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;
use core::fmt;
use core::str::FromStr;

use emu6502_machine::Condition;

/// Something that has to be so before a step is done. Each is one line of a lesson, such as
/// `paused at take_turnip`.
///
/// Names are the ones that a program's author gave its routines and variables. They are looked up
/// each time, as a program can move.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Check {
    /// `lives = 9`, or `by hand lives = 9`. Registers and flags only count while the machine is
    /// paused, as they say nothing at any other time.
    Is {
        /// The comparison, as [`Condition::parse`] reads it.
        condition: String,
        /// Whether someone outside the program has to have made it so.
        by_hand: bool,
    },
    /// `running`
    Running,
    /// `paused`
    Paused,
    /// `paused at take_turnip`: its first instruction runs next.
    PausedAt(String),
    /// `paused in take_turnip`: any of its instructions does.
    PausedIn(String),
    /// `paused for cheeks`: it paused because that was read, written or changed.
    PausedFor(String),
    /// `waiting at take_turnip`: a breakpoint there is on.
    WaitingAt(String),
    /// `not waiting at take_turnip`
    NotWaitingAt(String),
    /// `stepped 3`: since the step began, someone moved the paused machine on that often.
    Stepped(u32),
    /// `ticked 4`: the same, one clock cycle at a time.
    Ticked(u32),
    /// `went back`: since the step began.
    WentBack,
    /// `speed under 40000`, in clock cycles a second.
    SpeedUnder(u32),
    /// `speed over 3000`, in clock cycles a second.
    SpeedOver(u32),
    /// `speed real`: as fast as a real one.
    SpeedReal,
    /// `bank at 8000 = 3`: that bank of a cartridge shows there.
    BankIs {
        /// Where in memory.
        address: u16,
        /// Its number, in decimal, as everywhere.
        bank: u16,
    },
    /// `bank at 8000 changed`: since the step began.
    BankChanged {
        /// Where in memory.
        address: u16,
    },
}

/// What is wrong with a check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckError {
    /// In words, for whoever writes the lesson.
    pub message: String,
}

impl fmt::Display for CheckError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl core::error::Error for CheckError {}

fn error<T>(message: String) -> Result<T, CheckError> {
    Err(CheckError { message })
}

/// Whether this could be the name of something in a program.
fn is_name(text: &str) -> bool {
    let fits = |c: char| c.is_ascii_alphanumeric() || c == '_';
    !text.is_empty() && text.chars().all(fits)
}

fn name(text: &str) -> Result<String, CheckError> {
    if is_name(text) {
        Ok(text.to_owned())
    } else {
        error(format!("\"{text}\" isn't a name"))
    }
}

fn count(text: &str) -> Result<u32, CheckError> {
    match text.parse() {
        Ok(number) if number > 0 => Ok(number),
        _ => error(format!("\"{text}\" isn't a number above 0")),
    }
}

/// Make sure a comparison can be read, whatever its name turns out to be.
fn comparison(text: &str) -> Result<String, CheckError> {
    let anything = |it: &str| is_name(it).then_some(0);
    match Condition::parse(text, anything) {
        Ok(_) => Ok(text.to_owned()),
        Err(problem) => error(problem.message),
    }
}

fn bank(text: &str) -> Result<Check, CheckError> {
    let (at, rest) = text.split_once(' ').unwrap_or((text, ""));
    let Ok(address) = u16::from_str_radix(at, 16) else {
        return error(format!("\"{at}\" isn't a hexadecimal address"));
    };
    if rest == "changed" {
        return Ok(Check::BankChanged { address });
    }
    let Some(number) = rest.strip_prefix("= ") else {
        return error("a bank is checked with = and its number, or changed".into());
    };
    match number.parse() {
        Ok(bank) => Ok(Check::BankIs { address, bank }),
        Err(_) => error(format!("\"{number}\" isn't the number of a bank")),
    }
}

impl FromStr for Check {
    type Err = CheckError;

    fn from_str(text: &str) -> Result<Self, CheckError> {
        let text = text.trim();
        match text {
            "running" => return Ok(Self::Running),
            "paused" => return Ok(Self::Paused),
            "went back" => return Ok(Self::WentBack),
            "speed real" => return Ok(Self::SpeedReal),
            _ => {}
        }
        let after = |start: &str| text.strip_prefix(start).map(str::trim);
        if let Some(rest) = after("paused at ") {
            name(rest).map(Self::PausedAt)
        } else if let Some(rest) = after("paused in ") {
            name(rest).map(Self::PausedIn)
        } else if let Some(rest) = after("paused for ") {
            name(rest).map(Self::PausedFor)
        } else if let Some(rest) = after("waiting at ") {
            name(rest).map(Self::WaitingAt)
        } else if let Some(rest) = after("not waiting at ") {
            name(rest).map(Self::NotWaitingAt)
        } else if let Some(rest) = after("stepped ") {
            count(rest).map(Self::Stepped)
        } else if let Some(rest) = after("ticked ") {
            count(rest).map(Self::Ticked)
        } else if let Some(rest) = after("speed under ") {
            count(rest).map(Self::SpeedUnder)
        } else if let Some(rest) = after("speed over ") {
            count(rest).map(Self::SpeedOver)
        } else if let Some(rest) = after("bank at ") {
            bank(rest)
        } else if text.contains(['=', '<', '>', '!']) {
            let by_hand = after("by hand ");
            let condition = comparison(by_hand.unwrap_or(text))?;
            let by_hand = by_hand.is_some();
            Ok(Self::Is { condition, by_hand })
        } else {
            error(format!("there is no check \"{text}\""))
        }
    }
}

impl fmt::Display for Check {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Is { condition, by_hand } => {
                let how = if *by_hand { "by hand " } else { "" };
                write!(f, "{how}{condition}")
            }
            Self::Running => f.write_str("running"),
            Self::Paused => f.write_str("paused"),
            Self::PausedAt(name) => write!(f, "paused at {name}"),
            Self::PausedIn(name) => write!(f, "paused in {name}"),
            Self::PausedFor(name) => write!(f, "paused for {name}"),
            Self::WaitingAt(name) => write!(f, "waiting at {name}"),
            Self::NotWaitingAt(name) => write!(f, "not waiting at {name}"),
            Self::Stepped(times) => write!(f, "stepped {times}"),
            Self::Ticked(times) => write!(f, "ticked {times}"),
            Self::WentBack => f.write_str("went back"),
            Self::SpeedUnder(speed) => write!(f, "speed under {speed}"),
            Self::SpeedOver(speed) => write!(f, "speed over {speed}"),
            Self::SpeedReal => f.write_str("speed real"),
            Self::BankIs { address, bank } => write!(f, "bank at {address:04X} = {bank}"),
            Self::BankChanged { address } => write!(f, "bank at {address:04X} changed"),
        }
    }
}
