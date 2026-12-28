//! Pausing for a reason, and stepping around routines.

use emu6502_machine::{
    Breakpoint, Call, CallKind, Cause, Condition, Debugger, FlatMachine, Machine, Pause, Touch,
    When,
};

const PLENTY: u64 = 100_000;

fn at(address: u16, program: &[u8]) -> FlatMachine {
    let mut machine = FlatMachine::with_program(address, program).unwrap();
    machine.cpu.sp = 0xFF;
    machine
}

fn pausing(breakpoints: impl IntoIterator<Item = Breakpoint>) -> Debugger {
    let mut debugger = Debugger::default();
    debugger.breakpoints.extend(breakpoints);
    debugger
}

fn condition(text: &str) -> Option<Condition> {
    Some(Condition::parse(text, |_| None).unwrap())
}

/// Counts X up from 0 for ever.
const COUNTING: [u8; 6] = [
    0xA2, 0x00, // $0600 LDX #$00
    0xE8, // $0602 INX
    0x4C, 0x02, 0x06, // $0603 JMP $0602
];

#[test]
fn pauses_before_an_instruction_and_then_moves_on() {
    let mut machine = at(0x0600, &COUNTING);
    let mut debugger = pausing([Breakpoint::new(0x0602, When::Run)]);
    for x in 0..3 {
        let (_, pause) = debugger.run(&mut machine, PLENTY);
        assert_eq!(
            pause,
            Pause::Reached {
                breakpoint: 0,
                address: 0x0602
            }
        );
        assert_eq!(machine.cpu.x, x, "the instruction hasn't run yet");
    }
    assert_eq!(debugger.breakpoints[0].hits, 3);
}

#[test]
fn a_breakpoint_that_is_off_waits_without_being_forgotten() {
    let mut machine = at(0x0600, &COUNTING);
    let mut debugger = pausing([Breakpoint::new(0x0602, When::Run)]);
    debugger.breakpoints[0].enabled = false;
    assert_eq!(debugger.run(&mut machine, 100), (100, Pause::CycleLimit));
    assert_eq!(debugger.breakpoints[0].hits, 0);

    debugger.breakpoints[0].enabled = true;
    let (_, pause) = debugger.run(&mut machine, 100);
    assert!(matches!(pause, Pause::Reached { .. }));
}

#[test]
fn a_condition_picks_one_time_round_a_loop() {
    let mut machine = at(0x0600, &COUNTING);
    let mut debugger = pausing([Breakpoint {
        condition: condition("x = 3"),
        ..Breakpoint::new(0x0603, When::Run)
    }]);
    debugger.run(&mut machine, PLENTY);
    assert_eq!((machine.cpu.x, debugger.breakpoints[0].hits), (3, 1));
}

/// Reads, writes without changing, and changes the byte at $2000.
const TOUCHING: [u8; 15] = [
    0xAD, 0x00, 0x20, // $0600 LDA $2000
    0x8D, 0x00, 0x20, // $0603 STA $2000, the same value
    0xEE, 0x00, 0x20, // $0606 INC $2000
    0xA2, 0x00, // $0609 LDX #$00
    0x9D, 0x00, 0x20, // $060B STA $2000,X, back to 7
    0x02, // $060E JAM
];

/// What pauses it at `$2000`, and which instructions those were.
fn touches(when: When) -> Vec<(Touch, u16)> {
    let mut machine = at(0x0600, &TOUCHING);
    machine.poke(0x2000, 7);
    let mut debugger = pausing([Breakpoint::new(0x2000, when)]);
    let mut found = Vec::new();
    loop {
        match debugger.run(&mut machine, PLENTY).1 {
            Pause::Touched {
                breakpoint: 0,
                touch,
                by: Cause::Instruction(by),
            } => {
                let next = machine.cpu.next_instruction().unwrap();
                assert_eq!(
                    next,
                    machine.disassemble(by).next_address(),
                    "just after it"
                );
                found.push((touch, by));
            }
            pause => {
                assert_eq!(pause, Pause::Jammed);
                return found;
            }
        }
    }
}

fn touch(from: u8, to: u8) -> Touch {
    Touch {
        address: 0x2000,
        from,
        to,
    }
}

#[test]
fn pauses_after_a_read() {
    // STA with an index reads the address too, before it writes. Nobody who
    // asks what reads a variable wants to hear about that.
    assert_eq!(
        touches(When::Read),
        [(touch(7, 7), 0x0600), (touch(7, 7), 0x0606)]
    );
}

#[test]
fn pauses_after_a_write() {
    let expected = [
        (touch(7, 7), 0x0603),
        (touch(7, 8), 0x0606),
        (touch(8, 7), 0x060B),
    ];
    assert_eq!(touches(When::Written), expected);
}

#[test]
fn pauses_after_a_change_but_not_a_write_of_the_same_value() {
    let expected = [(touch(7, 8), 0x0606), (touch(8, 7), 0x060B)];
    assert_eq!(touches(When::Changed), expected);
}

#[test]
fn running_an_instruction_is_not_reading_it() {
    let mut machine = at(0x0600, &TOUCHING);
    let mut debugger = pausing([Breakpoint {
        last: 0x060E,
        ..Breakpoint::new(0x0600, When::Read)
    }]);
    assert_eq!(debugger.run(&mut machine, PLENTY).1, Pause::Jammed);
}

#[test]
fn a_range_says_which_byte_it_was() {
    let mut machine = at(0x0600, &TOUCHING);
    let mut debugger = pausing([Breakpoint {
        last: 0x20FF,
        ..Breakpoint::new(0x1F00, When::Changed)
    }]);
    let (_, pause) = debugger.run(&mut machine, PLENTY);
    let touch = Touch {
        address: 0x2000,
        from: 0,
        to: 1,
    };
    assert_eq!(
        pause,
        Pause::Touched {
            breakpoint: 0,
            touch,
            by: Cause::Instruction(0x0606)
        }
    );
}

#[test]
fn a_condition_sees_the_new_value() {
    // DEC $10 for ever.
    let mut machine = at(0x0600, &[0xC6, 0x10, 0x4C, 0x00, 0x06]);
    machine.poke(0x10, 4);
    let mut debugger = pausing([Breakpoint {
        condition: condition("0010 < 2"),
        ..Breakpoint::new(0x10, When::Changed)
    }]);
    debugger.run(&mut machine, PLENTY);
    assert_eq!(machine.peek(0x10), 1);
}

#[test]
fn changing_a_byte_yourself_does_not_pause_it() {
    let mut machine = at(0x0600, &COUNTING);
    let mut debugger = pausing([Breakpoint::new(0x2000, When::Changed)]);
    debugger.run(&mut machine, 50);
    machine.poke(0x2000, 9);
    assert_eq!(debugger.run(&mut machine, 50).1, Pause::CycleLimit);
}

#[test]
fn running_a_cycle_at_a_time_pauses_in_the_same_places() {
    let places = |chunk: u64| {
        let mut machine = at(0x0600, &TOUCHING);
        let mut debugger = pausing([
            Breakpoint::new(0x2000, When::Read),
            Breakpoint::new(0x2000, When::Changed),
            Breakpoint::new(0x0609, When::Run),
        ]);
        let mut places = Vec::new();
        loop {
            match debugger.run(&mut machine, chunk).1 {
                Pause::CycleLimit => {}
                Pause::Jammed => return places,
                pause => places.push((machine.cpu.cycles, pause)),
            }
        }
    };
    assert_eq!(places(1), places(PLENTY));
    assert_eq!(places(7), places(PLENTY));
    assert_eq!(
        places(1).len(),
        3,
        "the read, INC once for both its reasons, and the last STA"
    );
}

/// Calls a routine that calls itself, from the same place, X times.
const RECURSIVE: [u8; 17] = [
    0xA2, 0x03, // $0600 LDX #$03
    0x20, 0x08, 0x06, // $0602 JSR $0608
    0xEA, // $0605 NOP
    0xEA, // $0606 NOP
    0x02, // $0607 JAM
    0xCA, // $0608 DEX
    0xF0, 0x03, // $0609 BEQ $060E
    0x20, 0x08, 0x06, // $060B JSR $0608
    0xA0, 0x07, // $060E LDY #$07
    0x60, // $0610 RTS
];

fn run_to(debugger: &mut Debugger, machine: &mut FlatMachine, address: u16) {
    assert_eq!(debugger.run_to(machine, address, PLENTY).1, Pause::Arrived);
    assert_eq!(machine.cpu.next_instruction(), Some(address));
}

#[test]
fn steps_over_a_routine_that_calls_itself() {
    let mut machine = at(0x0600, &RECURSIVE);
    let mut debugger = Debugger::default();
    run_to(&mut debugger, &mut machine, 0x060B);
    assert_eq!(machine.cpu.x, 2);
    assert_eq!(debugger.step_over(&mut machine, PLENTY).1, Pause::Arrived);
    assert_eq!(machine.cpu.next_instruction(), Some(0x060E));
    assert_eq!(
        (machine.cpu.x, debugger.calls.len()),
        (0, 1),
        "the outer one"
    );
}

#[test]
fn stepping_over_anything_else_runs_one_instruction() {
    let mut machine = at(0x0600, &RECURSIVE);
    let mut debugger = Debugger::default();
    assert_eq!(
        debugger.step_over(&mut machine, PLENTY),
        (2, Pause::Arrived)
    );
    assert_eq!(machine.cpu.next_instruction(), Some(0x0602));
}

#[test]
fn steps_out_to_whoever_called() {
    let mut machine = at(0x0600, &RECURSIVE);
    let mut debugger = Debugger::default();
    run_to(&mut debugger, &mut machine, 0x060B);
    run_to(&mut debugger, &mut machine, 0x0608);
    assert_eq!(debugger.calls.len(), 2);
    assert_eq!(
        debugger.step_out(&mut machine, PLENTY).unwrap().1,
        Pause::Arrived
    );
    assert_eq!(machine.cpu.next_instruction(), Some(0x060E));
    debugger.step_out(&mut machine, PLENTY);
    assert_eq!(machine.cpu.next_instruction(), Some(0x0605));
    assert_eq!(
        debugger.step_out(&mut machine, PLENTY),
        None,
        "nothing called this"
    );
    assert_eq!(machine.cpu.next_instruction(), Some(0x0605), "so it stays");
}

#[test]
fn a_step_that_takes_long_can_go_on_later() {
    let mut machine = at(0x0600, &RECURSIVE);
    let mut debugger = Debugger::default();
    run_to(&mut debugger, &mut machine, 0x0602);
    assert_eq!(debugger.step_over(&mut machine, 5), (5, Pause::CycleLimit));
    assert!(debugger.goal.is_some());
    assert_eq!(debugger.run(&mut machine, PLENTY).1, Pause::Arrived);
    assert_eq!(machine.cpu.next_instruction(), Some(0x0605));
    assert!(debugger.goal.is_none());
}

#[test]
fn a_breakpoint_on_the_way_ends_a_step() {
    let mut machine = at(0x0600, &RECURSIVE);
    let mut debugger = pausing([Breakpoint::new(0x060E, When::Run)]);
    run_to(&mut debugger, &mut machine, 0x0602);
    let (_, pause) = debugger.step_over(&mut machine, PLENTY);
    assert_eq!(
        pause,
        Pause::Reached {
            breakpoint: 0,
            address: 0x060E
        }
    );
    assert!(debugger.goal.is_none());
}

#[test]
fn steps_over_a_routine_that_leaves_something_on_the_stack() {
    // As BASIC does: take the return address, push a byte for the caller, and
    // jump back.
    let mut machine = at(
        0x0600,
        &[
            0x20, 0x05, 0x06, // $0600 JSR $0605
            0x68, // $0603 PLA
            0x02, // $0604 JAM
            0x68, 0x85, 0x20, // $0605 PLA, STA $20
            0x68, 0x85, 0x21, // $0608 PLA, STA $21
            0xE6, 0x20, // $060B INC $20
            0xA9, 0x55, 0x48, // $060D LDA #$55, PHA
            0x6C, 0x20, 0x00, // $0610 JMP ($0020)
        ],
    );
    let mut debugger = Debugger::default();
    assert_eq!(debugger.step_over(&mut machine, PLENTY).1, Pause::Arrived);
    assert_eq!(machine.cpu.next_instruction(), Some(0x0603));
    assert_eq!((machine.cpu.sp, debugger.calls.len()), (0xFE, 0));
}

#[test]
fn lists_calls_and_not_other_things_on_the_stack() {
    // Pushes two bytes that point just after the JSR at $0600.
    let mut machine = at(
        0x0600,
        &[
            0x20, 0x04, 0x06, // $0600 JSR $0604
            0x02, // $0603 JAM
            0xA9, 0x06, 0x48, // $0604 LDA #$06, PHA
            0xA9, 0x02, 0x48, // $0607 LDA #$02, PHA
            0xEA, // $060A NOP
        ],
    );
    let mut debugger = Debugger::default();
    run_to(&mut debugger, &mut machine, 0x060A);
    let call = Call {
        from: 0x0600,
        to: 0x0604,
        sp: 0xFF,
        kind: CallKind::Subroutine,
    };
    assert_eq!(debugger.calls, [call]);
}

/// A program that waits, with an interrupt handler at `$0700`.
fn interrupted() -> FlatMachine {
    let mut machine = at(
        0x0600,
        &[
            0x58, // $0600 CLI
            0xEA, // $0601 NOP
            0xEA, // $0602 NOP
            0xEA, // $0603 NOP
            0x4C, 0x04, 0x06, // $0604 JMP $0604
        ],
    );
    // INC $30, then RTI
    machine.load(0x0700, &[0xE6, 0x30, 0x40]).unwrap();
    machine.load(0xFFFE, &[0x00, 0x07]).unwrap();
    machine
}

#[test]
fn an_interrupt_is_listed_while_it_is_handled() {
    let mut machine = interrupted();
    let mut debugger = Debugger::default();
    run_to(&mut debugger, &mut machine, 0x0602);
    machine.cpu.irq = true;
    run_to(&mut debugger, &mut machine, 0x0700);
    let [call] = debugger.calls[..] else {
        panic!("{:?}", debugger.calls)
    };
    assert_eq!(call.kind, CallKind::Irq);
    assert_eq!(call.from, 0x0603, "what it will go back to");

    machine.cpu.irq = false;
    debugger.step_out(&mut machine, PLENTY).unwrap();
    assert_eq!(machine.cpu.next_instruction(), Some(0x0603));
    assert_eq!(debugger.calls, []);
}

#[test]
fn an_interrupt_does_not_get_in_the_way_of_a_step_over() {
    let mut machine = interrupted();
    let mut debugger = Debugger::default();
    run_to(&mut debugger, &mut machine, 0x0601);
    machine.cpu.irq = true;
    debugger.goal = Some(debugger.over(&machine));
    // Real hardware also holds the line until the handler answers it.
    for _ in 0..200 {
        if machine.peek(0x30) > 0 {
            machine.cpu.irq = false;
        }
        if debugger.run(&mut machine, 1).1 == Pause::Arrived {
            break;
        }
    }
    assert_eq!(machine.peek(0x30), 1, "the handler ran");
    assert_eq!(machine.cpu.next_instruction(), Some(0x0602));
}

#[test]
fn says_when_an_interrupt_wrote_the_byte() {
    let mut machine = interrupted();
    let mut debugger = pausing([Breakpoint {
        last: 0x01FF,
        ..Breakpoint::new(0x0100, When::Changed)
    }]);
    debugger.run(&mut machine, 4);
    machine.cpu.irq = true;
    let Pause::Touched { by, .. } = debugger.run(&mut machine, PLENTY).1 else {
        panic!()
    };
    assert_eq!(by, Cause::Interrupt);
}

#[test]
fn a_reset_forgets_the_calls() {
    let mut machine = at(0x0600, &RECURSIVE);
    machine.load(0xFFFC, &[0x00, 0x06]).unwrap();
    let mut debugger = Debugger::default();
    run_to(&mut debugger, &mut machine, 0x0608);
    machine.reset();
    run_to(&mut debugger, &mut machine, 0x0600);
    assert_eq!(debugger.calls, []);
}

#[test]
fn adding_the_same_breakpoint_again_replaces_it() {
    let mut debugger = pausing([
        Breakpoint::new(0x0602, When::Run),
        Breakpoint::new(0x0602, When::Read),
    ]);
    let again = Breakpoint {
        condition: condition("x > 1"),
        ..Breakpoint::new(0x0602, When::Run)
    };
    debugger.add(again);
    assert_eq!(
        debugger.breakpoints,
        [again, Breakpoint::new(0x0602, When::Read)]
    );
}

#[test]
fn reads_conditions_as_people_type_them() {
    let names = |name: &str| (name == "lives").then_some(0x000A);
    let shown = |text: &str| Condition::parse(text, names).map(|condition| condition.to_string());
    assert_eq!(shown("x = 5").unwrap(), "x = 05");
    assert_eq!(shown("X==5").unwrap(), "x = 05");
    assert_eq!(shown("lives < 2").unwrap(), "$000A < 02");
    assert_eq!(shown("d020<>f1").unwrap(), "$D020 <> F1");
    assert_eq!(shown("$d020 != $f1").unwrap(), "$D020 <> F1");
    assert_eq!(shown("c = 1").unwrap(), "c = 1");
    assert_eq!(shown("pc > 1000").unwrap(), "pc > 1000");
    // A register, as in every other command. The address needs its zeros.
    assert_eq!(shown("a = a").unwrap(), "a = 0A");
    assert_eq!(shown("000a = a").unwrap(), "$000A = 0A");
}

#[test]
fn says_what_is_wrong_with_a_condition() {
    let problem = |text: &str| Condition::parse(text, |_| None).unwrap_err().to_string();
    assert_eq!(problem("x"), "a condition is a comparison, such as x = 5");
    assert_eq!(problem(""), "a condition is a comparison, such as x = 5");
    assert_eq!(
        problem("lives < 2"),
        "'lives' is not a register, a flag or an address"
    );
    assert_eq!(
        problem("x = 100"),
        "'100' is not a hexadecimal number from 00 to FF"
    );
    assert_eq!(
        problem("x = five"),
        "'five' is not a hexadecimal number from 00 to FF"
    );
    assert_eq!(problem("c = 2"), "a flag can only be 0 or 1");
    assert_eq!(
        problem("x <= 5"),
        "'= 5' is not a hexadecimal number from 00 to FF"
    );
}

#[test]
fn a_debugger_changes_nothing_about_how_a_program_runs() {
    let mut plain = at(0x0600, &RECURSIVE);
    let mut watched = plain.clone();
    let mut debugger = pausing([
        Breakpoint::new(0x0608, When::Run),
        Breakpoint::new(0x01FD, When::Changed),
    ]);
    while debugger.run(&mut watched, PLENTY).1 != Pause::Jammed {}
    plain.run_until(PLENTY, |_| false);
    assert_eq!(plain, watched);
}

#[test]
fn running_to_where_it_already_is_goes_once_around() {
    let mut machine = at(0x0600, &COUNTING);
    let mut debugger = Debugger::default();
    run_to(&mut debugger, &mut machine, 0x0602);
    for x in 1..4 {
        run_to(&mut debugger, &mut machine, 0x0602);
        assert_eq!(machine.cpu.x, x);
    }
}

#[test]
fn a_call_is_kept_when_the_stack_wraps_around() {
    let mut program = [0xEA; 0x20];
    program[..3].copy_from_slice(&[0x20, 0x10, 0x06]); // $0600 JSR $0610
    program[0x10..0x16].copy_from_slice(&[
        0xEA, // $0610 NOP
        0x48, // $0611 PHA
        0x68, // $0612 PLA
        0xEA, // $0613 NOP
        0x60, // $0614 RTS
        0xEA,
    ]);
    // Each puts the wrap in a different place: in the call, in the push, or
    // not at all.
    for sp in [0x00, 0x01, 0x02, 0x03, 0xFF] {
        let mut machine = at(0x0600, &program);
        machine.cpu.sp = sp;
        let mut debugger = Debugger::default();
        for address in [0x0610, 0x0611, 0x0612, 0x0613, 0x0614] {
            run_to(&mut debugger, &mut machine, address);
            assert_eq!(debugger.calls.len(), 1, "SP={sp:02X} at {address:04X}");
        }
        let (_, pause) = debugger.step_out(&mut machine, PLENTY).unwrap();
        assert_eq!(pause, Pause::Arrived);
        assert_eq!((machine.cpu.pc, machine.cpu.sp), (0x0603, sp));
        assert!(debugger.calls.is_empty(), "SP={sp:02X}");
    }
}

#[test]
fn moving_the_stack_pointer_yourself_drops_the_calls_it_passes() {
    // JSR $0603; $0603: NOP, then JMP to it.
    let mut machine = at(0x0600, &[0x20, 0x03, 0x06, 0xEA, 0x4C, 0x03, 0x06]);
    let mut debugger = Debugger::default();
    run_to(&mut debugger, &mut machine, 0x0603);
    assert_eq!(debugger.calls.len(), 1);
    machine.cpu.sp = 0xFF;
    debugger.run(&mut machine, 10);
    assert!(debugger.calls.is_empty());
}

#[test]
fn a_program_that_calls_forever_does_not_fill_the_list_forever() {
    // $0600: JSR to itself. The stack has room for 128 return addresses.
    let mut machine = at(0x0600, &[0x20, 0x00, 0x06]);
    let mut debugger = Debugger::default();
    debugger.run(&mut machine, PLENTY);
    assert_eq!(debugger.calls.len(), 128);
    assert!(debugger.calls.iter().all(|call| call.from == 0x0600));
}
