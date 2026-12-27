//! Reset, NMI, IRQ, BRK and RDY, cycle by cycle. The public suites don't cover
//! these, so the expected sequences come from published descriptions of the
//! chip (the MOS hardware manual, visual6502 and the NESdev wiki).

use emu6502_cpu::{BusCycle, Cpu, Flags, Interrupt};

const PROGRAM: u16 = 0x0600;
const NMI_HANDLER: u16 = 0x8000;
const IRQ_HANDLER: u16 = 0x9000;

const NOP: u8 = 0xEA;
const CLI: u8 = 0x58;
const SEI: u8 = 0x78;
const BRK: u8 = 0x00;
const RTI: u8 = 0x40;

/// A processor about to run `program`, with handlers full of NOPs and
/// maskable interrupts allowed.
fn setup(program: &[u8]) -> (Cpu, Vec<u8>) {
    let mut memory = vec![NOP; 0x10000];
    memory[PROGRAM as usize..][..program.len()].copy_from_slice(program);
    memory[0xFFFA..].copy_from_slice(&[0x00, 0x80, 0x00, 0x06, 0x00, 0x90]);
    let mut cpu = Cpu::new();
    cpu.jump_to(PROGRAM);
    cpu.sp = 0xFF;
    (cpu, memory)
}

fn ticks(cpu: &mut Cpu, memory: &mut Vec<u8>, count: usize) -> Vec<BusCycle> {
    (0..count).map(|_| cpu.tick(memory)).collect()
}

fn accesses(cycles: &[BusCycle]) -> Vec<(u16, bool)> {
    cycles.iter().map(|c| (c.address, c.is_write)).collect()
}

/// Step instructions until a handler is entered. Returns how many program
/// instructions ran first.
fn instructions_before_handler(cpu: &mut Cpu, memory: &mut Vec<u8>, handler: u16) -> usize {
    for count in 0..10 {
        if cpu.current.servicing.is_some() {
            cpu.step_instruction(memory);
            assert_eq!(cpu.pc, handler);
            return count;
        }
        cpu.step_instruction(memory);
    }
    panic!("handler never entered");
}

#[test]
fn reset_takes_7_cycles_and_only_reads() {
    let (_, mut memory) = setup(&[]);
    let mut cpu = Cpu::new();
    let cycles = ticks(&mut cpu, &mut memory, 7);

    assert!(cycles.iter().all(|c| !c.is_write && !c.is_opcode_fetch));
    let addresses: Vec<u16> = cycles.iter().map(|c| c.address).collect();
    assert_eq!(addresses[2..], [0x0100, 0x01FF, 0x01FE, 0xFFFC, 0xFFFD]);
    assert_eq!(cpu.next_instruction(), Some(PROGRAM));
    assert_eq!(cpu.sp, 0xFD);
    assert!(cpu.flags.interrupt_disable);
}

#[test]
fn irq_takes_7_cycles_and_pushes_flags_with_b_clear() {
    let (mut cpu, mut memory) = setup(&[NOP]);
    cpu.irq = true;
    cpu.step_instruction(&mut memory);
    assert_eq!(cpu.current.servicing, Some(Interrupt::Irq));
    assert_eq!(cpu.next_instruction(), None);

    let cycles = ticks(&mut cpu, &mut memory, 7);
    assert_eq!(
        accesses(&cycles),
        [
            (0x0601, false),
            (0x0601, false),
            (0x01FF, true),
            (0x01FE, true),
            (0x01FD, true),
            (0xFFFE, false),
            (0xFFFF, false),
        ]
    );
    assert_eq!(memory[0x01FD..=0x01FF], [0x20, 0x01, 0x06]);
    assert_eq!(cpu.next_instruction(), Some(IRQ_HANDLER));
    assert!(cpu.flags.interrupt_disable);
}

#[test]
fn irq_waits_while_the_disable_flag_is_set() {
    let (mut cpu, mut memory) = setup(&[]);
    cpu.irq = true;
    cpu.flags.interrupt_disable = true;
    for _ in 0..5 {
        cpu.step_instruction(&mut memory);
    }
    assert_eq!(cpu.pc, PROGRAM + 5);
}

#[test]
fn one_more_instruction_runs_after_cli() {
    let (mut cpu, mut memory) = setup(&[CLI, NOP, NOP]);
    cpu.irq = true;
    cpu.flags.interrupt_disable = true;
    assert_eq!(
        instructions_before_handler(&mut cpu, &mut memory, IRQ_HANDLER),
        2
    );
}

#[test]
fn an_irq_still_gets_in_after_sei() {
    let (mut cpu, mut memory) = setup(&[SEI, NOP]);
    cpu.irq = true;
    assert_eq!(
        instructions_before_handler(&mut cpu, &mut memory, IRQ_HANDLER),
        1
    );
    assert!(Flags::from_byte(memory[0x01FD]).interrupt_disable);
}

#[test]
fn rti_restores_the_disable_flag_with_no_delay() {
    let (mut cpu, mut memory) = setup(&[RTI]);
    // Flags with I clear, then the return address $0700.
    memory[0x01FD..=0x01FF].copy_from_slice(&[0x20, 0x00, 0x07]);
    cpu.sp = 0xFC;
    cpu.irq = true;
    cpu.flags.interrupt_disable = true;
    assert_eq!(
        instructions_before_handler(&mut cpu, &mut memory, IRQ_HANDLER),
        1
    );
    assert_eq!(memory[0x01FE..=0x01FF], [0x00, 0x07]);
}

#[test]
fn an_irq_that_arrives_in_the_last_cycle_waits_one_instruction() {
    for (arrives_before_cycle, instructions) in [(1, 1), (2, 2)] {
        let (mut cpu, mut memory) = setup(&[NOP, NOP, NOP]);
        ticks(&mut cpu, &mut memory, arrives_before_cycle - 1);
        cpu.irq = true;
        cpu.step_instruction(&mut memory);
        let ran = 1 + instructions_before_handler(&mut cpu, &mut memory, IRQ_HANDLER);
        assert_eq!(ran, instructions, "before cycle {arrives_before_cycle}");
    }
}

#[test]
fn a_taken_branch_checks_for_interrupts_early() {
    // BCC +0 and BCC +127 from near the end of a page. Taking the branch costs
    // 3 cycles, or 4 if it changes page.
    let same_page = (PROGRAM, 0x00);
    let new_page = (PROGRAM + 0xF0, 0x7F);
    // (branch, IRQ arrives before this cycle, instructions run before it is serviced)
    for ((start, distance), arrives, instructions) in [
        (same_page, 1, 1),
        (same_page, 2, 2), // any other 3-cycle instruction would give 1
        (new_page, 1, 1),
        (new_page, 3, 1),
        (new_page, 4, 2),
    ] {
        let (mut cpu, mut memory) = setup(&[]);
        memory[start as usize..][..2].copy_from_slice(&[0x90, distance]);
        cpu.jump_to(start);
        ticks(&mut cpu, &mut memory, arrives - 1);
        cpu.irq = true;
        cpu.step_instruction(&mut memory);
        let ran = 1 + instructions_before_handler(&mut cpu, &mut memory, IRQ_HANDLER);
        assert_eq!(ran, instructions, "{start:04X}, before cycle {arrives}");
    }
}

#[test]
fn nmi_triggers_once_each_time_its_line_becomes_active() {
    let (mut cpu, mut memory) = setup(&[]);
    cpu.flags.interrupt_disable = true; // NMI ignores this
    cpu.nmi = true;
    assert_eq!(
        instructions_before_handler(&mut cpu, &mut memory, NMI_HANDLER),
        1
    );
    for _ in 0..5 {
        cpu.step_instruction(&mut memory);
    }
    assert_eq!(
        cpu.pc,
        NMI_HANDLER + 5,
        "a held line does not trigger again"
    );

    cpu.nmi = false;
    cpu.step_instruction(&mut memory);
    cpu.nmi = true;
    assert_eq!(
        instructions_before_handler(&mut cpu, &mut memory, NMI_HANDLER),
        1
    );
}

#[test]
fn a_short_nmi_pulse_is_remembered() {
    let (mut cpu, mut memory) = setup(&[]);
    cpu.nmi = true;
    cpu.tick(&mut memory);
    cpu.nmi = false;
    cpu.tick(&mut memory);
    assert_eq!(cpu.current.servicing, Some(Interrupt::Nmi));
}

#[test]
fn brk_skips_a_byte_and_pushes_flags_with_b_set() {
    let (mut cpu, mut memory) = setup(&[BRK]);
    assert_eq!(cpu.step_instruction(&mut memory), 7);
    assert_eq!(cpu.pc, IRQ_HANDLER);
    assert_eq!(memory[0x01FD..=0x01FF], [0x30, 0x02, 0x06]);
}

#[test]
fn an_nmi_in_the_first_4_cycles_takes_over_a_brk() {
    for arrives_before_cycle in 1..=7 {
        let (mut cpu, mut memory) = setup(&[BRK]);
        ticks(&mut cpu, &mut memory, arrives_before_cycle - 1);
        cpu.nmi = true;
        cpu.step_instruction(&mut memory);
        assert_eq!(memory[0x01FD], 0x30, "B is still set");
        if arrives_before_cycle <= 4 {
            assert_eq!(cpu.next_instruction(), Some(NMI_HANDLER));
            cpu.step_instruction(&mut memory);
            assert_eq!(cpu.next_instruction(), Some(NMI_HANDLER + 1), "only once");
        } else {
            // Too late: BRK's handler runs one instruction, then the NMI.
            assert_eq!(cpu.next_instruction(), Some(IRQ_HANDLER));
            cpu.step_instruction(&mut memory);
            assert_eq!(cpu.current.servicing, Some(Interrupt::Nmi));
        }
    }
}

#[test]
fn an_nmi_can_take_over_an_irq() {
    let (mut cpu, mut memory) = setup(&[NOP]);
    cpu.irq = true;
    cpu.step_instruction(&mut memory);
    ticks(&mut cpu, &mut memory, 2);
    cpu.nmi = true;
    cpu.step_instruction(&mut memory);
    assert_eq!(cpu.next_instruction(), Some(NMI_HANDLER));
    assert_eq!(memory[0x01FD], 0x20, "B is clear");
}

#[test]
fn rdy_repeats_a_read_until_it_is_released() {
    let (mut cpu, mut memory) = setup(&[0xA9, 0x05]); // LDA #$05
    cpu.rdy = false;
    let waiting = ticks(&mut cpu, &mut memory, 3);
    assert!(waiting
        .iter()
        .all(|c| c.stalled && c.address == PROGRAM && !c.is_opcode_fetch));
    cpu.rdy = true;
    assert_eq!(cpu.step_instruction(&mut memory), 2);
    assert_eq!((cpu.a, cpu.cycles), (5, 5));
}

#[test]
fn rdy_does_not_hold_up_writes() {
    let (mut cpu, mut memory) = setup(&[0xE6, 0x10, NOP]); // INC $10
    ticks(&mut cpu, &mut memory, 3);
    cpu.rdy = false;
    let cycles = ticks(&mut cpu, &mut memory, 4);
    let stalled: Vec<bool> = cycles.iter().map(|c| c.stalled).collect();
    assert_eq!(stalled, [false, false, true, true]);
    assert_eq!(memory[0x10], NOP + 1);
}
