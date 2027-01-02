//! The words of a lesson, and what is wrong with a file.

use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt;

/// Something in a lesson's file that can't be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextError {
    /// Which line, counted from 1.
    pub line: usize,
    /// What is wrong with it.
    pub problem: String,
}

impl fmt::Display for TextError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.problem)
    }
}

impl core::error::Error for TextError {}

/// A piece of text that looks the same all through.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Span {
    /// Ordinary words.
    Words(String),
    /// Something that the app shows, such as a button. It was in `**two asterisks**`.
    Bold(String),
    /// An instruction, or a name in the program. It was in `` `backquotes` ``.
    Code(String),
    /// It was written as `[text](to)`.
    Link {
        /// The words to show.
        text: String,
        /// Where it leads, from the folder that the lesson's file is in.
        to: String,
    },
}

/// What stands between two empty lines.
pub type Paragraph = Vec<Span>;

/// Cut text at its marks. One without a partner is just a character.
pub(crate) fn spans(text: &str) -> Paragraph {
    let mut spans = Vec::new();
    let mut words = String::new();
    let mut rest = text;
    while let Some(next) = rest.chars().next() {
        if let Some((span, after)) = marked(rest) {
            if !words.is_empty() {
                spans.push(Span::Words(core::mem::take(&mut words)));
            }
            spans.push(span);
            rest = after;
        } else {
            words.push(next);
            rest = &rest[next.len_utf8()..];
        }
    }
    if !words.is_empty() {
        spans.push(Span::Words(words));
    }
    spans
}

/// The marked piece that a text begins with, if it does, and what comes after.
fn marked(text: &str) -> Option<(Span, &str)> {
    let between = |mark: &str| {
        let (inside, after) = text.strip_prefix(mark)?.split_once(mark)?;
        (!inside.is_empty()).then(|| (inside.to_string(), after))
    };
    if let Some((inside, after)) = between("**") {
        return Some((Span::Bold(inside), after));
    }
    if let Some((inside, after)) = between("`") {
        return Some((Span::Code(inside), after));
    }
    let (words, after) = text.strip_prefix('[')?.split_once("](")?;
    let (to, after) = after.split_once(')')?;
    let (text, to) = (words.to_string(), to.to_string());
    Some((Span::Link { text, to }, after))
}
