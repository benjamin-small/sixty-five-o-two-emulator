//! Our processor against a real 386, with the suite from SingleStepTests:
//! <https://github.com/SingleStepTests/80386>
//!
//! A sample of every file is in the repository. The rest is downloaded by
//! `scripts/fetch-test-suites.sh` and only runs when asked for:
//!
//! ```sh
//! cargo test --release -p emu6502-x86 --test suite every_case -- --ignored
//! ```

mod common;

use std::collections::BTreeMap;
use std::fs;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use common::{chunks, Case, Defined, Memory};
use flate2::{read::GzDecoder, write::GzEncoder, Compression};

const SAMPLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/sample.moo.gz");

const PORTS: &str = "the chip on the test board has devices of its own at ports 20 to 22";
const OVERWRITTEN: &str = "a repeated instruction overwrites itself, and the chip goes on with \
    the copy it had fetched";
const TOO_LARGE: &str = "for a few numbers, IDIV misses that the answer doesn't fit in a byte";
const BY_ZERO: &str = "Intel leaves the flags undefined that AAM pushes after dividing by zero";

/// Cases that we leave out, by file and number, and why. The sample has none of them.
const LEFT_OUT: &[(&str, &[u32], &str)] = &[
    ("66E5", &[190, 254, 340, 348, 422], PORTS),
    ("E5", &[422], PORTS),
    ("67A5", &[442], OVERWRITTEN),
    ("67AB", &[458], OVERWRITTEN),
    ("6766A5", &[442], OVERWRITTEN),
    ("6766AB", &[458], OVERWRITTEN),
    ("F6.7", &[469, 516, 850, 1265, 1754, 2348], TOO_LARGE),
    ("67F6.7", &[375, 460, 516], TOO_LARGE),
    (
        "D4",
        &[56, 722, 787, 1049, 1220, 1492, 1699, 1813, 1905, 2024],
        BY_ZERO,
    ),
];

/// The name of every file in the suite.
fn names() -> Vec<&'static str> {
    let list = include_str!("suite.txt").lines();
    list.filter(|line| !line.starts_with('#')).collect()
}

fn unpacked(path: &PathBuf) -> Vec<u8> {
    let file = fs::File::open(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let mut bytes = Vec::new();
    GzDecoder::new(file).read_to_end(&mut bytes).unwrap();
    bytes
}

fn suites() -> PathBuf {
    std::env::var_os("EMU6502_TEST_SUITES").map_or_else(
        || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.cache/test-suites"),
        PathBuf::from,
    )
}

fn downloaded(name: &str) -> Vec<u8> {
    unpacked(&suites().join(format!("singlestep-386/{name}.MOO.gz")))
}

/// Which flags Intel defines after a file's instruction. Some files say so themselves. For the
/// others it is in a table that comes with the suite.
fn defined_flags(name: &str) -> Defined {
    // The name starts with prefixes, and ends with three more bits of the opcode for some.
    let opcode = name.trim_start_matches("67").trim_start_matches("66");
    let (opcode, extension) = opcode.split_once('.').unwrap_or((opcode, ""));
    let table = fs::read_to_string(suites().join("singlestep-386/80386.csv")).unwrap();
    let mut rows = table
        .lines()
        .map(|line| line.split(',').collect::<Vec<_>>());
    let header = rows.next().unwrap();
    let column = |name: &str| header.iter().position(|column| *column == name).unwrap();
    let (op, ex, mask) = (column("op"), column("ex"), column("f_umask"));
    let row = rows.find(|row| row[op] == opcode && (extension.is_empty() || row[ex] == extension));
    let mask = row.unwrap_or_else(|| panic!("no {name}"))[mask];
    u32::from_str_radix(mask.trim_start_matches("0x"), 16)
        .map_or_else(|_| Defined::all(), Defined::flags)
}

fn is_left_out(file: &str, index: u32) -> bool {
    let mut lists = LEFT_OUT.iter();
    lists.any(|(name, cases, _)| *name == file && cases.contains(&index))
}

/// How many cases there are in some chunks, and what went wrong in any that fail.
fn check<'a>(
    mut file: &'a str,
    bytes: &'a [u8],
    mut defined: Defined,
    memory: &mut Memory,
) -> (usize, Vec<String>) {
    let (mut cases, mut failures) = (0, Vec::new());
    for (name, inside) in chunks(bytes) {
        match name {
            b"FILE" => {
                file = std::str::from_utf8(inside).unwrap();
                defined = Defined::all();
            }
            b"RM32" => defined = Defined::read(inside),
            b"TEST" => {
                let case = Case::read(inside);
                if is_left_out(file, case.index) {
                    continue;
                }
                cases += 1;
                if let Err(error) = case.check(&defined, memory) {
                    failures.push(format!("{file} {error}"));
                }
            }
            _ => {}
        }
    }
    (cases, failures)
}

#[test]
fn a_sample_of_every_file_matches_the_real_chip() {
    let (cases, failures) = check(
        "",
        &unpacked(&SAMPLE.into()),
        Defined::all(),
        &mut Memory::new(),
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert!(cases > 2 * names().len(), "only {cases}");
}

#[test]
#[ignore = "needs scripts/fetch-test-suites.sh"]
fn every_case_matches_the_real_chip() {
    let names = names();
    let next = AtomicUsize::new(0);
    let total = AtomicUsize::new(0);
    let failed = Mutex::new(BTreeMap::new());
    let workers = std::thread::available_parallelism().map_or(4, |count| count.get() / 2 + 1);
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                let mut memory = Memory::new();
                while let Some(&name) = names.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let (cases, failures) =
                        check(name, &downloaded(name), defined_flags(name), &mut memory);
                    total.fetch_add(cases, Ordering::Relaxed);
                    if let Some(first) = failures.first() {
                        let line = format!("{name}: {} of {cases}: {first}", failures.len());
                        failed.lock().unwrap().insert(name, line);
                    }
                }
            });
        }
    });
    println!("{} cases", total.into_inner());
    let failed = failed.into_inner().unwrap();
    let list: Vec<_> = failed.into_values().collect();
    assert!(list.is_empty(), "{} files\n{}", list.len(), list.join("\n"));
}

/// Writes the sample again: from each file, the first case that ends in each interrupt, and
/// the first two that end in none.
#[test]
#[ignore = "changes the committed sample"]
fn make_the_sample() {
    let mut out = Vec::new();
    let mut add = |name: &[u8], inside: &[u8]| {
        out.extend_from_slice(name);
        out.extend_from_slice(&(inside.len() as u32).to_le_bytes());
        out.extend_from_slice(inside);
    };
    for file in names() {
        add(b"FILE", file.as_bytes());
        add(b"RM32", &defined_flags(file).chunk());
        let mut taken = BTreeMap::new();
        for (name, inside) in chunks(&downloaded(file)) {
            if name == b"RM32" {
                add(name, inside);
            } else if name == b"TEST" {
                let case = Case::read(inside);
                if is_left_out(file, case.index) {
                    continue;
                }
                let ending = case.exception.map(|(vector, _)| vector);
                let count = taken.entry(ending).or_insert(0);
                *count += 1;
                if *count > if ending.is_none() { 2 } else { 1 } {
                    continue;
                }
                let mut kept = inside[..4].to_vec();
                for (name, part) in chunks(&inside[4..]) {
                    if !matches!(name, b"CYCL" | b"HASH") {
                        kept.extend_from_slice(name);
                        kept.extend_from_slice(&(part.len() as u32).to_le_bytes());
                        kept.extend_from_slice(part);
                    }
                }
                add(name, &kept);
            }
        }
    }
    let mut file = GzEncoder::new(fs::File::create(SAMPLE).unwrap(), Compression::best());
    file.write_all(&out).unwrap();
    file.finish().unwrap();
}
