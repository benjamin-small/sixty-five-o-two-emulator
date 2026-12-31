//! What `measure` finds, against the public cases that were recorded from a real chip.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use emu6502_facts::cpu::Opcode;
use emu6502_facts::{letters, measure};
use serde::Deserialize;

#[derive(Deserialize)]
struct Case {
    initial: State,
    #[serde(rename = "final")]
    expected: State,
    cycles: Vec<(u16, u8, String)>,
}

#[derive(Deserialize)]
struct State {
    p: u8,
}

/// What a real chip did over many runs of one instruction.
#[derive(Default)]
struct Seen {
    cycles: BTreeSet<u32>,
    flags: u8,
}

fn seen(cases: &[Case]) -> Seen {
    let mut seen = Seen::default();
    for case in cases {
        seen.cycles.insert(case.cycles.len() as u32);
        // Two bits aren't flags.
        seen.flags |= (case.initial.p ^ case.expected.p) & 0xCF;
    }
    seen
}

/// The bits of the flags that it says can change.
fn flags(opcode: u8) -> u8 {
    let bit = |letter: char| match letter {
        'N' => 0x80,
        'V' => 0x40,
        'D' => 0x08,
        'I' => 0x04,
        'Z' => 0x02,
        'C' => 0x01,
        _ => panic!("{letter} is no flag"),
    };
    letters(measure(opcode).unwrap().flags)
        .into_iter()
        .map(bit)
        .sum()
}

#[test]
fn a_few_runs_on_a_real_chip_are_within_what_it_says() {
    let sample = include_str!("../../cpu/tests/data/singlestep-sample.json");
    let sample: BTreeMap<String, Vec<Case>> = serde_json::from_str(sample).unwrap();
    assert_eq!(sample.len(), 256);
    for (name, cases) in sample {
        let opcode = u8::from_str_radix(&name, 16).unwrap();
        let Some(measured) = measure(opcode) else {
            continue;
        };
        let Seen {
            cycles,
            flags: changed,
        } = seen(&cases);
        let says = measured.fewest..=measured.most;
        assert!(cycles.iter().all(|it| says.contains(it)), "{name}");
        assert_eq!(changed & !flags(opcode), 0, "{name}: {measured}");
    }
}

/// All 10,000 runs of each, so everything that can happen does.
#[test]
#[ignore = "needs the full test suites: scripts/fetch-test-suites.sh"]
fn many_runs_on_a_real_chip_are_just_what_it_says() {
    let suites = std::env::var_os("EMU6502_TEST_SUITES").map_or_else(
        || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.cache/test-suites"),
        PathBuf::from,
    );
    let mut wrong = Vec::new();
    for opcode in 0..=255u8 {
        let Some(measured) = measure(opcode) else {
            continue;
        };
        let path = suites.join(format!("singlestep-6502/{opcode:02x}.json"));
        let file = std::fs::read(&path).unwrap_or_else(|error| panic!("{path:?}: {error}"));
        let cases: Vec<Case> = serde_json::from_slice(&file).unwrap();
        let seen = seen(&cases);
        let mut says = BTreeSet::from([measured.fewest, measured.most]);
        says.extend(measured.jumps);
        if seen.cycles != says || seen.flags != flags(opcode) {
            let name = Opcode::decode(opcode).mnemonic;
            let real = format!("{:?} {:02X}", seen.cycles, seen.flags);
            wrong.push(format!("{opcode:02X} {name}: {measured} But: {real}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
