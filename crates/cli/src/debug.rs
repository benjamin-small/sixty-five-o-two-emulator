//! The `debug` prompt.

use std::collections::BTreeSet;
use std::io::{self, BufRead, Write};

use emu6502_machine::cpu::disassemble;

use crate::format;
use crate::program::{parse_address, Target};
use crate::run::{is_endless_loop, step_until};

const HELP: &str = "\
Moving:
  step [count]          run one instruction, or several   (s)
  tick [count]          run one clock cycle, or several   (t)
  continue              run to a breakpoint               (c)
  jump <address>        continue from another address     (j)
  reset                 press the reset button
Looking:
  regs                  registers and flags               (r)
  mem <address> [count] memory                            (m)
  dis [address] [count] assembly                          (d)
  stack                 what is on the stack
Changing:
  set <name> <value>    a x y sp pc, or n v d i z c irq nmi rdy as 0 or 1
  poke <address> <byte> [byte...]
Breakpoints:
  break [address]       add one, or list them             (b)
  delete <address>      remove one
  help, quit

Numbers are hexadecimal, except counts. Enter repeats the last command.";

/// The most cycles `continue` runs before handing back the prompt.
const CONTINUE_LIMIT: u64 = 100_000_000;

pub struct Debugger {
    target: Target,
    breakpoints: BTreeSet<u16>,
}

/// What a command prints, or what was wrong with it.
type Reply = Result<String, String>;

impl Debugger {
    pub fn new(target: Target) -> Self {
        Self {
            target,
            breakpoints: BTreeSet::new(),
        }
    }

    /// Read commands until `quit` or the end of the input.
    pub fn run(&mut self, input: impl BufRead, out: &mut impl Write) -> io::Result<()> {
        writeln!(out, "Type help for the commands.\n{}", self.position())?;
        let mut last = String::new();
        let mut lines = input.lines();
        loop {
            write!(out, "> ")?;
            out.flush()?;
            let Some(line) = lines.next().transpose()? else {
                return writeln!(out);
            };
            if !line.trim().is_empty() {
                last = line;
            }
            let words: Vec<&str> = last.split_whitespace().collect();
            match words[..] {
                [] => {}
                ["quit" | "q" | "exit"] => return Ok(()),
                [command, ref arguments @ ..] => match self.execute(command, arguments) {
                    Ok(reply) => writeln!(out, "{reply}")?,
                    Err(problem) => writeln!(out, "{problem}")?,
                },
            }
        }
    }

    fn execute(&mut self, command: &str, arguments: &[&str]) -> Reply {
        match (command, arguments) {
            ("help" | "h" | "?", _) => Ok(HELP.into()),
            ("step" | "s", _) => {
                for _ in 0..count(arguments.first(), 1)? {
                    self.target.machine.step_instruction();
                }
                Ok(self.position())
            }
            ("tick" | "t", _) => {
                let mut lines = Vec::new();
                for _ in 0..count(arguments.first(), 1)? {
                    lines.push(format::cycle(&self.target.machine.tick()));
                }
                lines.push(format::registers(self.target.machine.cpu()));
                Ok(lines.join("\n"))
            }
            ("continue" | "c", _) => Ok(self.resume()),
            ("jump" | "j", [target]) => {
                self.target
                    .machine
                    .cpu_mut()
                    .jump_to(parse_address(target)?);
                Ok(self.position())
            }
            ("reset", _) => {
                self.target.machine.reset();
                self.target.machine.step_instruction();
                Ok(self.position())
            }

            ("regs" | "r", _) => Ok(self.position()),
            ("mem" | "m", [start, rest @ ..]) => {
                Ok(self.memory(parse_address(start)?, count(rest.first(), 64)?))
            }
            ("dis" | "d", _) => {
                let start = match arguments.first() {
                    Some(start) => parse_address(start)?,
                    None => self.target.machine.cpu().pc,
                };
                let lines: Vec<String> =
                    disassemble(start, |address| self.target.machine.peek(address))
                        .take(count(arguments.get(1), 10)?)
                        .map(|line| format::instruction(&line))
                        .collect();
                Ok(lines.join("\n"))
            }
            ("stack", _) => {
                let used = 0xFF - self.target.machine.cpu().sp as usize;
                if used == 0 {
                    return Ok("The stack is empty.".into());
                }
                Ok(self.memory(0x0100 + self.target.machine.cpu().sp as u16 + 1, used))
            }

            ("set", [name, value]) => {
                self.set(&name.to_lowercase(), value)?;
                Ok(self.position())
            }
            ("poke", [start, bytes @ ..]) if !bytes.is_empty() => {
                let start = parse_address(start)?;
                let bytes: Vec<u8> = bytes
                    .iter()
                    .map(|text| parse_byte(text))
                    .collect::<Result<_, _>>()?;
                self.target
                    .machine
                    .load(start, &bytes)
                    .map_err(|error| error.to_string())?;
                Ok(self.memory(start, bytes.len()))
            }

            ("break" | "b", []) => {
                if self.breakpoints.is_empty() {
                    return Ok("No breakpoints.".into());
                }
                let lines: Vec<String> = self
                    .breakpoints
                    .iter()
                    .map(|&address| format::instruction(&self.target.machine.disassemble(address)))
                    .collect();
                Ok(lines.join("\n"))
            }
            ("break" | "b", [address]) => {
                let address = parse_address(address)?;
                self.breakpoints.insert(address);
                Ok(format!("Will stop at ${address:04X}."))
            }
            ("delete", [address]) => {
                let address = parse_address(address)?;
                if self.breakpoints.remove(&address) {
                    Ok(format!("Will no longer stop at ${address:04X}."))
                } else {
                    Err(format!("There is no breakpoint at ${address:04X}."))
                }
            }

            ("jump" | "j" | "mem" | "m" | "set" | "poke" | "break" | "b" | "delete", _) => Err(
                format!("That is not how {command} works. Type help to see."),
            ),
            _ => Err(format!(
                "Unknown command '{command}'. Type help to see them."
            )),
        }
    }

    fn resume(&mut self) -> String {
        let end = self.target.machine.cpu().cycles + CONTINUE_LIMIT;
        let why = loop {
            let previous = self.target.machine.cpu().next_instruction();
            step_until(self.target.machine.as_mut(), end);
            let cpu = self.target.machine.cpu();
            if cpu.is_jammed() {
                break "The processor jammed. Use jump or reset to free it.";
            } else if is_endless_loop(&self.target, previous) {
                break "This instruction jumps to itself forever.";
            } else if cpu
                .next_instruction()
                .is_some_and(|pc| self.breakpoints.contains(&pc))
            {
                break "Breakpoint.";
            } else if cpu.cycles >= end {
                break "Still running after 100 million cycles. Paused.";
            }
        };
        format!("{why}\n{}", self.position())
    }

    fn set(&mut self, name: &str, value: &str) -> Result<(), String> {
        let cpu = self.target.machine.cpu_mut();
        let switch = match name {
            "a" | "x" | "y" | "sp" => {
                let register = match name {
                    "a" => &mut cpu.a,
                    "x" => &mut cpu.x,
                    "y" => &mut cpu.y,
                    _ => &mut cpu.sp,
                };
                *register = parse_byte(value)?;
                return Ok(());
            }
            "pc" => {
                cpu.jump_to(parse_address(value)?);
                return Ok(());
            }
            "n" => &mut cpu.flags.negative,
            "v" => &mut cpu.flags.overflow,
            "d" => &mut cpu.flags.decimal,
            "i" => &mut cpu.flags.interrupt_disable,
            "z" => &mut cpu.flags.zero,
            "c" => &mut cpu.flags.carry,
            "irq" => &mut cpu.irq,
            "nmi" => &mut cpu.nmi,
            "rdy" => &mut cpu.rdy,
            _ => return Err(format!("There is no register or flag called '{name}'.")),
        };
        *switch = match value {
            "0" => false,
            "1" => true,
            _ => return Err(format!("{name} can only be 0 or 1.")),
        };
        Ok(())
    }

    /// The registers, and what the processor will do next.
    fn position(&self) -> String {
        let cpu = self.target.machine.cpu();
        let registers = format::registers(cpu);
        if cpu.is_jammed() {
            return format!("{registers}\nJammed.");
        }
        if let Some(interrupt) = cpu.current.servicing {
            return format!("{registers}\nNext: service {interrupt:?} interrupt");
        }
        if cpu.next_instruction().is_none() {
            return format!(
                "{registers}\nIn the middle of {}. Next: {}",
                cpu.current.opcode.mnemonic,
                cpu.current.stage.describe()
            );
        }
        let line = self.target.machine.disassemble(cpu.pc);
        format!("{registers}\n{}", format::instruction(&line))
    }

    /// Rows of 16 bytes, with their characters.
    fn memory(&self, start: u16, count: usize) -> String {
        let bytes: Vec<u8> = (0..count.min(0x10000))
            .map(|offset| self.target.machine.peek(start.wrapping_add(offset as u16)))
            .collect();
        let rows: Vec<String> = bytes
            .chunks(16)
            .enumerate()
            .map(|(row, bytes)| {
                let address = start.wrapping_add((row * 16) as u16);
                let hex: Vec<String> = bytes.iter().map(|byte| format!("{byte:02X}")).collect();
                let text: String = bytes
                    .iter()
                    .map(|&byte| match byte {
                        0x20..=0x7E => byte as char,
                        _ => '.',
                    })
                    .collect();
                format!("{address:04X}  {:<47}  {text}", hex.join(" "))
            })
            .collect();
        rows.join("\n")
    }
}

fn parse_byte(text: &str) -> Result<u8, String> {
    parse_address(text)
        .ok()
        .and_then(|value| u8::try_from(value).ok())
        .ok_or_else(|| format!("'{text}' is not a hexadecimal byte from 00 to FF"))
}

fn count(argument: Option<&&str>, default: usize) -> Result<usize, String> {
    argument.map_or(Ok(default), |text| {
        text.parse()
            .map_err(|_| format!("'{text}' is not a count, such as 10"))
    })
}
