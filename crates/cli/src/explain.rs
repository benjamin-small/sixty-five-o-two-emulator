//! The `explain` command, on its own and at the `debug` prompt.

use std::error::Error;
use std::io::{self, Write};

use emu6502_c64::C64;
use emu6502_facts::cpu::{Flags, Opcode};
use emu6502_facts::{forms, plain, Entry, Facts, Form};
use emu6502_machine::{FlatMachine, Machine};
use emu6502_nes::cartridge::{Board, Cartridge, Mirroring};
use emu6502_nes::Nes;
use serde_json::{json, Value};

use crate::cartridge::Banks;
use crate::program::parse_address;
use crate::MachineKind;

/// How wide to print. Narrow enough to read with ease.
const WIDTH: usize = 80;

/// Print what there is to say about something, or fail and name what is close. What is at an address
/// depends on the computer.
pub fn explain(
    name: &str,
    on: MachineKind,
    as_json: bool,
    out: &mut impl Write,
) -> Result<(), Box<dyn Error>> {
    let facts = Facts::ours();
    let at = as_address(name).and_then(|it| what_is_at(&facts, on, it));
    let entry = match at {
        Some(entry) => entry,
        None => facts.find(name)?,
    };
    if as_json {
        writeln!(out, "{}", to_json(entry))?;
    } else {
        write(&facts, entry, &[], out)?;
    }
    Ok(())
}

/// The address that someone means, written as `$D011`, or without a sign in four digits. Anything
/// else could be a name.
pub fn as_address(text: &str) -> Option<u16> {
    match text.strip_prefix('$') {
        Some(digits) if (1..=4).contains(&digits.len()) => parse_address(text).ok(),
        None if text.len() == 4 => parse_address(text).ok(),
        _ => None,
    }
}

/// What is at an address when a computer has just been switched on.
fn what_is_at(facts: &Facts, on: MachineKind, address: u16) -> Option<&Entry> {
    match on {
        MachineKind::Flat => by_region(facts, &FlatMachine::new(), address),
        MachineKind::C64 => by_region(facts, &C64::new(emu6502_roms::open_roms()), address),
        MachineKind::Nes => {
            let program = vec![0; 32 * 1024];
            let cartridge = Cartridge::new(Board::Nrom, program, vec![], Mirroring::Vertical);
            by_region(facts, &Nes::new(cartridge), address)
        }
    }
}

fn by_region<'a, M: Machine + Banks>(
    facts: &'a Facts,
    machine: &M,
    address: u16,
) -> Option<&'a Entry> {
    facts.at(M::COMPUTER, machine.region_at(address)?.name, address)
}

/// The same as one text, with what is so right now if there is anything.
pub fn page(facts: &Facts, entry: &Entry, now: &[String]) -> String {
    let mut out = Vec::new();
    write(facts, entry, now, &mut out).expect("writing to memory works");
    String::from_utf8_lossy(&out).trim_end().into()
}

fn write(facts: &Facts, entry: &Entry, now: &[String], out: &mut impl Write) -> io::Result<()> {
    let lines = facts.describe(entry);
    for line in lines {
        wrap(&line, out)?;
    }
    let Some((first, rest)) = now.split_first() else {
        return Ok(());
    };
    writeln!(out)?;
    wrap(&format!("Right now: {first}"), out)?;
    rest.iter().try_for_each(|line| wrap(line, out))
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
        "at": entry.places.iter().map(|it| json!({
            "computer": it.computer,
            "area": it.area,
            "first": it.first,
            "last": it.last,
            "by": it.by,
        })).collect::<Vec<_>>(),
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
