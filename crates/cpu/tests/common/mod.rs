//! Runs cases from the SingleStepTests suite: one instruction each, checked
//! against the real chip's registers, memory and every bus cycle.

use emu6502_cpu::{Cpu, Flags};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct Case {
    name: String,
    initial: State,
    #[serde(rename = "final")]
    expected: State,
    cycles: Vec<(u16, u8, Direction)>,
}

#[derive(Deserialize)]
struct State {
    pc: u16,
    s: u8,
    a: u8,
    x: u8,
    y: u8,
    p: u8,
    ram: Vec<(u16, u8)>,
}

#[derive(Deserialize, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
enum Direction {
    Read,
    Write,
}

/// Run one case in `memory`, which is reused between cases because each one
/// sets up every address it touches.
pub fn check(case: &Case, memory: &mut [u8], has_decimal: bool) -> Result<(), String> {
    let start = &case.initial;
    for &(address, value) in &start.ram {
        memory[address as usize] = value;
    }
    let mut cpu = Cpu::new();
    cpu.has_decimal = has_decimal;
    cpu.jump_to(start.pc);
    (cpu.a, cpu.x, cpu.y, cpu.sp) = (start.a, start.x, start.y, start.s);
    cpu.flags = Flags::from_byte(start.p);

    for (number, (address, value, direction)) in case.cycles.iter().enumerate() {
        let promised = cpu.next_access();
        let done = cpu.tick(memory);
        if (promised.address, promised.write.is_some()) != (done.address, done.is_write) {
            return Err(format!("{}: cycle {number} broke next_access", case.name));
        }
        let expected = (*address, *value, *direction == Direction::Write);
        let actual = (done.address, done.value, done.is_write);
        if actual != expected {
            return Err(format!(
                "{}: cycle {number} (address, value, write): expected {expected:x?}, got {actual:x?}",
                case.name
            ));
        }
    }

    let end = &case.expected;
    let expected = (end.pc, end.s, end.a, end.x, end.y, end.p & 0xCF);
    let p = cpu.flags.to_byte() & 0xCF;
    let actual = (cpu.pc, cpu.sp, cpu.a, cpu.x, cpu.y, p);
    if actual != expected {
        return Err(format!(
            "{}: (pc, sp, a, x, y, p): expected {expected:x?}, got {actual:x?}",
            case.name
        ));
    }
    if !cpu.is_between_instructions() && !cpu.is_jammed() {
        return Err(format!("{}: instruction did not finish", case.name));
    }
    for &(address, value) in &end.ram {
        if memory[address as usize] != value {
            return Err(format!("{}: wrong memory at ${address:04X}", case.name));
        }
    }
    Ok(())
}
