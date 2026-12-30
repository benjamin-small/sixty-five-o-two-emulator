//! VICE's own test programs for the sound chip. They check themselves, against what
//! real chips do. `vice/sound.txt` lists them. Download them first with
//! `scripts/fetch-test-suites.sh`, then run:
//!
//! ```sh
//! cargo test --release -p emu6502-c64 --test vice_sound -- --ignored
//! ```

mod common;

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::{fs, thread};

use emu6502_c64::{Machine, Shown};

/// Programs report here when they are done: 0 for a pass.
const RESULT: u16 = 0xD7FF;

/// The programs that fail here, and why. `docs/testing.md` says more.
const DIFFERENT: &[(&str, &[&str])] = &[(
    // They want what the newer chip reads, after steps that only empty its noise. On the
    // older one, `wb_testsuite/noise_writeback_check_F_to_8_old` says they leave it alone.
    "are about the newer chip, the 8580",
    &["noiselfsrinit/scan", "noiselfsrinit/simple"],
)];

/// Run a program, and say how it went wrong if it did.
fn run(name: &str, cycles: u64) -> Result<(), String> {
    let path = common::suite("vice-sound").join(name).with_extension("prg");
    let file = fs::read(&path)
        .unwrap_or_else(|error| panic!("{}: {error}. Download it first.", path.display()));
    let mut c64 = common::start(&file, 0);
    // One program calls the routine that clears the screen inside Commodore's KERNAL,
    // which Open ROMs keeps elsewhere. It works as well without.
    c64.roms.kernal.as_mut().unwrap()[0x0536] = 0x60; // RTS
    while c64.cpu.cycles < cycles {
        let to_a_chip = c64.port.at_d000() == Shown::Chips;
        let cycle = c64.tick();
        if cycle.is_write && cycle.address == RESULT && to_a_chip {
            return match cycle.value {
                0 => Ok(()),
                code => Err(format!("it reports ${code:02X}")),
            };
        }
    }
    Err("it never finished".into())
}

#[test]
#[ignore = "needs scripts/fetch-test-suites.sh"]
fn vices_sound_programs_pass() {
    let programs: Vec<(&str, u64)> = include_str!("vice/sound.txt")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let (name, cycles) = line.split_once(' ').expect("two words on each line");
            (name, cycles.parse().expect("a number of cycles"))
        })
        .collect();
    let next = AtomicUsize::new(0);
    let work = || {
        let mut results = Vec::new();
        while let Some(&(name, cycles)) = programs.get(next.fetch_add(1, Ordering::Relaxed)) {
            results.push((name, run(name, cycles)));
        }
        results
    };
    let threads = thread::available_parallelism().map_or(1, |count| count.get());
    let results: BTreeMap<_, _> = thread::scope(|scope| {
        let running: Vec<_> = (0..threads).map(|_| scope.spawn(work)).collect();
        let done = running.into_iter().map(|it| it.join().unwrap());
        done.flatten().collect()
    });

    let listed = |name: &str| DIFFERENT.iter().any(|(_, names)| names.contains(&name));
    let passing = results.values().filter(|result| result.is_ok()).count();
    println!("{passing} of {} pass", results.len());
    let mut wrong = Vec::new();
    for (name, result) in &results {
        match result {
            Err(how) if !listed(name) => wrong.push(format!("{name}: {how}")),
            Ok(()) if listed(name) => wrong.push(format!("{name}: passes now, so unlist it")),
            _ => {}
        }
    }
    let unknown = DIFFERENT.iter().flat_map(|(_, names)| *names);
    wrong.extend(
        unknown
            .filter(|name| !results.contains_key(**name))
            .map(|name| format!("{name}: listed as failing, but there is no such program")),
    );
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// Two of the programs come with recordings of real chips, playing each wave and mix of waves once
/// through, a cycle at a time. They only report on the plain waves, as real chips differ for the
/// rest. So check those here.
#[test]
#[ignore = "needs scripts/fetch-test-suites.sh"]
fn two_waves_at_once_are_close_to_recordings() {
    /// Where the programs keep the recordings, 4,096 numbers for each wave from $10 to $80.
    const RECORDINGS: usize = 0x11C5;
    /// Where they put what they read. The first four are blank.
    const OURS: usize = 0xC000;
    /// They write here when they have compared a wave.
    const COMPARED: u16 = 0x0428;

    for program in ["oscsample0-6581", "oscsample1-6581"] {
        let path = common::suite("vice-sound/resid-test").join(program);
        let file = fs::read(path.with_extension("prg")).expect("download it first");
        let recordings = &file[RECORDINGS + 2 - 0x0801..][..8 * 4096];
        let mut c64 = common::start(&file, 0);
        for (number, recording) in recordings.chunks(4096).enumerate() {
            let wave = (number + 1) << 4;
            loop {
                let cycle = c64.tick();
                let is_there = cycle.is_write && cycle.address == COMPARED + number as u16;
                // They clear the screen first.
                if is_there && cycle.value != b' ' {
                    break;
                }
            }
            let ours = &c64.ram[OURS..][..4096];
            let pairs = || ours.iter().zip(recording);
            let same = pairs().filter(|(ours, real)| ours == real).count() as f64 / 40.96;
            let off = pairs().map(|(ours, real)| ours.abs_diff(*real) as f64);
            let off = off.sum::<f64>() / 4096.0;
            println!("{program} ${wave:02X}: {same:.1}% the same, {off:.2} of 256 off on average");
            if matches!(wave, 0x10 | 0x20 | 0x40 | 0x80) {
                assert_eq!(same, 100.0);
            } else {
                assert!(same > 96.0 && off < 1.5);
            }
        }
    }
}
