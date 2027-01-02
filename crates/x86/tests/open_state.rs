//! What an app can see and change between ticks, and what interrupts do. The public suite
//! runs each instruction alone, so it can't cover these.

use emu6502_x86::{Bus, Cpu, Flags, Stop, Tick};

/// A processor about to run some code at `1000:0000`, with a stack at `2000:0100`.
fn start(code: &[u8]) -> (Cpu, Vec<u8>) {
    let mut memory = vec![0; 0x100000];
    memory[0x10000..0x10000 + code.len()].copy_from_slice(code);
    let mut cpu = Cpu::new();
    cpu.jump_to(0x1000, 0);
    cpu.set_segment(2, 0x2000);
    cpu.set_sp(0x100);
    (cpu, memory)
}

/// Point an interrupt at `F000:` followed by its number.
fn set_vector(memory: &mut Vec<u8>, vector: u8) {
    memory.write_dword(vector as u32 * 4, 0xF000_0000 | vector as u32);
}

#[test]
fn a_changed_register_is_what_the_next_instruction_uses() {
    let (mut cpu, mut memory) = start(&[0x40, 0x40]); // INC AX, twice
    cpu.tick(&mut memory);
    cpu.set_ax(0x1234);
    cpu.tick(&mut memory);
    assert_eq!(cpu.ax(), 0x1235);
}

#[test]
fn half_registers_share_their_whole_one() {
    let mut cpu = Cpu::new();
    cpu.registers[3] = 0x1122_3344;
    assert_eq!((cpu.bx(), cpu.bl(), cpu.bh()), (0x3344, 0x44, 0x33));
    cpu.set_bh(0xAA);
    assert_eq!(cpu.registers[3], 0x1122_AA44);
    cpu.set_bx(0);
    assert_eq!(cpu.registers[3], 0x1122_0000);
}

#[test]
fn a_repeated_instruction_runs_one_round_a_tick() {
    let (mut cpu, mut memory) = start(&[0xF3, 0xA4]); // REP MOVSB
    cpu.set_cx(3);
    assert_eq!(cpu.tick(&mut memory), Tick::Repeats);
    assert_eq!((cpu.cx(), cpu.ip, cpu.instructions), (2, 0, 0));
    assert_eq!(cpu.tick(&mut memory), Tick::Repeats);
    assert_eq!(cpu.tick(&mut memory), Tick::Done);
    assert_eq!((cpu.cx(), cpu.ip, cpu.instructions), (0, 2, 1));
    assert_eq!(cpu.ticks, 3);
}

#[test]
fn an_interrupt_between_two_rounds_returns_to_the_next_round() {
    let (mut cpu, mut memory) = start(&[0xF3, 0xAA]); // REP STOSB
    set_vector(&mut memory, 8);
    memory[0xF0008] = 0xCF; // IRET
    cpu.set_segment(0, 0x3000);
    cpu.set_cx(2);
    cpu.set_al(7);
    cpu.tick(&mut memory);
    cpu.interrupt(&mut memory, 8).unwrap();
    assert_eq!((cpu.cs(), cpu.ip), (0xF000, 8));
    while cpu.instructions < 2 {
        cpu.tick(&mut memory);
    }
    assert_eq!(memory[0x30000..0x30003], [7, 7, 0]);
}

#[test]
fn dividing_by_zero_would_return_to_the_division() {
    let (mut cpu, mut memory) = start(&[0xF6, 0xF3]); // DIV BL
    set_vector(&mut memory, 0);
    cpu.set_ax(100);
    assert_eq!(cpu.tick(&mut memory), Tick::Interrupted(0));
    assert_eq!((cpu.cs(), cpu.ip, cpu.ax()), (0xF000, 0, 100));
    assert_eq!(memory.read_dword(0x200FA), 0x1000_0000);
}

#[test]
fn nothing_interrupts_while_the_stack_is_half_changed() {
    let (mut cpu, mut memory) = start(&[0x8E, 0xD0, 0x90]); // MOV SS,AX, NOP
    cpu.flags.set(Flags::INTERRUPTS, true);
    assert!(cpu.accepts_interrupts());
    cpu.tick(&mut memory);
    assert!(!cpu.accepts_interrupts());
    cpu.tick(&mut memory);
    assert!(cpu.accepts_interrupts());
}

#[test]
fn halting_waits_for_an_interrupt() {
    let (mut cpu, mut memory) = start(&[0xF4, 0x40]); // HLT, INC AX
    set_vector(&mut memory, 8);
    assert_eq!(cpu.tick(&mut memory), Tick::Halted);
    assert_eq!(cpu.tick(&mut memory), Tick::Halted);
    cpu.interrupt(&mut memory, 8).unwrap();
    assert!(!cpu.halted);
    assert_eq!(memory.read_word(0x200FA), 1, "returns after the HLT");
}

/// How debuggers of the time stepped, Microsoft's among them.
#[test]
fn the_trap_flag_interrupts_after_each_instruction() {
    let (mut cpu, mut memory) = start(&[0x40, 0x40]);
    set_vector(&mut memory, 1);
    cpu.flags.set(Flags::TRAP, true);
    assert_eq!(cpu.tick(&mut memory), Tick::Interrupted(1));
    assert_eq!((cpu.ax(), cpu.cs(), cpu.ip), (1, 0xF000, 1));
    assert!(!cpu.flags.has(Flags::TRAP));
    assert_eq!(memory.read_word(0x200FA), 1, "returns to the second INC");
}

#[test]
fn a_program_can_enter_protected_mode() {
    let cases: [&[u8]; 2] = [
        &[0x0F, 0x22, 0xC0], // MOV CR0,EAX
        &[0x0F, 0x01, 0xF0], // LMSW AX
    ];
    for code in cases {
        let (mut cpu, mut memory) = start(code);
        cpu.set_ax(1);
        let before = cpu.segments;
        assert_eq!(cpu.tick(&mut memory), Tick::Done);
        assert!(cpu.is_protected());
        // Nothing else changes until the program loads a segment.
        assert_eq!(cpu.segments, before);
    }
}

#[test]
fn a_fault_with_nowhere_to_go_shuts_down() {
    let (mut cpu, mut memory) = start(&[0x0F, 0xFF]);
    cpu.set_sp(1);
    assert_eq!(cpu.tick(&mut memory), Tick::Stopped(Stop::Shutdown));
}

/// How programs find out whether there is a 387: they ask for its status, and look whether
/// anything was written.
#[test]
fn a_missing_387_ignores_what_it_is_told() {
    let (mut cpu, mut memory) = start(&[0xDB, 0xE3, 0xDD, 0x3E, 0x00, 0x02]); // FNINIT, FNSTSW
    memory[0x200..0x202].copy_from_slice(&[0x5A, 0x5A]);
    cpu.tick(&mut memory);
    assert_eq!(cpu.tick(&mut memory), Tick::Done);
    assert_eq!((memory.read_word(0x200), cpu.ip), (0x5A5A, 6));
}

#[test]
fn a_program_can_move_the_table_of_interrupts() {
    let (mut cpu, mut memory) = start(&[0x0F, 0x01, 0x1E, 0x00, 0x02, 0xCD, 0x01]);
    memory[0x200..0x206].copy_from_slice(&[0xFF, 0x03, 0x00, 0x50, 0x00, 0x00]);
    memory.write_dword(0x5004, 0x1234_5678);
    cpu.tick(&mut memory);
    cpu.tick(&mut memory);
    assert_eq!((cpu.cs(), cpu.ip), (0x1234, 0x5678));
}
