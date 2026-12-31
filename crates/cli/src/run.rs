//! `run`, `trace` and `disasm`.

use std::io::{self, Write};

use emu6502_machine::cpu::{disassemble, Mnemonic, Mode};
use emu6502_machine::Machine;
use serde_json::json;

use crate::format;
use crate::program::{Listed, Target};
use crate::Limits;

/// How long a program may run unless someone says otherwise.
const MOST_CYCLES: u64 = 100_000_000;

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

/// Run to the end of the current instruction, or until the processor's cycle
/// counter reaches `end`, even if that is partway through.
pub fn step_until(machine: &mut dyn Machine, end: u64) {
    while machine.cpu().cycles < end {
        let done = machine.tick();
        let cpu = machine.cpu();
        if cpu.is_jammed() || (cpu.is_between_instructions() && !done.stalled) {
            return;
        }
    }
}

/// Whether the instruction that just ran from `previous` jumped to itself and
/// will do so forever. Reaching the same address twice isn't enough: an RTS
/// can return to itself and go somewhere else the next time.
pub fn is_endless_loop<M: Machine + ?Sized>(target: &Target<M>, previous: Option<u16>) -> bool {
    let machine = &target.machine;
    machine.cpu().next_instruction().is_some_and(|pc| {
        let opcode = machine.disassemble(pc).opcode;
        previous == Some(pc)
            && !target.interrupts
            && (opcode.mnemonic == Mnemonic::JMP || opcode.mode == Mode::Relative)
    })
}

/// Decides when a program is finished. Ask it before each instruction.
struct Watcher<'a> {
    limits: &'a Limits,
    until: Option<u16>,
    /// The cycle count to stop at.
    end: u64,
    previous: Option<u16>,
}

impl<'a> Watcher<'a> {
    fn new(target: &Target, limits: &'a Limits) -> io::Result<Self> {
        let until = limits.until().map_err(io::Error::other)?;
        Ok(Self {
            limits,
            until,
            end: target
                .machine
                .cpu()
                .cycles
                .saturating_add(limits.max_cycles.unwrap_or(MOST_CYCLES)),
            previous: None,
        })
    }

    fn check(&mut self, target: &Target) -> Option<Reason> {
        let machine = &target.machine;
        if machine.cpu().is_jammed() {
            return Some(Reason::Jammed);
        }
        if let Some(pc) = machine.cpu().next_instruction() {
            let is_brk = machine.disassemble(pc).opcode.mnemonic == Mnemonic::BRK;
            if self.until == Some(pc) {
                return Some(Reason::Address);
            } else if is_brk && !self.limits.run_brk {
                return Some(Reason::Brk);
            } else if is_endless_loop(target, self.previous) {
                return Some(Reason::EndlessLoop);
            }
            self.previous = Some(pc);
        }
        (machine.cpu().cycles >= self.end).then_some(Reason::CycleLimit)
    }
}

pub fn run(
    target: &mut Target,
    limits: &Limits,
    json: bool,
    out: &mut impl Write,
) -> io::Result<()> {
    let mut watcher = Watcher::new(target, limits)?;
    let reason = loop {
        if let Some(reason) = watcher.check(target) {
            break reason;
        }
        step_until(target.machine.as_mut(), watcher.end);
    };

    let cpu = target.machine.cpu();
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
    target: &mut Target,
    limits: &Limits,
    by_cycle: bool,
    json: bool,
    out: &mut impl Write,
) -> io::Result<()> {
    let mut watcher = Watcher::new(target, limits)?;
    while watcher.check(target).is_none() {
        let machine = target.machine.as_mut();
        if by_cycle {
            let cycle = machine.tick();
            if json {
                let mut entry = format::cycle_json(&cycle);
                if let Some(video) = machine.last_cycle() {
                    entry["video_chip"] = video;
                }
                writeln!(out, "{entry}")?;
            } else {
                writeln!(out, "{}", format::cycle(&cycle))?;
            }
            continue;
        }
        let Some(pc) = machine.cpu().next_instruction() else {
            // An interrupt goes first, and the instruction here runs later.
            step_until(machine, watcher.end);
            continue;
        };
        let line = machine.disassemble(pc);
        let bank = machine.bank_at(pc);
        if json {
            let mut entry = format::instruction_json(bank, &line);
            entry["cycle"] = machine.cpu().cycles.into();
            entry["registers"] = format::registers_json(machine.cpu());
            writeln!(out, "{entry}")?;
        } else {
            let registers = format::registers(machine.cpu());
            let instruction = format::instruction(bank, &line);
            writeln!(out, "{instruction:<32}{registers}")?;
        }
        step_until(machine, watcher.end);
    }
    Ok(())
}

pub fn disasm(listed: &Listed, json: bool, out: &mut impl Write) -> io::Result<()> {
    let machine = &listed.machine;
    let mut remaining = listed.len;
    for line in disassemble(listed.address, |address| machine.peek(address)) {
        if remaining == 0 {
            break;
        }
        let len = line.opcode.len() as usize;
        if len > remaining {
            // The file ends partway through, so what follows isn't part of it.
            let bytes: Vec<u8> = line.bytes().take(remaining).collect();
            if json {
                writeln!(out, "{}", format::data_json(line.address, &bytes))?;
            } else {
                writeln!(out, "{}", format::data(line.address, &bytes))?;
            }
            break;
        }
        remaining -= len;
        let bank = machine.bank_at(line.address);
        if json {
            writeln!(out, "{}", format::instruction_json(bank, &line))?;
        } else {
            writeln!(out, "{}", format::instruction(bank, &line))?;
        }
    }
    Ok(())
}
