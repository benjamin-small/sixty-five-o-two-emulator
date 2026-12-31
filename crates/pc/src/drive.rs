//! The files that a program can use.

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use crate::{DateTime, Pages};

/// A file's name as DOS has it: up to eight letters, and up to three after a dot. Lowercase
/// letters become capitals.
///
/// ```
/// use emu6502_pc::Name;
///
/// let name = Name::parse("data.txt").unwrap();
/// assert_eq!(name.to_string(), "DATA.TXT");
/// assert_eq!(Name::parse("a long name.txt"), None);
/// ```
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Name(
    /// Eight letters and three, with spaces to fill them up, as in a disk's directory.
    pub [u8; 11],
);

impl Name {
    /// Read a name. `None` if DOS can't have it.
    pub fn parse(text: &str) -> Option<Self> {
        let (name, extension) = text.split_once('.').unwrap_or((text, ""));
        let fits = (1..=8).contains(&name.len())
            && extension.len() <= 3
            && name.bytes().chain(extension.bytes()).all(is_letter);
        fits.then(|| Self::from_parts(name.as_bytes(), extension.as_bytes()))
    }

    /// Read a name that a program gives, which is cut off where it is too long. `*` stands for
    /// any letters up to the end of its part, and `?` for any one.
    pub fn pattern(text: &[u8]) -> Self {
        let dot = text.iter().position(|&byte| byte == b'.');
        let (name, extension) = match dot {
            Some(dot) => (&text[..dot], &text[dot + 1..]),
            None => (text, &[][..]),
        };
        Self::from_parts(name, extension)
    }

    fn from_parts(name: &[u8], extension: &[u8]) -> Self {
        let mut all = [b' '; 11];
        let (first, last) = all.split_at_mut(8);
        for (part, text) in [(first, name), (last, extension)] {
            for (index, &byte) in text.iter().enumerate().take(part.len()) {
                if byte == b'*' {
                    part[index..].fill(b'?');
                    break;
                }
                part[index] = byte.to_ascii_uppercase();
            }
        }
        Self(all)
    }

    /// Whether `?` or `*` stands for some of its letters.
    pub fn is_pattern(&self) -> bool {
        self.0.contains(&b'?')
    }

    /// Whether every letter is one that a name may have.
    pub fn is_valid(&self) -> bool {
        let end = |part: &[u8]| {
            part.iter()
                .rposition(|&byte| byte != b' ')
                .map_or(0, |it| it + 1)
        };
        let (first, last) = self.0.split_at(8);
        let letters = first[..end(first)].iter().chain(&last[..end(last)]);
        self.0[0] != b' ' && letters.copied().all(is_letter)
    }

    /// Whether another name fits this one, whose `?` stand for any letter.
    pub fn matches(&self, other: &Self) -> bool {
        let mut pairs = self.0.iter().zip(&other.0);
        pairs.all(|(want, have)| *want == b'?' || want == have)
    }
}

/// Whether a name may have it. DOS allows the letters past ASCII too.
fn is_letter(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte >= 0x80 || b"!#$%&'()-@^_`{}~".contains(&byte)
}

impl fmt::Display for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (name, extension) = self.0.split_at(8);
        let text = |part: &[u8]| -> String {
            let text = part.iter().map(|&byte| crate::text::character(byte));
            text.collect::<String>().trim_end().into()
        };
        f.pad(&match text(extension).as_str() {
            "" => text(name),
            extension => alloc::format!("{}.{extension}", text(name)),
        })
    }
}

impl fmt::Debug for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self}")
    }
}

/// A file on the [`Drive`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct File {
    /// Its name.
    pub name: Name,
    /// What is in it. Copies of the PC share it until one changes it.
    pub contents: Pages,
    /// When it was last changed, in the PC's time.
    pub modified: DateTime,
    /// Whether programs may only read it.
    pub is_read_only: bool,
    /// Whether a program made or changed it.
    pub is_changed: bool,
}

/// The files that a program can use: one folder, which DOS calls `C:\`.
///
/// An app puts copies of files here. What a program does to them stays here too, and the app
/// can look at it at any time.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Drive {
    /// The files, in the order that programs find them.
    pub files: Vec<File>,
    /// The names of the files that the app put here.
    pub given: Vec<Name>,
}

impl Drive {
    /// How many bytes a program can have on it. Real ones of the time were smaller.
    pub const SIZE: u64 = 256 << 20;

    /// How many bytes are left for programs to fill.
    pub fn free(&self) -> u64 {
        let used = self.files.iter().map(|file| file.contents.len() as u64);
        Self::SIZE.saturating_sub(used.sum())
    }

    /// Whether there is room for a file to become this long.
    pub(crate) fn has_room(&self, name: Name, len: u64) -> bool {
        let now = self.file(name).map_or(0, |file| file.contents.len() as u64);
        len <= now || len - now <= self.free()
    }

    /// Add a file, or replace the one with that name.
    pub fn add(&mut self, name: Name, contents: &[u8]) -> &mut File {
        if !self.given.contains(&name) {
            self.given.push(name);
        }
        self.put(File {
            name,
            contents: contents.into(),
            modified: DateTime::default(),
            is_read_only: false,
            is_changed: false,
        })
    }

    pub(crate) fn put(&mut self, file: File) -> &mut File {
        let index = self.files.iter().position(|it| it.name == file.name);
        let index = index.unwrap_or(self.files.len());
        if index == self.files.len() {
            self.files.push(file);
        } else {
            self.files[index] = file;
        }
        &mut self.files[index]
    }

    /// The file with a name.
    pub fn file(&self, name: Name) -> Option<&File> {
        self.files.iter().find(|file| file.name == name)
    }

    /// The file with a name, to change it.
    pub fn file_mut(&mut self, name: Name) -> Option<&mut File> {
        self.files.iter_mut().find(|file| file.name == name)
    }

    /// The files that programs made or changed.
    pub fn changed(&self) -> impl Iterator<Item = &File> {
        self.files.iter().filter(|file| file.is_changed)
    }

    /// The files that the app put here, and that programs deleted or renamed.
    pub fn gone(&self) -> impl Iterator<Item = Name> + '_ {
        let given = self.given.iter().copied();
        given.filter(|name| self.file(*name).is_none())
    }

    pub(crate) fn remove(&mut self, name: Name) {
        self.files.retain(|file| file.name != name);
    }

    pub(crate) fn rename(&mut self, old: Name, new: Name) {
        if let Some(file) = self.file_mut(old) {
            file.name = new;
            file.is_changed = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn names_that_dos_cant_have_are_refused() {
        for name in [
            "",
            ".txt",
            "ninechars",
            "a.html",
            "a b",
            "a.b.c",
            "a+b",
            "a/b",
            "*",
            "é",
        ] {
            // é is one letter here and two bytes, and only the bytes count.
            assert_eq!(Name::parse(name).is_some(), name == "é", "{name}");
        }
        assert_eq!(Name::parse("makefile").unwrap().to_string(), "MAKEFILE");
    }

    #[test]
    fn patterns_stand_for_names() {
        let name = Name::parse("SORT.EXE").unwrap();
        for pattern in ["*.*", "SORT.EXE", "s*.exe", "????.E?E", "*.EXE"] {
            assert!(
                Name::pattern(pattern.as_bytes()).matches(&name),
                "{pattern}"
            );
        }
        for pattern in ["*", "*.COM", "???.EXE", "SORT"] {
            assert!(
                !Name::pattern(pattern.as_bytes()).matches(&name),
                "{pattern}"
            );
        }
    }
}
