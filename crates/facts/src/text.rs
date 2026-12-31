//! Reading entries from Markdown.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt;

use crate::{Bits, Entry, Place};

/// Something in the text that can't be read.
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

fn error<T>(line: usize, problem: impl Into<String>) -> Result<T, TextError> {
    let problem = problem.into();
    Err(TextError { line, problem })
}

/// Read all the entries in a text.
///
/// `# Flags` says what the ones after it are about, and whatever stands under that is for people
/// who edit the file. Each `## Z: the zero flag` begins an entry.
pub(crate) fn read(text: &str) -> Result<Vec<Entry>, TextError> {
    let mut entries: Vec<Entry> = Vec::new();
    let mut subject = String::new();
    let mut lines = text
        .lines()
        .enumerate()
        .map(|(at, line)| (at + 1, line))
        .peekable();
    while let Some((at, line)) = lines.next() {
        if let Some(title) = line.strip_prefix("# ") {
            subject = title.trim().to_owned();
        }
        let Some(heading) = line.strip_prefix("## ") else {
            continue;
        };
        let (name, meaning) = heading.split_once(": ").unwrap_or((heading, ""));
        let mut entry = Entry {
            subject: subject.clone(),
            name: name.trim().to_owned(),
            meaning: meaning.trim().to_owned(),
            ..Entry::default()
        };

        while lines.next_if(|(_, line)| line.trim().is_empty()).is_some() {}
        if lines.next_if(|(_, line)| *line == "```fact").is_none() {
            return error(
                at,
                format!("{name} needs a ```fact block under its heading"),
            );
        }
        loop {
            match lines.next() {
                Some((_, "```")) => break,
                Some((at, line)) => read_fact(&mut entry, at, line)?,
                None => return error(at, format!("the ```fact block of {name} never ends")),
            }
        }
        if entry.id.is_empty() {
            return error(at, format!("{name} has no id"));
        }
        if entries.iter().any(|it| it.id == entry.id) {
            return error(at, format!("there are two entries called {}", entry.id));
        }

        let mut paragraph = String::new();
        while let Some((at, line)) = lines.next_if(|(_, line)| !is_heading(line)) {
            let line = line.trim();
            if line.starts_with('|') {
                read_row(&mut entry, at, line)?;
            } else if line.is_empty() {
                finish(&mut entry, &mut paragraph);
            } else {
                if !paragraph.is_empty() {
                    paragraph.push(' ');
                }
                paragraph.push_str(line);
            }
        }
        finish(&mut entry, &mut paragraph);
        if entry.short.is_empty() {
            return error(at, format!("{name} says nothing"));
        }
        entries.push(entry);
    }
    Ok(entries)
}

fn is_heading(line: &str) -> bool {
    line.starts_with("# ") || line.starts_with("## ")
}

/// Put a paragraph where it belongs: the first is the short one.
fn finish(entry: &mut Entry, paragraph: &mut String) {
    if paragraph.is_empty() {
        return;
    }
    let paragraph = core::mem::take(paragraph);
    if entry.short.is_empty() {
        entry.short = paragraph;
    } else {
        entry.more.push(paragraph);
    }
}

/// One line of a `fact` block.
fn read_fact(entry: &mut Entry, at: usize, line: &str) -> Result<(), TextError> {
    let Some((key, value)) = line.split_once(": ") else {
        return error(at, format!("\"{line}\" isn't a name, a colon and a value"));
    };
    let value = value.trim().to_owned();
    match key {
        "id" => entry.id = value,
        "see" => entry.see = value.split(',').map(|it| it.trim().to_owned()).collect(),
        "guide" => entry.guide = value,
        "at" => entry.places.push(read_place(at, &value)?),
        "check" => entry.checks.push(value),
        "quicker" => match value.split_once(" than ") {
            Some((quick, slow)) => entry.quicker.push((quick.to_owned(), slow.to_owned())),
            None => return error(at, "quicker needs two instructions, with \"than\" between"),
        },
        _ => return error(at, format!("there is no such fact as \"{key}\"")),
    }
    Ok(())
}

/// `c64 KERNAL ROM`, or `c64 Video chip, D011-D3FF by 40` for some addresses in it.
fn read_place(at: usize, text: &str) -> Result<Place, TextError> {
    // A name can have a comma in it too.
    let is_address =
        |it: &str| it.len() >= 4 && it.bytes().take(4).all(|it| it.is_ascii_hexdigit());
    let (area, addresses) = text
        .rsplit_once(", ")
        .filter(|(_, rest)| is_address(rest))
        .unwrap_or((text, "0000-FFFF"));
    let Some((computer, area)) = area.split_once(' ') else {
        return error(at, "a place needs a computer and the name of an area");
    };
    let (range, by) = addresses.split_once(" by ").unwrap_or((addresses, "1"));
    let (first, last) = range.split_once('-').unwrap_or((range, range));
    let number = |digits: &str| u16::from_str_radix(digits.trim(), 16).ok();
    match (number(first), number(last), number(by)) {
        (Some(first), Some(last), Some(by)) if first <= last && by > 0 => Ok(Place {
            computer: computer.to_owned(),
            area: area.trim().to_owned(),
            first,
            last,
            by,
        }),
        _ => error(
            at,
            format!("\"{addresses}\" isn't an address, or two with a dash between"),
        ),
    }
}

/// One row of a table of bits. The first two rows are its heading and a line.
fn read_row(entry: &mut Entry, at: usize, line: &str) -> Result<(), TextError> {
    let cells: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
    let [which, name, does] = cells[..] else {
        return error(
            at,
            "a row needs three cells: bits, a name, and what they do",
        );
    };
    if which == "Bits" || which.starts_with("--") {
        return Ok(());
    }
    let (one, other) = which.split_once('-').unwrap_or((which, which));
    let (Ok(one), Ok(other)) = (one.parse::<u8>(), other.parse::<u8>()) else {
        return error(
            at,
            format!("\"{which}\" isn't a bit, or two with a dash between"),
        );
    };
    if one.max(other) > 7 {
        return error(at, "a byte has bits 0 to 7");
    }
    entry.bits.push(Bits {
        high: one.max(other),
        low: one.min(other),
        name: name.to_string(),
        does: does.to_string(),
    });
    Ok(())
}

/// How a piece of text is meant to look.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Ordinary words.
    Words,
    /// Something to type or read as code. It was in `` `backquotes` ``.
    Code,
    /// The title of a book or a game. It was in `*asterisks*`.
    Title,
}

/// A piece of text that looks the same all through.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span<'a> {
    /// How it is meant to look.
    pub kind: Kind,
    /// The words, without the marks around them.
    pub text: &'a str,
}

/// Cut text at its marks.
///
/// ```
/// use emu6502_facts::{spans, Kind};
///
/// let spans: Vec<_> = spans("`LDA` loads A.").collect();
/// assert_eq!((spans[0].kind, spans[0].text), (Kind::Code, "LDA"));
/// assert_eq!((spans[1].kind, spans[1].text), (Kind::Words, " loads A."));
/// ```
pub fn spans(text: &str) -> impl Iterator<Item = Span<'_>> {
    let mut rest = text;
    core::iter::from_fn(move || {
        if rest.is_empty() {
            return None;
        }
        for (mark, kind) in [('`', Kind::Code), ('*', Kind::Title)] {
            let inside = rest.strip_prefix(mark).and_then(|it| it.split_once(mark));
            if let Some((text, after)) = inside {
                rest = after;
                return Some(Span { kind, text });
            }
        }
        // A mark without a partner is just a character.
        let from = rest.chars().next().map_or(0, char::len_utf8);
        let end = rest[from..]
            .find(['`', '*'])
            .map_or(rest.len(), |at| from + at);
        let (text, after) = rest.split_at(end);
        rest = after;
        let kind = Kind::Words;
        Some(Span { kind, text })
    })
}

/// Text without its marks, for wherever only one kind of letter fits.
pub fn plain(text: &str) -> String {
    spans(text).map(|span| span.text).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    const FILE: &str = "\
# Flags

Sources: a book.

## Z: the zero flag

```fact
id: flag/z
see: beq, flag/c
guide: debugging.md#flags
check: LDA #$00 gives z = 1
quicker: LDA $10 than LDA $1000
at: c64 Video chip, D011-D3FF by 40
at: nes Sound, sprites and controllers
```

Was the last
result zero?

`BEQ` looks at it.

| Bits | Name | What it does |
|---|---|---|
| 7 | Top | Something |
| 0-2 | Down | Something else |

## Page

```fact
id: page
```

256 bytes.
";

    #[test]
    fn an_entry_has_all_that_its_text_says() {
        let entries = read(FILE).unwrap();
        assert_eq!(entries.len(), 2);
        let entry = &entries[0];
        assert_eq!(entry.id, "flag/z");
        assert_eq!(entry.subject, "Flags");
        assert_eq!((&*entry.name, &*entry.meaning), ("Z", "the zero flag"));
        assert_eq!(entry.short, "Was the last result zero?");
        assert_eq!(entry.more, ["`BEQ` looks at it."]);
        assert_eq!(entry.see, ["beq", "flag/c"]);
        assert_eq!(entry.guide, "debugging.md#flags");
        assert_eq!(entry.checks, ["LDA #$00 gives z = 1"]);
        assert_eq!(entry.quicker, [("LDA $10".into(), "LDA $1000".into())]);
        let [register, area] = &entry.places[..] else {
            panic!("{:?}", entry.places);
        };
        assert_eq!(
            (&*register.computer, &*register.area),
            ("c64", "Video chip")
        );
        assert_eq!(
            (register.first, register.last, register.by),
            (0xD011, 0xD3FF, 0x40)
        );
        assert!(register.contains(0xD011) && register.contains(0xD3D1));
        assert!(!register.contains(0xD010) && !register.contains(0xD012));
        assert!(!register.contains(0x0011) && !register.contains(0xD411));
        assert_eq!(area.area, "Sound, sprites and controllers");
        assert_eq!((register.count(), area.count()), (16, 0x10000));
        assert_eq!((area.first, area.last, area.by), (0, 0xFFFF, 1));
        assert_eq!(entry.bits.len(), 2);
        assert_eq!((entry.bits[1].high, entry.bits[1].low), (2, 0));
        assert_eq!((entry.bits[1].of(0xFD), entry.bits[0].of(0xFD)), (5, 1));
        assert_eq!((&*entries[1].name, &*entries[1].meaning), ("Page", ""));
        assert_eq!(entries[1].subject, "Flags");
    }

    #[test]
    fn line_endings_from_windows_read_the_same() {
        assert_eq!(read(&FILE.replace('\n', "\r\n")), read(FILE));
    }

    #[test]
    fn a_mistake_names_its_line() {
        let problem = |from: &str, to: &str| {
            let text = FILE.replacen(from, to, 1);
            assert_ne!(text, FILE);
            let TextError { line, problem } = read(&text).unwrap_err();
            (line, problem)
        };
        let cases = [
            (
                "```fact\n",
                "",
                5,
                "Z needs a ```fact block under its heading",
            ),
            ("id: flag/z\n", "", 5, "Z has no id"),
            (
                "id: page\n",
                "id: flag/z\n",
                27,
                "there are two entries called flag/z",
            ),
            ("guide: ", "gide: ", 10, "there is no such fact as \"gide\""),
            (
                "see: beq",
                "see beq",
                9,
                "\"see beq, flag/c\" isn't a name, a colon and a value",
            ),
            (
                " than ",
                " to ",
                12,
                "quicker needs two instructions, with \"than\" between",
            ),
            (
                "| 0-2 |",
                "| low |",
                25,
                "\"low\" isn't a bit, or two with a dash between",
            ),
            ("| 0-2 |", "| 0-8 |", 25, "a byte has bits 0 to 7"),
            (
                "| Down ",
                "",
                25,
                "a row needs three cells: bits, a name, and what they do",
            ),
            ("256 bytes.", "", 27, "Page says nothing"),
            (
                "id: page\n```",
                "id: page",
                31,
                "\"\" isn't a name, a colon and a value",
            ),
            (
                "c64 Video chip,",
                "c64,",
                13,
                "a place needs a computer and the name of an area",
            ),
            (
                "D011-D3FF",
                "D011-D000",
                13,
                "\"D011-D000 by 40\" isn't an address, or two with a dash between",
            ),
            (
                "by 40",
                "by 0",
                13,
                "\"D011-D3FF by 0\" isn't an address, or two with a dash between",
            ),
        ];
        for (from, to, line, expected) in cases {
            assert_eq!(problem(from, to), (line, expected.to_string()));
        }
        let unfinished = "## Page\n```fact\nid: page";
        assert_eq!(
            read(unfinished).unwrap_err().to_string(),
            "line 1: the ```fact block of Page never ends"
        );
    }

    #[test]
    fn marks_go_and_lonely_ones_stay() {
        assert_eq!(
            plain("`A` is in *Zelda*, 2 * 3 is 6"),
            "A is in Zelda, 2 * 3 is 6"
        );
        let kinds: Vec<Kind> = spans("*é* `x`").map(|it| it.kind).collect();
        assert_eq!(kinds, vec![Kind::Title, Kind::Words, Kind::Code]);
    }
}
