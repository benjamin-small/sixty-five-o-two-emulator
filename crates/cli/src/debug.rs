//! The `debug` prompt.

use std::io::{self, BufRead, Write};

use emu6502_machine::cpu::disassemble;
use emu6502_machine::{
    Breakpoint, CallKind, Cause, Condition, Goal, History, Machine, Pause, Touch, When,
};

use crate::format;
use crate::program::{parse_address, Target};
use crate::run::is_endless_loop;

const HELP: &str = "\
Moving:
  step [count]          run one instruction, or several   (s)
  tick [count]          run one clock cycle, or several   (t)
  over                  run one instruction, or a whole routine if it calls one (o)
  out                   run until this routine returns
  until <address>       run to an address, or once around (u)
  back [count]          go back one instruction, or several
  continue              run to a breakpoint               (c)
  jump <address>        continue from another address     (j)
  reset                 press the reset button
Looking:
  regs                  registers and flags               (r)
  mem <address> [count] memory                            (m)
  dis [address] [count] assembly                          (d)
  stack                 what is on the stack
  calls                 the calls that led here, latest first
Changing:
  set <name> <value>    a x y sp pc, or n v d i z c irq nmi rdy as 0 or 1
  poke <address> <byte> [byte...]
Breakpoints:
  break                 list them                         (b)
  break <address> [read|written|changed] [if <condition>]
                        stop before the instruction there runs, or after
                        the byte there is read, written or changed
  watch <address> [if <condition>]     short for break <address> changed
  off <address>, on <address>          stop minding one, and mind it again
  delete <address>      remove one
A condition is like x = 5, c = 1 or 0200 > 7f, with =, <>, < or >.
For several addresses in a row, write the first and last: 0200-02ff.

  help, quit

Numbers are hexadecimal, except counts. Enter repeats the last command.";

/// The most cycles `continue` runs before handing back the prompt.
const CONTINUE_LIMIT: u64 = 100_000_000;

pub struct Debugger<M> {
    target: Target<M>,
    debugger: emu6502_machine::Debugger,
    history: History<M>,
}

/// Longer than any instruction, even if other hardware holds the processor up.
const MOST_FOR_ONE_INSTRUCTION: u64 = 256;

/// What a command prints, or what was wrong with it.
type Reply = Result<String, String>;

impl<M: Machine + Clone> Debugger<M> {
    /// Keeps up to `copies` moments to go back to.
    pub fn new(target: Target<M>, copies: usize) -> Self {
        let mut history = History::default();
        history.limit = copies;
        Self {
            target,
            debugger: emu6502_machine::Debugger::default(),
            history,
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
                    self.debugger.goal = Some(Goal::Instruction);
                    let pause = self.go(MOST_FOR_ONE_INSTRUCTION);
                    self.debugger.goal = None;
                    if !matches!(pause, Pause::Arrived | Pause::CycleLimit) {
                        return Ok(self.explain(pause));
                    }
                }
                Ok(self.position())
            }
            ("tick" | "t", _) => {
                let mut lines = Vec::new();
                for _ in 0..count(arguments.first(), 1)? {
                    let pause = self.go(1);
                    let recent = &self.target.machine.activity().recent;
                    lines.extend(recent.back().map(format::cycle));
                    if pause != Pause::CycleLimit {
                        lines.push(self.explain(pause));
                        return Ok(lines.join("\n"));
                    }
                }
                lines.push(format::registers(self.target.machine.cpu()));
                Ok(lines.join("\n"))
            }
            ("over" | "o", _) => {
                let goal = self.debugger.over(self.target.machine.as_ref());
                Ok(self.resume(Some(goal)))
            }
            ("out", _) => match self.debugger.out() {
                Some(goal) => Ok(self.resume(Some(goal))),
                None => Err("Nothing called this, so there is nothing to go back to.".into()),
            },
            ("until" | "u", [target]) => {
                Ok(self.resume(Some(Goal::Address(parse_address(target)?))))
            }
            ("back", _) => {
                let count = count(arguments.first(), 1)?;
                let went = self
                    .history
                    .back(&mut self.debugger, &mut self.target.machine, count);
                match went {
                    _ if went == count => Ok(self.position()),
                    0 if self.history.limit == 0 => {
                        Err("With --copies 0, nothing is kept to go back to.".into())
                    }
                    0 => Err("There is nothing further back.".into()),
                    _ => Ok(format!(
                        "Went back {went}, which is as far as it goes.\n{}",
                        self.position()
                    )),
                }
            }
            ("continue" | "c", _) => Ok(self.resume(None)),
            ("jump" | "j", [target]) => {
                self.target
                    .machine
                    .cpu_mut()
                    .jump_to(parse_address(target)?);
                self.history.changed();
                Ok(self.position())
            }
            ("reset", _) => {
                self.target.machine.reset();
                self.history.changed();
                self.debugger.goal = Some(Goal::Instruction);
                self.go(MOST_FOR_ONE_INSTRUCTION);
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

            ("calls", _) => {
                if self.debugger.calls.is_empty() {
                    return Ok("Nothing called this.".into());
                }
                let calls = self.debugger.calls.iter().rev();
                let lines: Vec<String> = calls
                    .map(|call| {
                        let what = match call.kind {
                            CallKind::Subroutine | CallKind::Brk => "",
                            CallKind::Irq => "  interrupted (IRQ)",
                            CallKind::Nmi => "  interrupted (NMI)",
                        };
                        format!("{}{what}", self.instruction(call.from))
                    })
                    .collect();
                Ok(lines.join("\n"))
            }

            ("set", [name, value]) => {
                self.set(&name.to_lowercase(), value)?;
                self.history.changed();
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
                self.history.changed();
                Ok(self.memory(start, bytes.len()))
            }

            ("break" | "b", []) => {
                if self.debugger.breakpoints.is_empty() {
                    return Ok("No breakpoints.".into());
                }
                let breakpoints = self.debugger.breakpoints.iter();
                let lines: Vec<String> = breakpoints.map(|it| self.describe(it)).collect();
                Ok(lines.join("\n"))
            }
            ("break" | "b", [address, rest @ ..]) => {
                let (when, rest) = match rest {
                    ["read", rest @ ..] => (When::Read, rest),
                    ["written", rest @ ..] => (When::Written, rest),
                    ["changed", rest @ ..] => (When::Changed, rest),
                    _ => (When::Run, rest),
                };
                self.add_breakpoint(address, when, rest)
            }
            ("watch", [address, rest @ ..]) => self.add_breakpoint(address, When::Changed, rest),
            ("on" | "off", [address]) => {
                let (first, last) = parse_range(address)?;
                let on = command == "on";
                let mut found = false;
                for it in &mut self.debugger.breakpoints {
                    if (it.first, it.last) == (first, last) {
                        it.enabled = on;
                        found = true;
                    }
                }
                if !found {
                    return Err(no_breakpoint(first, last));
                }
                let will = if on { "Will" } else { "Will no longer" };
                let again = if on { "again" } else { "until you turn it on" };
                Ok(format!("{will} stop at {} {again}.", range(first, last)))
            }
            ("delete", [address]) => {
                let (first, last) = parse_range(address)?;
                let before = self.debugger.breakpoints.len();
                self.debugger
                    .breakpoints
                    .retain(|it| (it.first, it.last) != (first, last));
                if self.debugger.breakpoints.len() == before {
                    return Err(no_breakpoint(first, last));
                }
                Ok(format!("Will no longer stop at {}.", range(first, last)))
            }

            (
                "until" | "u" | "jump" | "j" | "mem" | "m" | "set" | "poke" | "watch" | "on"
                | "off" | "delete",
                _,
            ) => Err(format!(
                "That is not how {command} works. Type help to see."
            )),
            _ => Err(format!(
                "Unknown command '{command}'. Type help to see them."
            )),
        }
    }

    fn add_breakpoint(&mut self, address: &str, when: When, rest: &[&str]) -> Reply {
        let (first, last) = parse_range(address)?;
        let condition = match rest {
            [] => None,
            ["if", words @ ..] => {
                let condition = Condition::parse(&words.join(" "), |_| None);
                Some(condition.map_err(|error| capitalized(&error.to_string()))?)
            }
            [word, ..] => {
                return Err(format!(
                    "'{word}' should be read, written, changed or if. Type help to see."
                ))
            }
        };
        self.debugger.add(Breakpoint {
            last,
            condition,
            ..Breakpoint::new(first, when)
        });
        let place = range(first, last);
        let when = match when {
            When::Run => format!("at {place}"),
            When::Read => format!("when {place} is read"),
            When::Written => format!("when {place} is written"),
            When::Changed => format!("when {place} changes"),
        };
        let condition = condition.map_or(String::new(), |it| format!(" if {it}"));
        Ok(format!("Will stop {when}{condition}."))
    }

    fn go(&mut self, cycles: u64) -> Pause {
        self.history
            .run(&mut self.debugger, &mut self.target.machine, cycles)
            .1
    }

    /// Run to a goal or a breakpoint, but not for ever.
    fn resume(&mut self, goal: Option<Goal>) -> String {
        self.debugger.goal = goal;
        let end = self.target.machine.cpu().cycles + CONTINUE_LIMIT;
        let mut previous = self.target.machine.cpu().next_instruction();
        let why = loop {
            // Without interrupts, look out for a loop that nothing can end.
            let left = end.saturating_sub(self.target.machine.cpu().cycles);
            let pause = self.go(if self.target.interrupts { left } else { 1 });
            if pause != Pause::CycleLimit {
                return self.explain(pause);
            }
            let cpu = self.target.machine.cpu();
            if cpu.cycles >= end {
                break "Still running after 100 million cycles. Paused.";
            }
            if cpu.next_instruction().is_some() {
                if is_endless_loop(&self.target, previous) {
                    break "This instruction jumps to itself forever.";
                }
                previous = cpu.next_instruction();
            }
        };
        self.debugger.goal = None;
        format!("{why}\n{}", self.position())
    }

    /// Why it stopped, and where.
    fn explain(&self, pause: Pause) -> String {
        let why = match pause {
            Pause::Arrived | Pause::CycleLimit => return self.position(),
            Pause::Jammed => "The processor jammed. Use jump or reset to free it.".into(),
            Pause::Reached { .. } => "Breakpoint.".into(),
            Pause::Touched {
                breakpoint,
                touch: Touch { address, from, to },
                by,
            } => {
                let what = match self.debugger.breakpoints[breakpoint].when {
                    When::Read => format!("${address:04X} was read as {to:02X}"),
                    When::Written => format!("${address:04X} was written with {to:02X}"),
                    _ => format!("${address:04X} changed from {from:02X} to {to:02X}"),
                };
                match by {
                    Cause::Instruction(by) => {
                        format!("Breakpoint: {what} by\n{}", self.instruction(by))
                    }
                    Cause::Interrupt => format!("Breakpoint: {what} by an interrupt starting."),
                    Cause::Hardware => {
                        format!("Breakpoint: {what} by itself, not by an instruction.")
                    }
                }
            }
        };
        format!("{why}\n{}", self.position())
    }

    fn instruction(&self, address: u16) -> String {
        format::instruction(&self.target.machine.disassemble(address))
    }

    /// One line of the list of breakpoints.
    fn describe(&self, it: &Breakpoint) -> String {
        let place = range(it.first, it.last);
        let mut text = match it.when {
            When::Run if it.first == it.last => self.instruction(it.first),
            When::Run => format!("{place} when it runs"),
            When::Read => format!("{place} when it is read"),
            When::Written => format!("{place} when it is written"),
            When::Changed => format!("{place} when it changes"),
        };
        if let Some(condition) = it.condition {
            text += &format!("  if {condition}");
        }
        if !it.enabled {
            text += "  (off)";
        }
        text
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

/// One address, or the first and last with a `-` between them.
fn parse_range(text: &str) -> Result<(u16, u16), String> {
    let Some((first, last)) = text.split_once('-') else {
        let address = parse_address(text)?;
        return Ok((address, address));
    };
    let (first, last) = (parse_address(first)?, parse_address(last)?);
    if first > last {
        return Err(format!("{text} ends before it starts."));
    }
    Ok((first, last))
}

fn range(first: u16, last: u16) -> String {
    if first == last {
        format!("${first:04X}")
    } else {
        format!("${first:04X}-${last:04X}")
    }
}

fn no_breakpoint(first: u16, last: u16) -> String {
    format!("There is no breakpoint at {}.", range(first, last))
}

fn capitalized(text: &str) -> String {
    let mut letters = text.chars();
    let first = letters.next().map(|letter| letter.to_ascii_uppercase());
    first.into_iter().chain(letters).chain(['.']).collect()
}
