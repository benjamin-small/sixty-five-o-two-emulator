//! A small sample of the SingleStepTests suite, covering all 256 opcodes.
//! Runs offline as part of `cargo test`.

mod common;

use std::collections::BTreeMap;

#[test]
fn sampled_cases_match_the_real_chip_on_every_cycle() {
    check_sample(include_str!("data/singlestep-sample.json"), 256, true);
}

/// The instructions that would do sums in decimal, with the decimal flag set.
#[test]
fn the_nes_chip_adds_in_binary_whatever_the_decimal_flag_says() {
    check_sample(include_str!("data/singlestep-nes-sample.json"), 32, false);
}

fn check_sample(sample: &str, opcodes: usize, has_decimal: bool) {
    let sample: BTreeMap<String, Vec<common::Case>> = serde_json::from_str(sample).unwrap();
    assert_eq!(sample.len(), opcodes);

    let mut memory = vec![0; 0x10000];
    let failures: Vec<String> = sample
        .iter()
        .flat_map(|(opcode, cases)| cases.iter().map(move |case| (opcode, case)))
        .filter_map(|(opcode, case)| {
            let error = common::check(case, &mut memory, has_decimal).err()?;
            Some(format!("{opcode}: {error}"))
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
