//! An app can reach in between any two cycles, look, and change things.

use emu6502_cpu::{Cpu, Instruction, Mnemonic, Mode, Opcode, Stage};

fn setup(program: &[u8]) -> (Cpu, Vec<u8>) {
    let mut memory = vec![0; 0x10000];
    memory[0x0600..][..program.len()].copy_from_slice(program);
    let mut cpu = Cpu::new();
    cpu.jump_to(0x0600);
    (cpu, memory)
}

#[test]
fn a_changed_register_is_used_by_the_next_instruction() {
    let (mut cpu, mut memory) = setup(&[0xA9, 0x05, 0x85, 0x10]); // LDA #5, STA $10
    cpu.step_instruction(&mut memory);
    cpu.a = 0x42;
    cpu.step_instruction(&mut memory);
    assert_eq!(memory[0x10], 0x42);
}

#[test]
fn a_changed_flag_changes_which_way_a_branch_goes() {
    let (mut cpu, mut memory) = setup(&[0xF0, 0x10]); // BEQ
    cpu.flags.zero = true;
    cpu.step_instruction(&mut memory);
    assert_eq!(cpu.pc, 0x0612);
}

#[test]
fn the_address_of_a_store_can_be_changed_halfway_through() {
    let (mut cpu, mut memory) = setup(&[0x8D, 0x00, 0x02]); // STA $0200
    cpu.a = 7;
    while cpu.current.stage != Stage::Write {
        cpu.tick(&mut memory);
    }
    assert_eq!(cpu.current.address, 0x0200);
    cpu.current.address = 0x0300;
    cpu.tick(&mut memory);
    assert_eq!((memory[0x0200], memory[0x0300]), (0, 7));
}

#[test]
fn jumping_drops_the_instruction_in_progress() {
    let (mut cpu, mut memory) = setup(&[0xEE, 0x00, 0x02]); // INC $0200
    memory[0x0700] = 0xE8; // INX
    cpu.tick(&mut memory);
    cpu.tick(&mut memory);
    cpu.jump_to(0x0700);
    assert_eq!(cpu.next_access().address, 0x0700);
    cpu.step_instruction(&mut memory);
    assert_eq!((cpu.x, memory[0x0200]), (1, 0));
}

#[test]
fn a_jam_shows_and_only_a_jump_or_reset_clears_it() {
    let (mut cpu, mut memory) = setup(&[0x02]);
    memory[0x0700] = 0xE8;
    cpu.step_instruction(&mut memory);
    assert!(cpu.is_jammed());
    let pc = cpu.pc;
    for _ in 0..1000 {
        cpu.tick(&mut memory);
    }
    assert!(cpu.is_jammed() && cpu.pc == pc);

    let mut rescued = cpu.clone();
    rescued.jump_to(0x0700);
    rescued.step_instruction(&mut memory);
    assert_eq!(rescued.x, 1);

    cpu.reset();
    assert!(!cpu.is_jammed());
}

#[test]
fn stepping_gives_up_if_rdy_never_returns() {
    let (mut cpu, mut memory) = setup(&[0xEA]);
    cpu.rdy = false;
    assert_eq!(cpu.step_instruction(&mut memory), 256);
    assert_eq!(cpu.pc, 0x0600);
}

#[test]
fn the_disassembler_and_the_processor_agree_on_every_length() {
    for byte in 0..=255u8 {
        let opcode = Opcode::decode(byte);
        let changes_course = opcode.mode == Mode::Relative
            || matches!(
                opcode.mnemonic,
                Mnemonic::BRK
                    | Mnemonic::JAM
                    | Mnemonic::JMP
                    | Mnemonic::JSR
                    | Mnemonic::RTI
                    | Mnemonic::RTS
            );
        if changes_course {
            continue;
        }
        let (mut cpu, mut memory) = setup(&[byte, 0x10, 0x02]);
        let expected = Instruction::read(0x0600, |a| memory[a as usize]).next_address();
        cpu.step_instruction(&mut memory);
        assert_eq!(cpu.pc, expected, "{opcode:?}");
    }
}

#[test]
fn a_step_ends_with_its_instruction_even_while_rdy_is_low() {
    let (mut cpu, mut memory) = setup(&[0x85, 0x10]); // STA $10
    cpu.tick(&mut memory);
    cpu.tick(&mut memory);
    cpu.rdy = false; // the last cycle is a write, so it still completes
    assert_eq!(cpu.step_instruction(&mut memory), 1);
}
