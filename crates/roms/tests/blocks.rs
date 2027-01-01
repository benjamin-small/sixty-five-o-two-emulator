//! Dividing every routine of the real programs into blocks, and seeing that the processor
//! only goes where the blocks say.

use std::collections::{BTreeMap, BTreeSet};

use emu6502_c64::machine::cpu::{Mnemonic, Mode};
use emu6502_c64::machine::{Block, Debugger, Machine, WayKind};
use emu6502_c64::C64;
use emu6502_nes::cartridge::Cartridge;
use emu6502_nes::Nes;
use emu6502_roms::{open_roms, Computer, Program, PROGRAMS, TURNIP_PATROL};

const MOST: usize = 1_000;
const STEPS: usize = 200_000;

/// Run a program for a while, and find its code by the names that are true now.
fn explore<M: Machine>(program: &Program, mut machine: M) -> (M, Debugger) {
    let mut debugger = Debugger::default();
    debugger.run(&mut machine, 6_000_000);
    let bank_at = |at| machine.bank_at(at);
    let names = program.names().filter(|it| it.size.is_none());
    let here = names.filter(|it| {
        it.bank.is_none() || bank_at(it.address).is_none_or(|bank| Some(bank) == it.bank)
    });
    debugger.code.known = here.map(|it| it.address).collect();
    debugger.code.find(&machine);
    (machine, debugger)
}

/// Every routine's blocks are whole: none is empty, no instruction is in two of a routine's, and
/// each way leads to another block or out.
fn check_shape(machine: &impl Machine, debugger: &Debugger) -> BTreeMap<u16, Vec<Block>> {
    let code = &debugger.code;
    let routines = code.routines(machine);
    let all: BTreeMap<u16, Vec<Block>> = routines
        .iter()
        .map(|&at| (at, code.blocks(machine, at, MOST)))
        .collect();
    for (start, blocks) in &all {
        assert!(blocks.len() < MOST, "{start:04X}");
        assert_eq!(blocks[0].start, *start);
        let starts: BTreeSet<u16> = blocks.iter().map(|it| it.start).collect();
        let mut seen = BTreeSet::new();
        for block in blocks {
            assert_eq!(block.instructions[0].address, block.start);
            for it in &block.instructions {
                assert!(
                    seen.insert(it.address),
                    "{:04X} is in two blocks of {start:04X}",
                    it.address
                );
            }
            for way in &block.ways {
                let is_out = way.to != *start && routines.binary_search(&way.to).is_ok();
                assert_eq!(way.leaves, is_out);
                assert!(way.leaves || starts.contains(&way.to));
            }
        }
    }
    all
}

/// Run on, and hold each step against the blocks. Returns how many steps were held against one.
fn check_steps(machine: &mut impl Machine, all: &BTreeMap<u16, Vec<Block>>) -> usize {
    let mut follows: BTreeMap<u16, BTreeSet<u16>> = BTreeMap::new();
    for block in all.values().flatten() {
        for pair in block.instructions.windows(2) {
            follows
                .entry(pair[0].address)
                .or_default()
                .insert(pair[1].address);
        }
        let last = block.instructions.last().unwrap().address;
        follows
            .entry(last)
            .or_default()
            .extend(block.ways.iter().map(|way| way.to));
    }
    let banks: Vec<_> = (0x8000..=0xFFFF)
        .step_by(0x2000)
        .map(|at| machine.bank_at(at))
        .collect();
    let mut held = 0;
    for _ in 0..STEPS {
        let now: Vec<_> = (0x8000..=0xFFFF)
            .step_by(0x2000)
            .map(|at| machine.bank_at(at))
            .collect();
        let is_as_found = now == banks;
        let before = machine.cpu().next_instruction();
        machine.step_instruction();
        let (Some(before), Some(after)) = (before, machine.cpu().next_instruction()) else {
            continue;
        };
        let opcode = machine.disassemble(before).opcode;
        // Where these go isn't for the blocks to say. A call comes back, and the rest could go anywhere.
        let is_known = !matches!(
            opcode.mnemonic,
            Mnemonic::JSR | Mnemonic::RTS | Mnemonic::RTI | Mnemonic::BRK
        ) && opcode.mode != Mode::Indirect;
        if let Some(ways) = follows.get(&before).filter(|_| is_known && is_as_found) {
            assert!(
                ways.contains(&after),
                "{before:04X} went to {after:04X}, not {ways:04X?}"
            );
            held += 1;
        }
    }
    held
}

fn check<M: Machine>(program: &Program, machine: M) {
    let (mut machine, debugger) = explore(program, machine);
    let all = check_shape(&machine, &debugger);
    let held = check_steps(&mut machine, &all);
    println!("{}: {} routines, {held} steps", program.name, all.len());
    // BASIC mostly waits for a key, in a part of the C64's system that nothing calls by name.
    assert!(
        all.len() > 20 && held > STEPS / 2,
        "{}: {held}",
        program.name
    );
}

#[test]
fn the_processor_only_goes_where_the_blocks_say() {
    for program in PROGRAMS {
        match program.computer {
            Computer::C64 => {
                let mut c64 = C64::new(open_roms());
                c64.load_program(program.file).unwrap();
                check(program, c64);
            }
            Computer::Nes => check(
                program,
                Nes::new(Cartridge::from_file(program.file).unwrap()),
            ),
        }
    }
}

/// The one that decides what an alien does.
#[test]
fn an_alien_has_five_choices_and_three_ways_out() {
    let mut c64 = C64::new(open_roms());
    c64.load_program(TURNIP_PATROL.file).unwrap();
    let (c64, debugger) = explore(&TURNIP_PATROL, c64);
    let at = |name| {
        TURNIP_PATROL
            .labels()
            .find(|&(_, it)| it == name)
            .unwrap()
            .0
    };
    let blocks = debugger.code.blocks(&c64, at("move_raider"), MOST);
    let ways = || blocks.iter().flat_map(|block| &block.ways);
    assert_eq!(ways().filter(|way| way.kind == WayKind::Taken).count(), 5);
    let out: BTreeSet<u16> = ways().filter(|way| way.leaves).map(|way| way.to).collect();
    assert_eq!(out, BTreeSet::from(["dive", "pull", "climb"].map(at)));
}
