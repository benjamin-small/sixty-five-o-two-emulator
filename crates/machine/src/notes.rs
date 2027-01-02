//! Names and comments that people give to addresses, and the text file they are kept in.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt;

use crate::Subject;

/// How long a name can be, so that it fits beside what it names.
const LONGEST_NAME: usize = 40;

/// What is at an address that someone named, as far as they know.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NoteKind {
    /// They didn't say.
    #[default]
    Unknown,
    /// A routine, or a place in one. A debugger can find more code from it: see
    /// [`CodeMap::known_places`](crate::CodeMap::known_places).
    Code,
    /// A variable or a table, and how many bytes it has.
    Bytes(u16),
}

/// What someone said about an address: what it is called, what it is for, or both.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Note {
    /// Where it is.
    pub address: u16,
    /// The only bank it is about, if something else can be at the same address.
    pub bank: Option<u16>,
    /// What it is called. Empty if this is only a comment.
    pub name: String,
    /// What is there.
    pub kind: NoteKind,
    /// What someone wrote about it, in one line. Empty if this is only a name.
    pub comment: String,
}

impl Note {
    /// Whether it is about an address while a bank shows there.
    fn is_at(&self, address: u16, bank: Option<u16>) -> bool {
        self.address == address && is_same_bank(self.bank, bank)
    }
}

/// Names and comments for one program.
///
/// As text, each has a line with its address, and then its name, what it is and a comment, as far
/// as it has them. That is a file for people to read and change:
///
/// ```
/// use emu6502_machine::Notes;
///
/// let notes = Notes::parse(
///     "0049 raider_spot 12        ; which turnip each is after
///      10F3 move_raider code
///      10F8                       ; the first one is the leader
///      3:8123 turn code           ; only while bank 3 shows",
/// )?;
/// assert_eq!(notes.name_at(0x10F3, None), Some("move_raider"));
/// assert_eq!(notes.comment_at(0x10F8, None), Some("the first one is the leader"));
/// assert_eq!(notes.to_string().lines().last(), Some("3:8123 turn code ; only while bank 3 shows"));
/// # Ok::<(), emu6502_machine::NotesError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Notes {
    /// All of them. An address can have several names, and then the last one is its usual one.
    pub all: Vec<Note>,
}

impl Notes {
    /// Read a file of them. Empty lines, and those that start with `;`, say nothing. Numbers of
    /// bytes are in decimal, and addresses in hexadecimal.
    ///
    /// It is less strict than [`check_name`]: a name can also be a number, such as `fade`. An app
    /// that reads both should look for a name first.
    pub fn parse(text: &str) -> Result<Self, NotesError> {
        let mut notes = Notes::default();
        // Some editors put this first.
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        for (index, line) in text.lines().enumerate() {
            let line_number = index + 1;
            let at_line = |message: String| NotesError {
                line: line_number,
                message: format!("line {line_number}{message}"),
            };
            let (said, comment) = line.split_once(';').unwrap_or((line, ""));
            let mut words = said.split_whitespace();
            let Some(place) = words.next() else { continue };
            let (bank, address) = read_place(place).ok_or_else(|| {
                at_line(format!(
                    ": '{place}' is not an address, such as 10F3 or 3:8123"
                ))
            })?;
            let (name, kind) = (words.next().unwrap_or_default(), words.next());
            let note = Note {
                address,
                bank,
                name: name.to_owned(),
                kind: match kind {
                    None => NoteKind::Unknown,
                    Some("code") => NoteKind::Code,
                    Some(word) => match word.parse() {
                        Ok(0) => return Err(at_line(format!(": '{name}' can't have 0 bytes"))),
                        Ok(count) => NoteKind::Bytes(count),
                        Err(_) => {
                            return Err(at_line(format!(
                                ": '{word}' should be code, or how many bytes it has. \
                                 A comment comes after a ;"
                            )))
                        }
                    },
                },
                comment: one_line(comment),
            };
            if let Some(word) = words.next() {
                return Err(at_line(format!(
                    ": '{word}' should come after a ;, as a comment does"
                )));
            }
            if note.name.is_empty() && note.comment.is_empty() {
                let place = place_of(bank, address);
                return Err(at_line(format!(" says nothing about {place}")));
            }
            if !note.name.is_empty() {
                let checked = check_word(name).and_then(|()| notes.check_free(name, address, bank));
                checked.map_err(|error| at_line(format!(": {error}")))?;
            }
            notes.all.push(note);
        }
        Ok(notes)
    }

    /// The name of exactly this address while a bank shows there.
    pub fn name_at(&self, address: u16, bank: Option<u16>) -> Option<&str> {
        let mut names = self.all.iter().rev();
        names
            .find(|it| it.is_at(address, bank) && !it.name.is_empty())
            .map(|it| it.name.as_str())
    }

    /// The comment at exactly this address while a bank shows there.
    pub fn comment_at(&self, address: u16, bank: Option<u16>) -> Option<&str> {
        let mut comments = self.all.iter().rev();
        comments
            .find(|it| it.is_at(address, bank) && !it.comment.is_empty())
            .map(|it| it.comment.as_str())
    }

    /// Everything with this name, in either case. Several banks can each have one.
    pub fn named<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Note> {
        self.all
            .iter()
            .filter(move |it| !it.name.is_empty() && it.name.eq_ignore_ascii_case(name))
    }

    /// Name an address, in place of any name it has here. An empty one takes its name away.
    pub fn set_name(
        &mut self,
        address: u16,
        bank: Option<u16>,
        name: &str,
        kind: NoteKind,
    ) -> Result<(), NameError> {
        if !name.is_empty() {
            check_name(name)?;
            self.check_free(name, address, bank)?;
        }
        let comment = self.comment_at(address, bank).unwrap_or_default().into();
        self.put(Note {
            address,
            bank,
            name: name.into(),
            kind,
            comment,
        });
        Ok(())
    }

    /// Write a comment at an address, in place of any that is there. An empty one takes it away.
    /// Every name of the address stays.
    pub fn set_comment(&mut self, address: u16, bank: Option<u16>, comment: &str) {
        let is_named = |it: &Note| it.is_at(address, bank) && !it.name.is_empty();
        self.all
            .retain(|it| !it.is_at(address, bank) || is_named(it));
        for note in self.all.iter_mut().filter(|it| is_named(it)) {
            note.comment.clear();
        }
        let comment = one_line(comment);
        match self.all.iter_mut().rfind(|it| is_named(it)) {
            Some(usual) => usual.comment = comment,
            None => self.insert(Note {
                address,
                bank,
                comment,
                ..Note::default()
            }),
        }
    }

    /// Put one in place of whatever is at its address.
    fn put(&mut self, note: Note) {
        self.all.retain(|it| !it.is_at(note.address, note.bank));
        self.insert(note);
    }

    /// Put one where it belongs in the order of memory, unless it says nothing.
    fn insert(&mut self, note: Note) {
        if note.name.is_empty() && note.comment.is_empty() {
            return;
        }
        let after = |it: &Note| (it.address, it.bank) > (note.address, note.bank);
        let index = self.all.iter().position(after).unwrap_or(self.all.len());
        self.all.insert(index, note);
    }

    /// Whether nothing else has a name, in any bank that can show along with this one.
    fn check_free(&self, name: &str, address: u16, bank: Option<u16>) -> Result<(), NameError> {
        let mut same = self.named(name);
        match same.find(|it| it.address != address && is_same_bank(it.bank, bank)) {
            None => Ok(()),
            Some(it) => Err(NameError {
                message: format!(
                    "'{name}' is already the name of {}",
                    place_of(it.bank, it.address)
                ),
            }),
        }
    }
}

/// The text of a file that [`Notes::parse`] reads, lowest address first.
impl fmt::Display for Notes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut all: Vec<&Note> = self.all.iter().collect();
        all.sort_by_key(|it| (it.address, it.bank));
        for note in all {
            f.write_str(&place_of(note.bank, note.address))?;
            if !note.name.is_empty() {
                write!(f, " {}", note.name)?;
                match note.kind {
                    NoteKind::Unknown => {}
                    NoteKind::Code => f.write_str(" code")?,
                    NoteKind::Bytes(count) => write!(f, " {count}")?,
                }
            }
            let comment = one_line(&note.comment);
            if !comment.is_empty() {
                write!(f, " ; {comment}")?;
            }
            f.write_str("\n")?;
        }
        Ok(())
    }
}

/// Whether someone can use a name: it has only letters, digits and underscores, and can't be
/// mistaken for a register, a flag or a hexadecimal number.
pub fn check_name(name: &str) -> Result<(), NameError> {
    check_word(name)?;
    // `face` would hide the address that someone means by it.
    match u16::from_str_radix(name, 16) {
        Ok(address) if name.len() <= 4 => Err(NameError {
            message: format!("'{name}' is also the address {address:04X}"),
        }),
        _ => Ok(()),
    }
}

/// The same for a name in a file, where it can also be a number.
fn check_word(name: &str) -> Result<(), NameError> {
    let error = |message: String| Err(NameError { message });
    let Some(first) = name.chars().next() else {
        return error("a name needs a letter".into());
    };
    let is_part = |letter: char| letter.is_ascii_alphanumeric() || letter == '_';
    if !name.chars().all(is_part) {
        return error(format!(
            "'{name}' can only have letters, digits and underscores"
        ));
    }
    if first.is_ascii_digit() {
        return error(format!(
            "'{name}' has to start with a letter or an underscore"
        ));
    }
    if let Some(subject) = Subject::named(name) {
        let what = if subject.is_flag() {
            "flag"
        } else {
            "register"
        };
        return error(format!("'{name}' is a {what}"));
    }
    if name.len() > LONGEST_NAME {
        let count = name.len();
        return error(format!(
            "a name can have up to {LONGEST_NAME} letters, and that has {count}"
        ));
    }
    Ok(())
}

/// Whether both can show at once. What names no bank is there with any.
fn is_same_bank(one: Option<u16>, other: Option<u16>) -> bool {
    one.is_none() || other.is_none() || one == other
}

/// Reads `10F3`, `$10F3` or `3:8123`.
fn read_place(text: &str) -> Option<(Option<u16>, u16)> {
    let (bank, address) = match text.split_once(':') {
        Some((bank, address)) => (Some(bank.parse().ok()?), address),
        None => (None, text),
    };
    let digits = address.strip_prefix('$').unwrap_or(address);
    // This would also take a plus sign.
    let good = digits.len() <= 4 && digits.bytes().all(|byte| byte.is_ascii_hexdigit());
    let address = good
        .then(|| u16::from_str_radix(digits, 16).ok())
        .flatten()?;
    Some((bank, address))
}

fn place_of(bank: Option<u16>, address: u16) -> String {
    match bank {
        Some(bank) => format!("{bank}:{address:04X}"),
        None => format!("{address:04X}"),
    }
}

/// Without line breaks, or spaces around it.
fn one_line(text: &str) -> String {
    text.replace(char::is_control, " ").trim().to_string()
}

/// Why something can't be used as a name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NameError {
    /// In words, for the person who typed it.
    pub message: String,
}

impl fmt::Display for NameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl core::error::Error for NameError {}

/// What is wrong with a file of names and comments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotesError {
    /// Which line it is in, counting from 1.
    pub line: usize,
    /// In words, with the line, for the person whose file it is.
    pub message: String,
}

impl fmt::Display for NotesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl core::error::Error for NotesError {}

impl core::str::FromStr for Notes {
    type Err = NotesError;

    /// [`Notes::parse`].
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Notes::parse(text)
    }
}
