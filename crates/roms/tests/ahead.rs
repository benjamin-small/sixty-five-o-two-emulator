//! Looking ahead, in the real programs. Their chips interrupt the processor, hold
//! it up, and change when they are read.

use emu6502_c64::{Machine, C64};
use emu6502_nes::cartridge::Cartridge;
use emu6502_nes::Nes;
use emu6502_roms::{
    open_roms, Program, DEEP_ROOTS, KOI_POND, MICROSOFT_BASIC, NIGHT_TRAIN, PELLET_EATER,
    TURNIP_PATROL,
};

/// What there was to see on the way.
#[derive(Default)]
struct Seen {
    interrupts: usize,
    waits: usize,
    branches: [usize; 2],
}

/// Run many instructions, each time saying first what it will do.
fn check(machine: &mut (impl Machine + Clone)) -> Seen {
    machine.activity_mut().recent_limit = 1_200;
    let mut seen = Seen::default();
    for _ in 0..6_000 {
        let ahead = machine.look_ahead();
        machine.activity_mut().recent.clear();
        machine.step_instruction();
        assert!(ahead.cycles.iter().eq(&machine.activity().recent));
        assert_eq!(&ahead.cpu, machine.cpu());
        assert_eq!(ahead.instruction.is_none(), ahead.interrupt.is_some());
        seen.interrupts += usize::from(ahead.interrupt.is_some());
        seen.waits += usize::from(ahead.cycles.iter().any(|cycle| cycle.stalled));
        if let Some(taken) = ahead.takes_branch() {
            seen.branches[usize::from(taken)] += 1;
        }
    }
    seen
}

#[test]
fn comes_true_on_the_c64() {
    let mut interrupts = 0;
    let mut branches = [0, 0];
    for program in [&PELLET_EATER, &TURNIP_PATROL, &KOI_POND, &MICROSOFT_BASIC] {
        let mut c64 = C64::new(open_roms());
        c64.load_program(program.file).unwrap();
        c64.run_cycles(2_000_000);
        let seen = check(&mut c64);
        assert!(seen.waits > 10, "{}", program.id);
        interrupts += seen.interrupts;
        branches[0] += seen.branches[0];
        branches[1] += seen.branches[1];
    }
    // Not every one of them has interrupts, or gets past its first branch.
    assert!(interrupts > 0 && branches[0] > 100 && branches[1] > 100);
}

#[test]
fn comes_true_on_the_nes() {
    for program in [&DEEP_ROOTS, &NIGHT_TRAIN] {
        let program: &Program = program;
        let mut nes = Nes::new(Cartridge::from_file(program.file).unwrap());
        nes.run_cycles(3_000_000);
        let seen = check(&mut nes);
        assert!(seen.interrupts > 0 && seen.waits > 0, "{}", program.id);
        assert!(seen.branches.iter().all(|&count| count > 10));
    }
}
