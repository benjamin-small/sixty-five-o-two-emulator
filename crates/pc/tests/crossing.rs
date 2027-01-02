//! Debugging Crossing, which goes to protected mode and back, and asks DOS for things from there.

mod common;

use common::name;
use emu6502_pc::x86::{Mnemonic, Operand};
use emu6502_pc::{
    Address, Asked, Breakpoint, Call, CallKind, Debugger, Event, Goal, History, Pause, Pc, Request,
    When,
};

const PLENTY: u64 = 10_000_000;

fn crossing() -> Pc {
    let mut pc = Pc::default();
    let file = include_bytes!("../../roms/crossing/CROSSING.COM");
    pc.load(name("CROSSING.COM"), file, "").unwrap();
    pc
}

fn step(debugger: &mut Debugger, pc: &mut Pc) {
    debugger.goal = Some(Goal::Instruction);
    assert_eq!(debugger.run(pc, PLENTY).1, Pause::Arrived);
}

/// Step until the next instruction is a certain one.
fn step_to(debugger: &mut Debugger, pc: &mut Pc, is_it: impl Fn(&Pc) -> bool) {
    while !is_it(pc) {
        step(debugger, pc);
    }
}

fn is_request_in_32_bit_code(pc: &Pc) -> bool {
    let line = pc.next_instruction();
    pc.next_address().is_wide
        && line.mnemonic == Mnemonic::Interrupt
        && matches!(line.operands[0], Operand::Number(0x21, _))
}

#[test]
fn a_step_goes_over_a_request_and_both_changes_of_mode() {
    let (mut pc, mut debugger) = (crossing(), Debugger::default());
    step_to(&mut debugger, &mut pc, is_request_in_32_bit_code);
    let at = pc.next_address();
    assert_eq!(at.segment, 0x08);
    let printed = pc.printed.len();
    let (ran, pause) = debugger.step_over(&mut pc, PLENTY);
    assert_eq!(pause, Pause::Arrived);
    assert_eq!(pc.next_address(), at.plus(2));
    assert!(pc.printed.len() > printed, "{ran}");
    assert_eq!(debugger.calls, []);
}

#[test]
fn a_step_goes_over_and_out_of_a_change_of_mode() {
    let (mut pc, mut debugger) = (crossing(), Debugger::default());
    // To each call of a routine that returns in the other mode: first to protected, then to real.
    for _ in 0..2 {
        let changes = |pc: &Pc| {
            let mut later = pc.clone();
            let was = pc.cpu.is_protected();
            later.tick();
            pc.next_instruction().mnemonic == Mnemonic::Call
                && Debugger::default().step_over(&mut later.clone(), 0).0 == 0
                && {
                    let back = pc.next_address();
                    let length = pc.next_instruction().length as u32;
                    let (mut pc, mut debugger) = (pc.clone(), Debugger::default());
                    debugger.step_over(&mut pc, 1000).1 == Pause::Arrived
                        && pc.cpu.next_address() == back.plus(length).linear()
                        && pc.cpu.is_protected() != was
                }
        };
        step_to(&mut debugger, &mut pc, changes);
        let (at, was) = (pc.next_address(), pc.cpu.is_protected());
        let back = at.plus(pc.next_instruction().length.into());
        let outer = debugger.calls.len();
        // Out of it from every instruction that it has.
        let mut inside = (pc.clone(), debugger.clone());
        step(&mut inside.1, &mut inside.0);
        while inside.1.calls.len() > outer {
            let (mut pc, mut debugger) = inside.clone();
            assert_eq!(debugger.calls.last().unwrap().from, at);
            assert_eq!(debugger.calls.last().unwrap().back, back);
            let pause = debugger.step_out(&mut pc, PLENTY).unwrap().1;
            assert_eq!(pause, Pause::Arrived);
            assert_eq!(pc.next_address().linear(), back.linear());
            assert_eq!(pc.cpu.is_protected(), !was);
            step(&mut inside.1, &mut inside.0);
        }
        assert_eq!(debugger.step_over(&mut pc, PLENTY).1, Pause::Arrived);
        assert_eq!(pc.next_address().linear(), back.linear());
    }
}

#[test]
fn calls_from_both_modes_keep_their_addresses() {
    let (mut pc, mut debugger) = (crossing(), Debugger::default());
    step_to(&mut debugger, &mut pc, is_request_in_32_bit_code);
    let at = pc.next_address();
    debugger.add(Breakpoint::for_dos(Some(9)));
    let pause = debugger.run(&mut pc, PLENTY).1;
    assert!(matches!(pause, Pause::Asked { .. }), "{pause:?}");
    assert!(!pc.cpu.is_protected());
    let [request, routine] = debugger.calls[..] else {
        panic!("{:?}", debugger.calls);
    };
    assert_eq!((request.from, request.back), (at, at.plus(2)));
    assert_eq!(request.kind, CallKind::Asked(0x21));
    assert_eq!((routine.from.segment, routine.kind), (8, CallKind::Near));
    assert_eq!(pc.next_address().segment, 0x0742);
}

#[test]
fn a_chips_interrupt_in_32_bit_code_knows_its_way_back() {
    let (mut pc, mut debugger) = (crossing(), Debugger::default());
    let waits =
        |pc: &Pc| pc.next_address().is_wide && pc.next_instruction().mnemonic == Mnemonic::Halt;
    step_to(&mut debugger, &mut pc, waits);
    let back = pc.next_address().plus(1);
    step(&mut debugger, &mut pc);
    step(&mut debugger, &mut pc);
    let [call] = debugger.calls[..] else {
        panic!("{:?}", debugger.calls);
    };
    assert_eq!((call.kind, call.back), (CallKind::Interrupt(8), back));
    debugger.step_out(&mut pc, PLENTY).unwrap();
    assert_eq!(pc.next_address(), back);
}

#[test]
fn a_request_is_listed_with_the_programs_own_instruction() {
    let (mut pc, mut debugger) = (crossing(), Debugger::default());
    step_to(&mut debugger, &mut pc, is_request_in_32_bit_code);
    let at = pc.next_address();
    assert_eq!(debugger.run(&mut pc, PLENTY).1.to_owned(), {
        let code = 0;
        Pause::Stopped(emu6502_pc::Stop::Finished { code })
    });
    let asked: Vec<&Asked> = debugger.asked.iter().collect();
    let numbers: Vec<u8> = asked.iter().map(|it| it.request.number).collect();
    assert_eq!(numbers, [0x88, 9, 9, 9, 9, 0x4C]);
    let whose: Vec<Option<Address>> = asked.iter().map(|it| it.for_program).collect();
    assert_eq!(whose[1], None);
    assert_eq!(whose[2], Some(at));
    assert!(whose[3].is_some_and(|it| it.is_wide && it != at));
    assert_eq!(whose[4..], [None, None]);
    // The one that DOS got is in the program's small extender, in real mode.
    assert_eq!(asked[2].from, asked[3].from);
    assert_eq!(asked[2].from.segment, 0x0742);
}

#[test]
fn it_pauses_where_32_bit_code_begins() {
    let (mut pc, mut debugger) = (crossing(), Debugger::default());
    let pause = debugger.run_to_32_bit(&mut pc, PLENTY).1;
    assert_eq!(pause, Pause::Arrived);
    assert!(pc.next_address().is_wide);
    // That is the first one: it gives the other segment registers their selectors.
    assert_eq!(pc.next_instruction().to_string(), "MOV AX,0010");
    assert_eq!(debugger.goal, None);
    // A program that never gets there just ends.
    let mut pc = common::pc_with(&[0xCD, 0x20], "");
    let pause = Debugger::default().run_to_32_bit(&mut pc, PLENTY).1;
    assert!(matches!(pause, Pause::Stopped(_)), "{pause:?}");
}

#[test]
fn going_back_crosses_too() {
    let (mut pc, mut debugger, mut history) = (crossing(), Debugger::default(), History::default());
    (history.every, history.limit) = (5000, 1000);
    let mut seen: Vec<(Pc, Vec<Call>)> = Vec::new();
    while pc.stopped.is_none() {
        // Being interrupted isn't a step of the program.
        if seen.last().is_none_or(|(last, _)| last.steps != pc.steps) {
            seen.push((pc.clone(), debugger.calls.clone()));
        }
        debugger.goal = Some(Goal::Instruction);
        history.run(&mut debugger, &mut pc, PLENTY);
    }
    assert!(seen.iter().filter(|(pc, _)| pc.cpu.is_protected()).count() > 50);
    // Ending isn't a step, so the last one is to where it asked for that.
    for (before, calls) in seen.iter().rev().skip(1) {
        assert_eq!(history.back(&mut debugger, &mut pc, 1), 1);
        // While it waits for the timer, every moment is the same step.
        if !pc.cpu.halted {
            assert!(&pc == before, "{}", pc.next_address());
        }
        assert_eq!(&debugger.calls, calls);
    }
    assert!(!pc.cpu.is_protected());
}

#[test]
fn breakpoints_work_by_the_address_that_both_modes_share() {
    let (mut pc, mut debugger) = (crossing(), Debugger::default());
    debugger.add(Breakpoint::new(0x20_0000, When::Changed));
    let pause = debugger.run(&mut pc, PLENTY).1;
    assert!(matches!(pause, Pause::Touched { .. }), "{pause:?}");
    assert!(pc.next_address().is_wide);
    assert_eq!(pc.peek(0x20_0000), b'h');
    let request = Request {
        interrupt: 0x21,
        number: 0x4C,
    };
    debugger.add(Breakpoint::for_dos(Some(0x4C)));
    let pause = loop {
        match debugger.run(&mut pc, PLENTY).1 {
            Pause::Touched { .. } => continue,
            pause => break pause,
        }
    };
    let Pause::Asked { request: asked, .. } = pause else {
        panic!("{pause:?}");
    };
    assert_eq!(asked, request);
    assert!(matches!(pc.tick(), Event::Done));
}
