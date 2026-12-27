//! `run`, `trace` and `disasm`.

use std::io::{self, Write};

use emu6502_machine::cpu::{disassemble, Mnemonic};
use emu6502_machine::{FlatMachine, Machine};
use serde_json::json;

use crate::format;
use crate::program::Loaded;
use crate::Limits;

/// Why a program stopped.
#[derive(Clone, Copy, PartialEq)]
pub enum Reason {
    Brk,
    Jammed,
    EndlessLoop,
    Address,
    CycleLimit,
}

impl Reason {
    /// The name used in JSON.
    fn name(self) -> &'static str {
        match self {
            Reason::Brk => "brk",
            Reason::Jammed => "jammed",
            Reason::EndlessLoop => "endless_loop",
            Reason::Address => "address",
            Reason::CycleLimit => "cycle_limit",
        }
    }

    fn describe(self) -> &'static str {
        match self {
            Reason::Brk => "reached BRK",
            Reason::Jammed => "the processor jammed",
            Reason::EndlessLoop => "an instruction jumps to itself forever",
            Reason::Address => "reached the address you chose",
            Reason::CycleLimit => "reached the cycle limit",
        }
    }
}

/// Decides when a program is finished. Ask it before each instruction.
struct Watcher<'a> {
    limits: &'a Limits,
    first_cycle: u64,
    previous: Option<u16>,
}

impl<'a> Watcher<'a> {
    fn new(machine: &FlatMachine, limits: &'a Limits) -> Self {
        Self {
            limits,
            first_cycle: machine.cpu.cycles,
            previous: None,
        }
    }

    fn check(&mut self, machine: &FlatMachine) -> Option<Reason> {
        if machine.cpu.is_jammed() {
            return Some(Reason::Jammed);
        }
        if let Some(pc) = machine.cpu.next_instruction() {
            let is_brk = machine.disassemble(pc).opcode.mnemonic == Mnemonic::BRK;
            if self.limits.until == Some(pc) {
                return Some(Reason::Address);
            } else if is_brk && !self.limits.run_brk {
                return Some(Reason::Brk);
            } else if self.previous.replace(pc) == Some(pc) {
                return Some(Reason::EndlessLoop);
            }
        }
        (machine.cpu.cycles - self.first_cycle >= self.limits.max_cycles)
            .then_some(Reason::CycleLimit)
    }
}

pub fn run(
    machine: &mut FlatMachine,
    limits: &Limits,
    json: bool,
    out: &mut impl Write,
) -> io::Result<()> {
    let mut watcher = Watcher::new(machine, limits);
    let reason = loop {
        if let Some(reason) = watcher.check(machine) {
            break reason;
        }
        machine.step_instruction();
    };

    let cpu = &machine.cpu;
    if json {
        let result = json!({
            "stop": reason.name(),
            "cycles": cpu.cycles,
            "registers": format::registers_json(cpu),
        });
        writeln!(out, "{result}")
    } else {
        writeln!(
            out,
            "Stopped at ${:04X} after {} cycles: {}.",
            cpu.pc,
            cpu.cycles,
            reason.describe()
        )?;
        writeln!(out, "{}", format::registers(cpu))
    }
}

pub fn trace(
    machine: &mut FlatMachine,
    limits: &Limits,
    by_cycle: bool,
    json: bool,
    out: &mut impl Write,
) -> io::Result<()> {
    let mut watcher = Watcher::new(machine, limits);
    while watcher.check(machine).is_none() {
        if by_cycle {
            let cycle = machine.tick();
            if json {
                writeln!(out, "{}", format::cycle_json(&cycle))?;
            } else {
                writeln!(out, "{}", format::cycle(&cycle))?;
            }
            continue;
        }
        let line = machine.disassemble(machine.cpu.pc);
        if json {
            let mut entry = format::instruction_json(&line);
            entry["cycle"] = machine.cpu.cycles.into();
            entry["registers"] = format::registers_json(&machine.cpu);
            writeln!(out, "{entry}")?;
        } else {
            let registers = format::registers(&machine.cpu);
            writeln!(out, "{:<32}{registers}", format::instruction(&line))?;
        }
        machine.step_instruction();
    }
    Ok(())
}

pub fn disasm(loaded: &Loaded, json: bool, out: &mut impl Write) -> io::Result<()> {
    let machine = &loaded.machine;
    let mut remaining = loaded.len;
    for line in disassemble(loaded.address, |address| machine.peek(address)) {
        if remaining == 0 {
            break;
        }
        remaining = remaining.saturating_sub(line.opcode.len() as usize);
        if json {
            writeln!(out, "{}", format::instruction_json(&line))?;
        } else {
            writeln!(out, "{}", format::instruction(&line))?;
        }
    }
    Ok(())
}
