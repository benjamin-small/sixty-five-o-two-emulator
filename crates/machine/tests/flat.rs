//! What an app can rely on from any machine, checked on the flat one.

use emu6502_machine::{FlatMachine, LoadError, Machine, Stop};

/// Writes A to $0200 ten times, then BRK.
const LOOP: [u8; 9] = [
    0xA2, 0x0A, // $0600 LDX #$0A
    0x8D, 0x00, 0x02, // $0602 STA $0200
    0xCA, // $0605 DEX
    0xD0, 0xFA, // $0606 BNE $0602
    0x00, // $0608 BRK
];

fn looping() -> FlatMachine {
    FlatMachine::with_program(0x0600, &LOOP).unwrap()
}

#[test]
fn a_breakpoint_stops_before_its_instruction_runs() {
    let mut machine = looping();
    let at_dex = |m: &FlatMachine| m.cpu.next_instruction() == Some(0x0605);
    assert_eq!(machine.run_until(1_000, at_dex), Stop::Condition);
    assert_eq!(machine.cpu.x, 10);

    // Running again moves on to the next time round the loop.
    assert_eq!(machine.run_until(1_000, at_dex), Stop::Condition);
    assert_eq!(machine.cpu.x, 9);
}

#[test]
fn running_stops_at_the_cycle_limit() {
    let mut machine = looping();
    assert_eq!(machine.run_until(25, |_| false), Stop::CycleLimit);
    assert_eq!(machine.cpu.cycles, 25);
}

#[test]
fn running_stops_when_the_processor_jams() {
    let mut machine = FlatMachine::with_program(0x0600, &[0xEA, 0x02]).unwrap();
    assert_eq!(machine.run_until(1_000, |_| false), Stop::Jammed);
}

#[test]
fn stepping_counts_cycles() {
    let mut machine = looping();
    let cycles: Vec<u32> = (0..4).map(|_| machine.step_instruction()).collect();
    assert_eq!(cycles, [2, 4, 2, 3]);
}

#[test]
fn looking_at_every_address_changes_nothing() {
    let mut machine = looping();
    machine.run_cycles(20);
    let before = machine.clone();
    for address in 0..=0xFFFF {
        machine.peek(address);
        machine.disassemble(address);
    }
    assert_eq!(machine, before);
}

#[test]
fn code_can_be_changed_while_it_runs() {
    let mut machine = looping();
    machine.step_instruction();
    machine.poke(0x0602, 0xE8); // STA becomes INX
    machine.step_instruction();
    assert_eq!(machine.cpu.x, 11);
}

#[test]
fn activity_counts_reads_writes_and_fetches() {
    let mut machine = looping();
    machine.run_until(1_000, |m| m.cpu.next_instruction() == Some(0x0608));
    let activity = machine.activity();
    assert_eq!(activity.writes[0x0200], 10);
    assert_eq!(activity.fetches[0x0602], 10);
    assert_eq!(activity.fetches[0x0600], 1);
    assert_eq!(activity.reads[0x0603], 10, "operand bytes are reads");
    assert_eq!(activity.reads[0x0602], 0, "fetches are counted apart");

    machine.activity_mut().clear();
    assert_eq!(machine.activity().writes[0x0200], 0);
}

#[test]
fn the_latest_cycles_are_kept_in_order() {
    let mut machine = looping();
    machine.activity.recent_limit = 5;
    machine.run_cycles(50);
    let recent: Vec<u64> = machine.activity.recent.iter().map(|c| c.cycle).collect();
    assert_eq!(recent, [45, 46, 47, 48, 49]);
}

#[test]
fn turning_recording_off_does_not_change_the_program() {
    let mut watched = looping();
    let mut unwatched = looping();
    unwatched.activity.enabled = false;
    watched.run_cycles(100);
    unwatched.run_cycles(100);
    assert_eq!(watched.cpu, unwatched.cpu);
    assert_eq!(watched.memory, unwatched.memory);
    assert!(unwatched.activity.recent.is_empty());
    assert_eq!(unwatched.activity.writes[0x0200], 0);
}

#[test]
fn replaying_from_a_saved_machine_gives_the_same_result() {
    let mut machine = looping();
    machine.run_cycles(13); // partway through an instruction
    let saved = machine.clone();
    machine.run_cycles(1_000);
    let first = machine;

    let mut replay = saved;
    replay.run_cycles(1_000);
    assert_eq!(replay, first);
}

#[test]
fn addresses_have_named_areas_with_no_gaps() {
    let machine = FlatMachine::new();
    assert_eq!(machine.region_at(0x01F0).unwrap().name, "Stack");
    assert!((0..=0xFFFF).all(|address| machine.region_at(address).is_some()));
}

#[test]
fn a_program_that_does_not_fit_is_refused_whole() {
    let mut machine = FlatMachine::new();
    assert_eq!(machine.load(0xFFFE, &[1, 2]), Ok(()));
    let error = machine.load(0xFFFE, &[3, 4, 5]).unwrap_err();
    assert_eq!(
        error,
        LoadError {
            address: 0xFFFE,
            len: 3
        }
    );
    assert_eq!(machine.peek(0xFFFE), 1);
}

#[test]
fn reset_starts_from_the_reset_vector_and_keeps_memory() {
    let mut machine = looping();
    machine.load(0xFFFC, &[0x00, 0x06]).unwrap();
    machine.run_cycles(30);
    machine.reset();
    machine.step_instruction();
    assert_eq!(machine.cpu.next_instruction(), Some(0x0600));
    assert_eq!(machine.peek(0x0600), 0xA2);
}

#[test]
fn the_flat_machine_has_no_screen() {
    let mut machine = FlatMachine::new();
    assert_eq!(machine.screen(), None);
    assert_eq!(machine.run_frame(|_| false), None);
    assert_eq!(machine.cpu.cycles, 0);
}

#[test]
fn recent_instructions_are_as_they_were_when_they_ran() {
    // LDA #$01, INX, JMP $0600
    let program = [0xA9, 0x01, 0xE8, 0x4C, 0x00, 0x06];
    let mut machine = FlatMachine::with_program(0x0600, &program).unwrap();
    let recent = |machine: &FlatMachine, count| -> Vec<String> {
        let recent = machine.recent_instructions(count).into_iter();
        recent
            .map(|it| format!("{:04X} {it}", it.address))
            .collect()
    };
    assert!(recent(&machine, 3).is_empty());
    machine.step_instruction();
    machine.step_instruction();
    let ran = ["0600 LDA #$01", "0602 INX"];
    assert_eq!(recent(&machine, 3), ran);
    assert_eq!(recent(&machine, 1), ran[1..]);
    // Partway through the JMP, that one hasn't finished.
    machine.tick();
    assert_eq!(recent(&machine, 3), ran);
    // Changing the code changes neither what ran nor what it did.
    machine.poke(0x0601, 0x02);
    machine.poke(0x0602, 0xC8);
    assert_eq!(recent(&machine, 3), ran);
}
