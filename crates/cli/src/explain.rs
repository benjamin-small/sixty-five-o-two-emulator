//! The `explain` command, on its own and at the `debug` prompt.

use std::error::Error;
use std::io::{self, Write};

use emu6502_facts::cpu::{Flags, Opcode};
use emu6502_facts::{forms, plain, Entry, Facts, Form};
use serde_json::{json, Value};

/// How wide to print. Narrow enough to read with ease.
const WIDTH: usize = 80;

/// Print what there is to say about something, or fail and name what is close.
pub fn explain(name: &str, as_json: bool, out: &mut impl Write) -> Result<(), Box<dyn Error>> {
    let facts = Facts::ours();
    let entry = facts.find(name)?;
    if as_json {
        writeln!(out, "{}", to_json(entry))?;
    } else {
        write(&facts, entry, None, out)?;
    }
    Ok(())
}

/// The same as one text, with what is so right now if there is anything.
pub fn page(facts: &Facts, entry: &Entry, now: Option<String>) -> String {
    let mut out = Vec::new();
    write(facts, entry, now, &mut out).expect("writing to memory works");
    String::from_utf8_lossy(&out).trim_end().into()
}

fn write(
    facts: &Facts,
    entry: &Entry,
    now: Option<String>,
    out: &mut impl Write,
) -> io::Result<()> {
    let lines = facts.describe(entry);
    let now = now.map(|now| [String::new(), format!("Right now: {now}.")]);
    for line in lines.into_iter().chain(now.into_iter().flatten()) {
        wrap(&line, out)?;
    }
    Ok(())
}

/// Print a line, or several if it is too long for one.
fn wrap(line: &str, out: &mut impl Write) -> io::Result<()> {
    let mut rest = line;
    while rest.chars().count() > WIDTH {
        let limit = rest
            .char_indices()
            .nth(WIDTH + 1)
            .map_or(rest.len(), |(at, _)| at);
        let Some((before, _)) = rest[..limit].rsplit_once(' ') else {
            break;
        };
        writeln!(out, "{}", before.trim_end())?;
        rest = &rest[before.len() + 1..];
    }
    writeln!(out, "{rest}")
}

fn to_json(entry: &Entry) -> Value {
    let bits = entry.bits.iter().map(
        |it| json!({ "high": it.high, "low": it.low, "name": it.name, "does": plain(&it.does) }),
    );
    let opcodes = (0..=255).map(Opcode::decode);
    let mnemonic = opcodes
        .map(|it| it.mnemonic)
        .find(|it| entry.id.eq_ignore_ascii_case(it.name()));
    let forms = mnemonic.map(forms).unwrap_or_default();
    json!({
        "id": entry.id,
        "subject": entry.subject,
        "name": entry.name,
        "meaning": entry.meaning,
        "short": plain(&entry.short),
        "more": entry.more.iter().map(|it| plain(it)).collect::<Vec<_>>(),
        "bits": bits.collect::<Vec<_>>(),
        "forms": forms.iter().map(form_to_json).collect::<Vec<_>>(),
        "see": entry.see,
        "guide": entry.guide,
    })
}

fn form_to_json(form: &Form) -> Value {
    let measured = form.measured.map(|it| {
        json!({
            "bytes": it.bytes,
            "cycles": { "fewest": it.fewest, "most": it.most, "if_it_jumps": it.jumps },
            "can_change": flags_to_json(it.flags),
        })
    });
    json!({
        "opcode": form.opcode,
        "example": form.example,
        "undocumented": form.undocumented,
        "measured": measured,
    })
}

fn flags_to_json(flags: Flags) -> Vec<String> {
    emu6502_facts::letters(flags)
        .iter()
        .map(char::to_string)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wrapped(line: &str) -> Vec<String> {
        let mut out = Vec::new();
        wrap(line, &mut out).unwrap();
        let text = String::from_utf8(out).unwrap();
        text.lines().map(String::from).collect()
    }

    #[test]
    fn a_long_line_breaks_between_words() {
        let line = "nine char ".repeat(20);
        let lines = wrapped(line.trim());
        assert_eq!(lines.len(), 3);
        assert!(lines.iter().all(|it| it.len() <= WIDTH));
        assert_eq!(lines.join(" "), line.trim());
        // One that fits exactly stays whole, and so does a word that never will.
        assert_eq!(wrapped(&"x".repeat(80)).len(), 1);
        assert_eq!(wrapped(&"x".repeat(200)).len(), 1);
        assert_eq!(wrapped(""), [""]);
    }
}
