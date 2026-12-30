//! Looking ahead at the next instruction.

use emu6502_machine::cpu::{BusCycle, Interrupt, Mnemonic};
use emu6502_machine::{FlatMachine, Machine, LONGEST_STEP};

/// Numbers that look random and are the same every time.
struct Dice(u32);

impl Dice {
    fn byte(&mut self) -> u8 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as u8
    }

    fn is_heads(&mut self) -> bool {
        self.byte() & 1 == 1
    }
}

/// A machine about to run an opcode, with everything else left to chance.
fn about_to_run(opcode: u8, dice: &mut Dice) -> FlatMachine {
    let mut machine = FlatMachine::with_program(0x0600, &[]).unwrap();
    for address in 0..=0xFFFF {
        machine.poke(address, dice.byte());
    }
    let start = u16::from_le_bytes([dice.byte(), dice.byte()]);
    machine.poke(start, opcode);
    let cpu = &mut machine.cpu;
    cpu.jump_to(start);
    [cpu.a, cpu.x, cpu.y, cpu.sp] = [dice.byte(), dice.byte(), dice.byte(), dice.byte()];
    cpu.flags.negative = dice.is_heads();
    cpu.flags.overflow = dice.is_heads();
    cpu.flags.decimal = dice.is_heads();
    cpu.flags.interrupt_disable = dice.is_heads();
    cpu.flags.zero = dice.is_heads();
    cpu.flags.carry = dice.is_heads();
    machine
}

/// Look ahead, then run an instruction and see whether that is what happens.
fn check(machine: &mut FlatMachine) {
    let before = machine.clone();
    let ahead = machine.look_ahead();
    assert!(*machine == before, "looking changed something");

    machine.step_instruction();
    let recent = &machine.activity.recent;
    let ran = recent.iter().skip(before.activity.recent.len());
    assert!(ahead.cycles.iter().eq(ran), "{:?}", ahead.instruction);
    assert_eq!(ahead.cpu, machine.cpu);
}

#[test]
fn every_instruction_does_what_it_said() {
    let mut dice = Dice(6502);
    for opcode in 0..=0xFF {
        for _ in 0..8 {
            let mut machine = about_to_run(opcode, &mut dice);
            let line = machine.disassemble(machine.cpu.pc);
            assert_eq!(machine.look_ahead().instruction, Some(line));
            assert_eq!(machine.look_ahead().interrupt, None);
            check(&mut machine);
        }
    }
}

#[test]
fn partway_through_one_it_is_the_rest_of_it() {
    let mut dice = Dice(1982);
    for opcode in 0..=0xFF {
        let mut machine = about_to_run(opcode, &mut dice);
        let line = machine.disassemble(machine.cpu.pc);
        machine.activity.recent_limit = 1_000;
        machine.tick();
        machine.tick();
        if machine.cpu.is_between_instructions() || machine.cpu.is_jammed() {
            continue;
        }
        assert_eq!(machine.look_ahead().instruction, Some(line));
        check(&mut machine);
    }
}

#[test]
fn bytes_changed_after_they_were_read_make_no_difference() {
    let mut dice = Dice(1985);
    for opcode in 0..=0xFF {
        for cycles in 1..8 {
            let mut machine = about_to_run(opcode, &mut dice);
            machine.activity.recent_limit = 1_000;
            let start = machine.cpu.pc;
            machine.run_cycles(cycles);
            if machine.cpu.is_between_instructions() || machine.cpu.is_jammed() {
                break;
            }
            for offset in 0..3 {
                machine.poke(start.wrapping_add(offset), dice.byte());
            }
            let said = machine.look_ahead().instruction;
            check(&mut machine);
            // One that locks up the processor never finishes.
            if !machine.cpu.is_jammed() {
                assert_eq!(said, machine.recent_instructions(1).pop());
            }
        }
    }
}

#[test]
fn says_whether_a_branch_is_taken() {
    // BEQ to itself
    let mut machine = FlatMachine::with_program(0x0600, &[0xF0, 0xFE]).unwrap();
    machine.cpu.flags.zero = false;
    let ahead = machine.look_ahead();
    assert_eq!(ahead.instruction.unwrap().opcode.mnemonic, Mnemonic::BEQ);
    assert_eq!(ahead.takes_branch(), Some(false));
    assert_eq!((ahead.cycles.len(), ahead.cpu.pc), (2, 0x0602));

    machine.cpu.flags.zero = true;
    let ahead = machine.look_ahead();
    assert_eq!(ahead.takes_branch(), Some(true));
    assert_eq!((ahead.cycles.len(), ahead.cpu.pc), (3, 0x0600));

    // Partway through it, that is settled.
    machine.tick();
    machine.tick();
    assert_eq!(machine.look_ahead().takes_branch(), Some(true));

    let machine = FlatMachine::with_program(0x0600, &[0xEA]).unwrap();
    assert_eq!(machine.look_ahead().takes_branch(), None);
}

#[test]
fn an_interrupt_can_come_first() {
    let mut machine = FlatMachine::with_program(0x0600, &[0xEA, 0xEA, 0xEA]).unwrap();
    machine.poke(0xFFFE, 0x00);
    machine.poke(0xFFFF, 0x07);
    machine.cpu.flags.interrupt_disable = false;
    machine.cpu.irq = true;
    // The processor looks for one while it runs an instruction.
    machine.step_instruction();
    let ahead = machine.look_ahead();
    assert_eq!(ahead.interrupt, Some(Interrupt::Irq));
    assert_eq!(ahead.instruction, None);
    assert_eq!((ahead.cycles.len(), ahead.cpu.pc), (7, 0x0700));
    check(&mut machine);

    machine.cpu.reset();
    assert_eq!(machine.look_ahead().interrupt, Some(Interrupt::Reset));
    check(&mut machine);
}

#[test]
fn a_held_up_or_jammed_processor_goes_nowhere() {
    let mut machine = FlatMachine::with_program(0x0600, &[0xEA]).unwrap();
    machine.cpu.rdy = false;
    // As many as it will wait for.
    machine.activity.recent_limit = LONGEST_STEP as usize;
    let ahead = machine.look_ahead();
    assert!(ahead.cycles.iter().all(|cycle| cycle.stalled));
    assert_eq!(ahead.cpu.pc, 0x0600);
    check(&mut machine);

    let mut machine = FlatMachine::with_program(0x0600, &[0x02]).unwrap();
    let ahead = machine.look_ahead();
    assert!(ahead.cpu.is_jammed());
    check(&mut machine);
    assert!(machine.look_ahead().cpu.is_jammed());
}

#[test]
fn works_without_a_record_of_activity() {
    let mut machine = FlatMachine::with_program(0x0600, &[0xA9, 0x05]).unwrap();
    machine.activity.enabled = false;
    let ahead = machine.look_ahead();
    let read: Vec<BusCycle> = ahead.cycles;
    assert_eq!(read[1].value, 5);
    assert_eq!((ahead.cpu.a, machine.cpu.a), (5, 0));
}
