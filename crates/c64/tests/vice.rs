//! VICE's own test programs for the video chip, compared with what VICE makes of
//! them. `vice/programs.txt` lists them and says what to expect. Download them
//! first with `scripts/fetch-test-suites.sh`, then run:
//!
//! ```sh
//! cargo test --release -p emu6502-c64 --test vice -- --ignored
//! ```
//!
//! If a picture differs, ours is saved. To see VICE's too, and how many pixels
//! differ, `scripts/vice/make-checksums.sh --pictures` takes all of them again.

mod common;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::{env, fs, thread};

use emu6502_c64::{Machine, Shown, C64, HEIGHT, WIDTH};
use emu6502_roms::open_roms;
use sha2::{Digest, Sha256};

/// Programs report here when they are done: 0 for a pass.
const RESULT: u16 = 0xD7FF;
/// The first line of the picture that shows.
const FIRST_LINE: u16 = 16;

/// The programs that don't match VICE, and why. `docs/testing.md` says more.
const DIFFERENT: &[(&str, &[&str])] = &[
    (
        "line themselves up with the light pen, or test it",
        &[
            "fldscroll/fldscroll-20-60",
            "fldscroll/fldscroll-21-60",
            "fldscroll/fldscroll-29-60",
            "lp-trigger/test1",
            "lp-trigger/test2",
            "lplatency/lplatency",
            "split-tests/lightpen/lightpen",
            "spritefetchbug/test-136-2a",
        ],
    ),
    (
        "change mode partway through a character: 4 pixels, or 174 in modesplit",
        &[
            "split-tests/modesplit/modesplit",
            "videomode/videomode-w",
            "videomode/videomode-y",
            "videomode/videomode2",
        ],
    ),
    (
        "changes where characters come from partway through one: 531 pixels",
        &["split-tests/fetchsplit/fetchsplit"],
    ),
];

fn folder() -> PathBuf {
    let suites = env::var_os("EMU6502_TEST_SUITES").map_or_else(
        || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.cache/test-suites"),
        PathBuf::from,
    );
    suites.join("vice")
}

/// One line of `programs.txt`.
struct Program {
    name: &'static str,
    cycles: u64,
    expected: &'static str,
}

fn programs() -> Vec<Program> {
    include_str!("vice/programs.txt")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let mut words = line.split(' ');
            let mut word = || words.next().expect("three words on each line");
            Program {
                name: word(),
                cycles: word().parse().expect("a number of cycles"),
                expected: word(),
            }
        })
        .collect()
}

/// A C64 where someone has just typed `RUN`, which is how VICE starts a program.
/// Some of them draw over what is on the screen, so that shows in their pictures.
/// `wait` is how long the C64 has been at its prompt, in cycles.
fn start(program: &[u8], wait: u64) -> C64 {
    let mut c64 = C64::new(open_roms());
    c64.activity.enabled = false;
    assert!(c64.wait_for_prompt());
    c64.run_cycles(wait);

    let [0x01, 0x08, program @ ..] = program else {
        panic!("not a program that loads at $0801");
    };
    let end = 0x0801 + program.len();
    c64.ram[0x0801..end].copy_from_slice(program);
    for pointer in [0x2D, 0x2F, 0x31, 0xAE] {
        c64.ram[pointer..pointer + 2].copy_from_slice(&(end as u16).to_le_bytes());
    }
    // What has been typed and not yet read, and how much of it there is
    c64.ram[0x0277..0x027B].copy_from_slice(b"RUN\r");
    c64.ram[0xC6] = 4;
    c64
}

/// Run a program. If the result isn't what VICE gets, say how.
///
/// VICE takes a different time to start one each time. A few draw something else
/// depending on that, so if one differs it gets more chances, a little later each time.
fn run(program: &Program) -> Result<(), String> {
    let path = folder().join(program.name).with_extension("prg");
    let file = fs::read(&path)
        .unwrap_or_else(|error| panic!("{}: {error}. Download it first.", path.display()));
    let first = run_after(0, program, &file);
    let matches_later = || {
        (6..60)
            .step_by(6)
            .any(|wait| run_after(wait, program, &file).is_ok())
    };
    if first.is_err() && program.expected != "passes" && matches_later() {
        return Ok(());
    }
    first
}

/// Where in the picture the line being drawn starts, if it is one that shows.
fn start_of_line(c64: &C64) -> Option<usize> {
    let y = c64.vic.line.checked_sub(FIRST_LINE)? as usize;
    (y < HEIGHT).then_some(y * WIDTH)
}

fn run_after(wait: u64, program: &Program, file: &[u8]) -> Result<(), String> {
    let mut c64 = start(file, wait);
    let mut result = None;
    // The line being drawn, as it was in the picture before
    let mut unfinished = (0, Vec::new());
    while result.is_none() && c64.cpu.cycles < program.cycles {
        let to_a_chip = c64.port.at_d000() == Shown::Chips;
        let cycle = c64.tick();
        if c64.vic.cycle == 1 {
            if let Some(start) = start_of_line(&c64) {
                unfinished = (start, c64.vic.picture[start..start + WIDTH].to_vec());
            }
        }
        if cycle.is_write && cycle.address == RESULT && to_a_chip {
            result = Some(cycle.value);
        }
    }
    if program.expected == "passes" {
        return match result {
            Some(0) => Ok(()),
            Some(code) => Err(format!("it reports ${code:02X}")),
            None => Err("it never finished".into()),
        };
    }
    // VICE only shows a line once it is finished.
    let (start, line) = unfinished;
    if start_of_line(&c64) == Some(start) {
        c64.vic.picture[start..start + WIDTH].copy_from_slice(&line);
    }
    let picture = &c64.vic.picture;
    let checksum = format!("{:x}", Sha256::digest(picture));
    if program.expected.split(',').any(|it| it == checksum) {
        return Ok(());
    }
    if wait > 0 {
        return Err("only the first try is described".into());
    }
    let name = common::file_name(program.name);
    let ours = common::save(&name, picture);
    let vices = folder().join("pictures/1").join(&name);
    let how = if vices.exists() {
        common::difference(picture, &common::read(&vices)).unwrap_or_default()
    } else {
        "its picture differs".into()
    };
    Err(format!("{how}. Ours: {}", ours.display()))
}

#[test]
#[ignore = "needs scripts/fetch-test-suites.sh"]
fn vices_test_programs_match() {
    let programs = programs();
    let next = AtomicUsize::new(0);
    let work = || {
        let mut results = Vec::new();
        while let Some(program) = programs.get(next.fetch_add(1, Ordering::Relaxed)) {
            results.push((program.name, run(program)));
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
    let matching = results.values().filter(|result| result.is_ok()).count();
    println!("{matching} of {} match VICE", results.len());
    let mut wrong = Vec::new();
    for (name, result) in &results {
        match result {
            Err(how) if !listed(name) => wrong.push(format!("{name}: {how}")),
            Ok(()) if listed(name) => wrong.push(format!("{name}: matches now, so unlist it")),
            _ => {}
        }
    }
    let unknown = DIFFERENT.iter().flat_map(|(_, names)| *names);
    wrong.extend(
        unknown
            .filter(|name| !results.contains_key(**name))
            .map(|name| format!("{name}: listed as different, but there is no such program")),
    );
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
