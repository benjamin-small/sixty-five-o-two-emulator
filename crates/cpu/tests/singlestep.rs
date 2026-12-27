//! A small sample of the SingleStepTests suite, covering all 256 opcodes.
//! Runs offline as part of `cargo test`.

mod common;

use std::collections::BTreeMap;

#[test]
fn sampled_cases_match_the_real_chip_on_every_cycle() {
    let sample: BTreeMap<String, Vec<common::Case>> =
        serde_json::from_str(include_str!("data/singlestep-sample.json")).unwrap();
    assert_eq!(sample.len(), 256);

    let mut memory = vec![0; 0x10000];
    let failures: Vec<String> = sample
        .iter()
        .flat_map(|(opcode, cases)| cases.iter().map(move |case| (opcode, case)))
        .filter_map(|(opcode, case)| {
            let error = common::check(case, &mut memory).err()?;
            Some(format!("{opcode}: {error}"))
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
