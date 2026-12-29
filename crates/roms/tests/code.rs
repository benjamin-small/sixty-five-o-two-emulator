//! What the debugger finds to be code, against what the assembler knows.
//!
//! The `.code` files beside this one come from `scripts/build-games.sh`.

use emu6502_c64::machine::{ByteKind, Debugger};
use emu6502_c64::{Machine, C64};
use emu6502_nes::cartridge::Cartridge;
use emu6502_nes::Nes;
use emu6502_roms::{
    open_roms, Program, DEEP_ROOTS, KOI_POND, MICROSOFT_BASIC, NIGHT_TRAIN, PELLET_EATER,
    TURNIP_PATROL,
};

/// The program's bytes that are code, and those that are data.
fn truth(file: &str) -> (Vec<u16>, Vec<u16>) {
    let hex = |text| u16::from_str_radix(text, 16).unwrap();
    let (mut code, mut data) = (Vec::new(), Vec::new());
    for line in file.lines() {
        let (range, kind) = line.split_once(' ').unwrap();
        let (first, last) = range.split_once('-').unwrap();
        let bytes = hex(first)..=hex(last);
        match kind {
            "code" => code.extend(bytes),
            "data" => data.extend(bytes),
            _ => panic!("{line}"),
        }
    }
    (code, data)
}

/// Run a program for a while, then see what share of its code was found, and
/// what share of its data was mistaken for code.
fn score(program: &Program, file: &str) -> (f64, f64) {
    let mut c64 = C64::new(open_roms());
    c64.load_program(program.file).unwrap();
    let mut debugger = Debugger::default();
    let names = program.routines().map(|(address, _)| address);
    debugger.code.known = names.collect();
    debugger.run(&mut c64, 3_000_000);
    debugger.code.find(&c64);
    let (code, data) = truth(file);
    let score = shares(&debugger, &code, &data);
    println!("{}: {score:?}", program.name);
    score
}

/// What share of the code, and of the data, the debugger takes for code.
fn shares(debugger: &Debugger, code: &[u16], data: &[u16]) -> (f64, f64) {
    let share = |bytes: &[u16]| {
        let is_code = |&&at: &&u16| debugger.code.bytes[at as usize] != ByteKind::Data;
        bytes.iter().filter(is_code).count() as f64 / bytes.len() as f64
    };
    (share(code), share(data))
}

#[test]
fn nearly_all_code_is_found_and_nearly_no_data_is_mistaken_for_it() {
    for (program, file) in [
        (&PELLET_EATER, include_str!("pellet-eater.code")),
        (&TURNIP_PATROL, include_str!("turnip-patrol.code")),
        (&KOI_POND, include_str!("koi-pond.code")),
        (&MICROSOFT_BASIC, include_str!("basic.code")),
    ] {
        let (found, mistaken) = score(program, file);
        assert!(found >= 0.99, "{}: found {found}", program.name);
        assert!(mistaken <= 0.01, "{}: mistook {mistaken}", program.name);
    }
}

/// A cartridge is judged on the banks in view, given only the names in those.
#[test]
fn the_code_in_the_banks_showing_is_found() {
    for (program, file) in [
        (&DEEP_ROOTS, include_str!("deep-roots.code")),
        (&NIGHT_TRAIN, include_str!("night-train.code")),
    ] {
        let mut nes = Nes::new(Cartridge::from_file(program.file).unwrap());
        let mut debugger = Debugger::default();
        debugger.run(&mut nes, 40_000_000);
        // A program that all fits at once has no banks to tell apart.
        let shows = |bank: Option<u16>, at| {
            let showing = nes.bank_at(at);
            bank.is_none() || showing.is_none() || showing == bank
        };
        let names = program.names();
        let names = names.filter(|it| it.size.is_none() && shows(it.bank, it.address));
        debugger.code.known = names.map(|it| it.address).collect();
        debugger.code.find(&nes);

        let (mut code, mut data) = (Vec::new(), Vec::new());
        for line in file.lines() {
            let (bank, range) = line.split_once(':').unwrap();
            let (some_code, some_data) = truth(range);
            let bank = Some(bank.parse().unwrap());
            code.extend(some_code.into_iter().filter(|&at| shows(bank, at)));
            data.extend(some_data.into_iter().filter(|&at| shows(bank, at)));
        }
        let score = shares(&debugger, &code, &data);
        println!("{}: {score:?}", program.name);
        assert!(score.0 >= 0.99, "{}: found {}", program.name, score.0);
        assert!(score.1 <= 0.01, "{}: mistook {}", program.name, score.1);
    }
}

/// The C64's own system can be read too, though nothing names its routines.
#[test]
fn the_systems_own_code_is_found() {
    let mut c64 = C64::new(open_roms());
    let mut debugger = Debugger::default();
    debugger.run(&mut c64, 3_000_000);
    debugger.code.find(&c64);
    let is_code = |at: u16| debugger.code.bytes[at as usize] == ByteKind::Start;
    // Where the reset button and interrupts go, by way of an address in RAM.
    let to = |at| u16::from_le_bytes([c64.peek(at), c64.peek(at + 1)]);
    for pointer in [0xFFFA, 0xFFFC, 0xFFFE, 0x0314, 0x0316, 0x0318] {
        assert!(is_code(to(pointer)), "{pointer:04X}");
    }
    // The list of jumps that programs call, such as this one to print.
    assert!(is_code(0xFFD2));
    let kernal = &debugger.code.bytes[0xE000..];
    let found = kernal.iter().filter(|&&it| it != ByteKind::Data).count();
    println!("{found} of {} KERNAL bytes", kernal.len());
}
