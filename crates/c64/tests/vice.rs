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

use emu6502_c64::{Machine, Shown, C64};
use emu6502_roms::open_roms;
use sha2::{Digest, Sha256};

/// Programs report here when they are done: 0 for a pass.
const RESULT: u16 = 0xD7FF;

/// The programs that don't match VICE, and why. `docs/testing.md` says more.
const DIFFERENT: &[(&str, &[&str])] = &[
    (
        "need sprites",
        &[
            "border/border-250",
            "border/border-bm-idle",
            "border/border-bm-ysh",
            "border/border-bm-ysh2",
            "border/border-mcbm",
            "border/hvborder1",
            "border/hvborder2",
            "sb_sprite_fetch/sbsprf24-163",
            "sb_sprite_fetch/sbsprf24-164",
            "sequencer-bug/bug",
            "split-tests/spritescan/spritescan",
            "spritebug/spritebug-104",
            "spritebug/spritebug-105",
            "spritebug/spritebug-106",
            "spritecollclear/bug2135",
            "spritecollisions/sprite-gfx-hi-hi",
            "spritecollisions/sprite-gfx-hi-mc",
            "spritecollisions/sprite-gfx-mc-hi",
            "spritecollisions/sprite-gfx-mc-mc",
            "spritecollisions/sprite-sprite",
            "spritecollisions/sprite-sprite-hi-hi",
            "spritecollisions/sprite-sprite-hi-mc",
            "spritecollisions/sprite-sprite-mc-hi",
            "spritecollisions/sprite-sprite-mc-mc",
            "spritecrunch/spritecrunch2-07",
            "spritecrunch/spritecrunch2-08",
            "spritecrunch/spritecrunch2-09",
            "spritecrunch/spritecrunch2-25",
            "spritecrunch/spritecrunch2-26",
            "spritecrunch/spritecrunch2-27",
            "spritecrunch/spritecrunch2-28",
            "spritecrunch/spritecrunch2-29",
            "spritedma/d017-54",
            "spritedma/d017-57",
            "spriteenable/spriteenable1",
            "spriteenable/spriteenable2",
            "spriteenable/spriteenable3",
            "spriteenable/spriteenable4",
            "spriteenable/spriteenable5",
            "spritefetchbug/test-136-2a",
            "spritepriorities/test1",
            "spriterestart/spriterestart",
            "spritesplit/ss-exp-unexp-hires",
            "spritesplit/ss-exp-unexp-mc",
            "spritesplit/ss-hires-color",
            "spritesplit/ss-hires-mc",
            "spritesplit/ss-hires-mc-exp",
            "spritesplit/ss-mc-color0",
            "spritesplit/ss-mc-color1",
            "spritesplit/ss-mc-color2",
            "spritesplit/ss-mc-hires",
            "spritesplit/ss-mc-hires-exp",
            "spritesplit/ss-pri",
            "spritesplit/ss-pri-exp",
            "spritesplit/ss-pri-mc",
            "spritesplit/ss-pri-mc-exp",
            "spritesplit/ss-unexp-exp-hires",
            "spritesplit/ss-unexp-exp-mc",
            "spritesplit/ss-xpos",
            "spritesteal/spritesteal",
            "spritex/demusinterruptus",
        ],
    ),
    (
        "checks what the chip reads while it isn't drawing, sprites included",
        &["phi1timing/phi1timing"],
    ),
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
    if first.is_err() && matches_later() {
        return Ok(());
    }
    first
}

fn run_after(wait: u64, program: &Program, file: &[u8]) -> Result<(), String> {
    let mut c64 = start(file, wait);
    let mut result = None;
    while result.is_none() && c64.cpu.cycles < program.cycles {
        let to_a_chip = c64.port.at_d000() == Shown::Chips;
        let cycle = c64.tick();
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
