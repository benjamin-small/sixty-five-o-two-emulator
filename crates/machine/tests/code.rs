//! Telling code from data.

use emu6502_machine::{ByteKind, CodeMap, Debugger, FlatMachine, Machine};
use ByteKind::{Data, Rest, Start};

const ORIGIN: u16 = 0x0600;

fn machine(program: &[u8]) -> FlatMachine {
    FlatMachine::with_program(ORIGIN, program).unwrap()
}

/// What each byte of a program is, given the places known to be code.
fn kinds(program: &[u8], known: &[u16]) -> Vec<ByteKind> {
    let mut code = CodeMap {
        known: known.to_vec(),
        ..CodeMap::default()
    };
    let mut machine = machine(program);
    // Being at an instruction makes it code, so be somewhere else.
    machine.cpu.jump_to(0x0700);
    code.find(&machine);
    let start = ORIGIN as usize;
    code.bytes[start..start + program.len()].to_vec()
}

#[test]
fn a_picture_between_two_routines_is_data() {
    #[rustfmt::skip]
    let program = [
        0x20, 0x08, 0x06, // JSR second
        0x60,             // RTS
        0xA9, 0x20, 0x85, 0x20, // a picture that looks like code
        0xE8,             // second: INX
        0xD0, 0xFD,       // BNE second
        0x60,             // RTS
        0xFF,
    ];
    #[rustfmt::skip]
    let expected = [
        Start, Rest, Rest,
        Start,
        Data, Data, Data, Data,
        Start,
        Start, Rest,
        Start,
        Data,
    ];
    assert_eq!(kinds(&program, &[ORIGIN]), expected);
}

#[test]
fn both_ways_out_of_a_branch_are_followed_and_jumps_go_one_way() {
    // BEQ to the INX; JMP to the INX; a byte of data; INX; BRK; data.
    let program = [0xF0, 0x04, 0x4C, 0x06, 0x06, 0x01, 0xE8, 0x00, 0x01];
    assert_eq!(
        kinds(&program, &[ORIGIN]),
        [Start, Rest, Start, Rest, Rest, Data, Start, Start, Data]
    );
}

#[test]
fn a_place_that_makes_no_sense_as_code_is_left_alone() {
    // An undocumented instruction that nothing has run.
    assert_eq!(kinds(&[0x02, 0xE8], &[ORIGIN]), [Data, Data]);
    // An instruction that would run into one that is known.
    assert_eq!(
        kinds(&[0xEA, 0xAD, 0xE8, 0x60], &[ORIGIN + 2, ORIGIN]),
        [Start, Data, Start, Start]
    );
}

#[test]
fn a_place_known_to_be_data_stops_it() {
    // LDX #$01 and a BNE back to it, which is always taken. Then a table.
    let program = [0xA2, 0x01, 0xD0, 0xFC, 0xA9, 0x05];
    let mut machine = machine(&program);
    machine.cpu.jump_to(0x0700);
    let mut code = CodeMap {
        known: vec![ORIGIN],
        ..CodeMap::default()
    };
    code.find(&machine);
    assert_eq!(code.bytes[0x0604], Start);
    code.known_data.push(0x0604);
    code.find(&machine);
    assert_eq!(code.bytes[0x0604..0x0606], [Data, Data]);
    // Unless it has run after all.
    code.ran[0x0604] = Some(0xA9);
    code.find(&machine);
    assert_eq!(code.bytes[0x0604..0x0606], [Start, Rest]);
}

#[test]
fn a_guess_does_not_swallow_known_data() {
    // LDX #$01, a BNE back to it, which is always taken, and a spare $AD. That
    // would be LDA with the first two bytes of the table for its address.
    let mut machine = machine(&[0xA2, 0x01, 0xD0, 0xFC, 0xAD, 0x05, 0x06, 0xE8]);
    machine.cpu.jump_to(0x0700);
    let mut code = CodeMap {
        known: vec![ORIGIN],
        known_data: vec![0x0605],
        ..CodeMap::default()
    };
    code.find(&machine);
    assert_eq!(code.bytes[0x0604..0x0608], [Data; 4]);
    // Unless it has run after all.
    code.ran[0x0604] = Some(0xAD);
    code.find(&machine);
    assert_eq!(code.bytes[0x0604..0x0608], [Start, Rest, Rest, Start]);
}

#[test]
fn a_jump_to_an_address_it_worked_out_is_found_by_running() {
    // JMP (0010), and at 0604 INX and RTS.
    let mut machine = machine(&[0x6C, 0x10, 0x00, 0xFF, 0xE8, 0x60]);
    machine.poke(0x0010, 0x04);
    machine.poke(0x0011, 0x06);
    machine.cpu.jump_to(ORIGIN);
    let mut debugger = Debugger::default();
    debugger.code.known.push(ORIGIN);
    debugger.code.find(&machine);
    assert_eq!(debugger.code.bytes[0x0604], Data);

    // Past the jump, but not past the INX: the processor being there is enough.
    debugger.run(&mut machine, 5);
    debugger.code.find(&machine);
    assert_eq!(debugger.code.bytes[0x0604..0x0607], [Start, Start, Data]);

    debugger.run(&mut machine, 2);
    machine.cpu.jump_to(ORIGIN);
    debugger.code.find(&machine);
    assert_eq!(debugger.code.bytes[0x0604..0x0607], [Start, Start, Data]);
}

#[test]
fn what_ran_no_longer_counts_once_something_else_is_there() {
    let mut machine = machine(&[0xE8, 0x4C, 0x00, 0x06]);
    let mut debugger = Debugger::default();
    debugger.run(&mut machine, 5);
    assert_eq!(debugger.code.ran[0x0600], Some(0xE8));
    machine.cpu.jump_to(0x0700);
    machine.poke(0x0600, 0x37);
    debugger.code.find(&machine);
    assert_eq!(debugger.code.bytes[0x0600..0x0602], [Data, Start]);
}

#[test]
fn an_instruction_hidden_in_another_is_marked_too() {
    // BIT hides LDA #$02 when the first is run, as BASIC does to skip it. Then
    // a jump goes into the middle of it.
    let mut machine = machine(&[0x2C, 0xA9, 0x02, 0x4C, 0x01, 0x06]);
    let mut debugger = Debugger::default();
    debugger.run(&mut machine, 20);
    debugger.code.find(&machine);
    assert_eq!(
        debugger.code.bytes[0x0600..0x0606],
        [Start, Start, Rest, Start, Rest, Rest]
    );
}

#[test]
fn undocumented_instructions_count_once_they_have_run() {
    // LAX $10, then a jump back.
    let mut machine = machine(&[0xA7, 0x10, 0x4C, 0x00, 0x06]);
    let mut debugger = Debugger::default();
    debugger.run(&mut machine, 12);
    debugger.code.find(&machine);
    assert_eq!(debugger.code.bytes[0x0600..0x0603], [Start, Rest, Start]);
}

#[test]
fn where_interrupts_go_is_code() {
    let mut machine = machine(&[0xE8, 0x40]);
    machine.poke(0xFFFE, 0x00);
    machine.poke(0xFFFF, 0x06);
    machine.cpu.jump_to(0x0700);
    let mut code = CodeMap::default();
    code.find(&machine);
    assert_eq!(code.bytes[0x0600..0x0602], [Start, Start]);
    // The other one was never set, so it says 0000. Nothing is there.
    assert_eq!(code.bytes[0x0000], Data);
}

#[test]
fn code_can_run_past_the_end_of_memory() {
    let mut machine = FlatMachine::default();
    machine.cpu.jump_to(0x0700);
    machine.poke(0xFFFF, 0xA9);
    machine.poke(0x0000, 0x05);
    machine.poke(0x0001, 0x60);
    let mut code = CodeMap {
        known: vec![0xFFFF],
        ..CodeMap::default()
    };
    code.find(&machine);
    assert_eq!(code.bytes[0xFFFF], Start);
    assert_eq!(code.bytes[0x0000..0x0003], [Rest, Start, Data]);
}
