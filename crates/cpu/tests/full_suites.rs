//! The full public test suites. They are large, so they are downloaded by
//! `scripts/fetch-test-suites.sh` and only run when asked for:
//!
//! ```sh
//! cargo test --release -p emu6502-cpu --test full_suites -- --ignored
//! ```

mod common;

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::Mutex;

use emu6502_cpu::Cpu;

fn suites() -> PathBuf {
    std::env::var_os("EMU6502_TEST_SUITES").map_or_else(
        || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.cache/test-suites"),
        PathBuf::from,
    )
}

#[test]
#[ignore = "needs scripts/fetch-test-suites.sh"]
fn all_2_560_000_cases_match_the_real_chip_on_every_cycle() {
    check_all("singlestep-6502", true);
}

#[test]
#[ignore = "needs scripts/fetch-test-suites.sh"]
fn all_2_560_000_cases_match_the_chip_in_the_nes() {
    check_all("singlestep-nes", false);
}

fn check_all(folder: &str, has_decimal: bool) {
    let next = AtomicU32::new(0);
    let cases_run = AtomicUsize::new(0);
    let failures = Mutex::new(Vec::new());
    let workers = std::thread::available_parallelism().map_or(4, |n| n.get());

    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                let mut memory = vec![0; 0x10000];
                loop {
                    let opcode = next.fetch_add(1, Ordering::Relaxed);
                    if opcode > 0xFF {
                        break;
                    }
                    let path = suites().join(format!("{folder}/{opcode:02x}.json"));
                    let bytes = std::fs::read(&path)
                        .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
                    let cases: Vec<common::Case> = serde_json::from_slice(&bytes).unwrap();
                    let errors: Vec<String> = cases
                        .iter()
                        .filter_map(|case| common::check(case, &mut memory, has_decimal).err())
                        .collect();
                    cases_run.fetch_add(cases.len(), Ordering::Relaxed);
                    if let Some(first) = errors.first() {
                        failures.lock().unwrap().push(format!(
                            "{opcode:02x}: {} failed, first: {first}",
                            errors.len()
                        ));
                    }
                }
            });
        }
    });

    let mut failures = failures.into_inner().unwrap();
    failures.sort();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert_eq!(cases_run.into_inner(), 2_560_000);
}

#[test]
#[ignore = "needs scripts/fetch-test-suites.sh"]
fn dormanns_functional_test_reaches_its_success_address() {
    const START: u16 = 0x0400;
    const SUCCESS: u16 = 0x3469;

    let mut memory = std::fs::read(suites().join("dormann/6502_functional_test.bin")).unwrap();
    let mut cpu = Cpu::new();
    cpu.jump_to(START);
    // A failed check, or success, ends in an instruction that jumps to itself.
    loop {
        let before = cpu.pc;
        cpu.step_instruction(&mut memory[..]);
        if cpu.pc == before {
            break;
        }
        assert!(cpu.cycles < 200_000_000, "never finished");
    }
    assert_eq!(cpu.pc, SUCCESS, "stopped at ${:04X}", cpu.pc);
}
