//! Trying what the tables of bits say, on either computer.

use std::thread;

use emu6502_c64::Machine;
use emu6502_facts::{Entry, Facts, Place};

/// The entries with bits that are about a chip, and each place where they are.
pub fn registers<'a>(facts: &'a Facts, computer: &str, chip: &str) -> Vec<(&'a Entry, &'a Place)> {
    let entries = facts.entries.iter().filter(|it| !it.bits.is_empty());
    let places = entries.flat_map(|entry| entry.places.iter().map(move |place| (entry, place)));
    let on_it = |(_, place): &(&Entry, &Place)| place.computer == computer && place.area == chip;
    places.filter(on_it).collect()
}

/// Which bits of a value change what comes of storing it, starting from any of some scenes.
/// `outcome` stores a value, and says what came of it.
fn bits_that_matter<M: Clone>(scenes: &[M], values: &[u8], outcome: impl Fn(M, u8) -> u64) -> u8 {
    let mut matter = 0;
    for scene in scenes {
        for &value in values {
            let plain = outcome(scene.clone(), value);
            for bit in (0..8).map(|it| 1 << it) {
                if matter & bit == 0 && outcome(scene.clone(), value ^ bit) != plain {
                    matter |= bit;
                }
            }
        }
    }
    matter
}

/// A chip of a computer.
pub struct Chip<'a> {
    pub computer: &'a str,
    /// What its area is called.
    pub area: &'a str,
    /// Bits that are in a table and do nothing here, and why.
    pub quiet: &'a [(&'a str, u8, &'a str)],
}

/// Each bit in the tables about a chip has to do something, and no other may.
pub fn check<M: Machine + Clone + Sync>(
    chip: &Chip,
    scenes: &[M],
    values: &[u8],
    outcome: impl Fn(M, u16) -> u64 + Sync,
) {
    let facts = Facts::ours();
    let registers = registers(&facts, chip.computer, chip.area);
    assert!(!registers.is_empty());
    let threads = thread::available_parallelism().map_or(4, |it| it.get());
    let wrong: Vec<String> = thread::scope(|scope| {
        let work = |part: usize| {
            let mine = registers.iter().skip(part).step_by(threads);
            let outcome = &outcome;
            let check_one = move |(entry, place): &(&Entry, &Place)| {
                let listed = entry
                    .bits
                    .iter()
                    .flat_map(|it| it.low..=it.high)
                    .fold(0, |bits, bit| bits | 1 << bit);
                let quiet = chip.quiet.iter().filter(|(id, ..)| *id == entry.id);
                let quiet = quiet.fold(0, |bits, it| bits | it.1);
                assert_eq!(quiet & !listed, 0, "{} doesn't list those", entry.id);
                let matter = bits_that_matter(scenes, values, |mut machine, value| {
                    machine.bus_write(place.first, value);
                    outcome(machine, place.first)
                });
                let (is, should_be) = (matter & !quiet, listed & !quiet);
                let says = format!(
                    "{} at {:04X}: bits {is:08b} do something, and the table has {should_be:08b}",
                    entry.id, place.first
                );
                (is != should_be || matter & quiet != 0).then_some(says)
            };
            scope.spawn(move || mine.filter_map(check_one).collect::<Vec<_>>())
        };
        let working: Vec<_> = (0..threads).map(work).collect();
        working
            .into_iter()
            .flat_map(|it| it.join().unwrap())
            .collect()
    });
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Bytes that look like nothing in particular, the same every time.
pub fn scatter(bytes: &mut [u8]) {
    let mut state = 0x2F6E_2B1Du32;
    for byte in bytes {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        *byte = state as u8;
    }
}
