//! The `debug` prompt.

use std::cell::Cell;
use std::io::{self, BufRead, Write};

use emu6502_facts::{now, Entry, Facts};
use emu6502_machine::cpu::{disassemble, BusCycle, Instruction, Stage};
use emu6502_machine::{
    Breakpoint, ByteKind, CallKind, Cause, Condition, Goal, History, NoteKind, Notes, Pause, Touch,
    Use, UseKind, Way, WayKind, When, LONGEST_STEP,
};

use crate::cartridge::Banks;
use crate::explain;
use crate::format;
use crate::program::{parse_address, Target};
use crate::run::is_endless_loop;
use crate::video::Video;
use crate::voices::Voices;

const HELP: &str = "\
Moving:
  step [count]          run one instruction, or several   (s)
  tick [count]          run one clock cycle, or several   (t)
  frame [count]         run until the picture is finished, or several
  over                  run one instruction, or a whole routine if it calls one (o)
  out                   run until this routine returns
  until <address>       run to an address, or once around (u)
  back [count]          go back one instruction, or several
  continue              run to a breakpoint               (c)
  jump <address>        continue from another address     (j)
  reset                 press the reset button
Looking:
  regs                  registers and flags               (r)
  next                  what the next instruction will do (n)
  explain [name]        what an instruction, flag, register or word means, what
                        is at an address, or the next instruction
  mem <address> [count] memory                            (m)
  dis [address] [count] assembly                          (d)
  source [address] [count]
                        the source, for programs that come with this project
  uses <address>        the instructions that name an address
  blocks [address]      how the routine there branches, a block at a time
  stack                 what is on the stack
  calls                 the calls that led here, latest first
  banks                 what a cartridge shows, and its latest switches
  line                  what the C64's video chip does on each cycle of a line
  sprites               each sprite in the C64's picture, and where
  voices                what each voice plays, and the latest writes to the sound chip
Changing:
  set <name> <value>    a x y sp pc, or n v d i z c irq nmi rdy as 0 or 1
  poke <address> <byte> [byte...]
Names and comments:
  name <address> <name>, note <address> <text>
                        name an address, or write a comment beside it. A name
                        then works wherever an address does
  name <address>, note <address>       take it away
  name, note            list them, as lines for a file that --names reads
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
For one bank of a cartridge, write its number first: 3:8123.

  help, quit

Numbers are hexadecimal, except counts. Enter repeats the last command.";

/// How many blocks of a routine to print.
const MOST_BLOCKS: usize = 100;

const NOT_A_C64: &str = "This is about the C64's video chip. Add --machine c64.";

/// `2A, which is 42 in decimal`, if that isn't clear without.
fn decimal(value: u8) -> String {
    match value {
        0..=9 => format!("{value:02X}"),
        _ => format!("{value:02X}, which is {value} in decimal"),
    }
}

/// The most cycles `continue` runs before handing back the prompt.
const CONTINUE_LIMIT: u64 = 100_000_000;

pub struct Debugger<M> {
    target: Target<M>,
    debugger: emu6502_machine::Debugger,
    history: History<M>,
    /// What people called things, and wrote about them.
    notes: Notes,
    /// Where the program starts.
    start: u16,
}

/// What a command prints, or what was wrong with it.
type Reply = Result<String, String>;

impl<M: Video + Clone + Banks + Voices> Debugger<M> {
    /// Keeps up to `copies` moments to go back to.
    pub fn new(target: Target<M>, copies: usize, notes: Notes) -> Self {
        let mut history = History::default();
        history.limit = copies;
        Self {
            start: target.machine.cpu().pc,
            target,
            debugger: emu6502_machine::Debugger::default(),
            history,
            notes,
        }
    }

    /// Work out what is code, going by what is known about the banks that show now.
    fn find_code(&mut self) {
        let machine = self.target.machine.as_ref();
        let shows = |bank: Option<u16>, address| bank.is_none() || bank == machine.bank_at(address);
        let code = &mut self.debugger.code;
        code.known = vec![self.start];
        code.known_places.clear();
        code.known_data.clear();
        let ours = self.target.ours.iter().flat_map(|it| it.names());
        for name in ours.filter(|it| shows(it.bank, it.address)) {
            match name.size {
                None => code.known.push(name.address),
                Some(_) => code.known_data.push(name.address),
            }
        }
        let notes = self.notes.all.iter();
        for note in notes.filter(|it| shows(it.bank, it.address)) {
            match note.kind {
                NoteKind::Code => code.known_places.push(note.address),
                NoteKind::Bytes(_) => code.known_data.push(note.address),
                NoteKind::Unknown => {}
            }
        }
        code.find(machine);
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
                    let pause = self.go(LONGEST_STEP.into());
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
            ("frame", _) => {
                for _ in 0..count(arguments.first(), 1)? {
                    let Some(screen) = self.target.machine.screen() else {
                        return Err("This machine has no picture.".into());
                    };
                    self.debugger.goal = Some(Goal::Frame(screen.frame));
                    let pause = self.go(CONTINUE_LIMIT);
                    if pause != Pause::Arrived {
                        return Ok(self.explain(pause));
                    }
                }
                Ok(self.position())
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
                Ok(self.resume(Some(Goal::Address(self.address(target)?))))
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
                let address = self.address(target)?;
                self.target.machine.cpu_mut().jump_to(address);
                self.history.changed();
                Ok(self.position())
            }
            ("reset", _) => {
                self.target.machine.reset();
                self.history.changed();
                self.debugger.goal = Some(Goal::Instruction);
                self.go(LONGEST_STEP.into());
                Ok(self.position())
            }

            ("regs" | "r", _) => Ok(self.position()),
            ("next" | "n", _) => Ok(self.next()),
            ("explain", _) => self.what_is(&arguments.join(" ")),
            ("mem" | "m", [start, rest @ ..]) => {
                Ok(self.memory(self.address(start)?, count(rest.first(), 64)?))
            }
            ("dis" | "d", _) => {
                let start = match arguments.first() {
                    Some(start) => self.address(start)?,
                    None => self.target.machine.cpu().pc,
                };
                let lines: Vec<String> =
                    disassemble(start, |address| self.target.machine.peek(address))
                        .take(count(arguments.get(1), 10)?)
                        .map(|line| self.listed(&line))
                        .collect();
                Ok(lines.join("\n"))
            }
            ("source", _) => {
                let address = match arguments.first() {
                    Some(address) => self.address(address)?,
                    None => self.target.machine.cpu().pc,
                };
                self.source(address, count(arguments.get(1), 10)?)
            }
            ("uses", [address]) => {
                let place = self.in_view(address)?;
                Ok(self.uses(place))
            }
            ("blocks", [] | [_]) => {
                let address = match arguments.first() {
                    Some(address) => {
                        let place = self.in_view(address)?;
                        if place.first != place.last {
                            return Err("blocks is about one address.".into());
                        }
                        place.first
                    }
                    None => self.target.machine.current_instruction(),
                };
                Ok(self.blocks(address))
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

            ("banks", _) => {
                let banks = self.target.machine.banks();
                banks.ok_or("This machine has no banks to switch.".into())
            }
            ("voices", _) => {
                let voices = self.target.machine.describe_voices();
                voices.ok_or("This machine has no sound chip.".into())
            }

            ("line", _) => self.target.machine.line().ok_or(NOT_A_C64.into()),
            ("sprites", _) => self.target.machine.sprites().ok_or(NOT_A_C64.into()),

            ("set", [name, value]) => {
                self.set(&name.to_lowercase(), value)?;
                self.history.changed();
                Ok(self.position())
            }
            ("poke", [start, bytes @ ..]) if !bytes.is_empty() => {
                let start = self.address(start)?;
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

            ("name", [address, name]) => self.name(address, name),
            ("name", [address]) => self.name(address, ""),
            ("name", []) => {
                let mut named = self.notes.clone();
                named.all.retain(|it| !it.name.is_empty());
                match named.to_string().trim_end() {
                    "" => {
                        Err("Nothing has a name yet. Give one with: name 10f3 move_raider".into())
                    }
                    names => Ok(names.into()),
                }
            }
            ("note", [address, words @ ..]) => self.note(address, &words.join(" ")),
            ("note", []) => {
                let mut with_comments = self.notes.clone();
                with_comments.all.retain(|it| !it.comment.is_empty());
                match with_comments.to_string().trim_end() {
                    "" => Err("There are no comments yet. Write one with: \
                               note 10f3 this moves one of them"
                        .into()),
                    comments => Ok(comments.into()),
                }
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
                let place = self.place(address)?;
                let on = command == "on";
                let mut found = false;
                for it in &mut self.debugger.breakpoints {
                    if Place::of(it) == place {
                        it.enabled = on;
                        found = true;
                    }
                }
                if !found {
                    return Err(format!("There is no breakpoint at {place}."));
                }
                let will = if on { "Will" } else { "Will no longer" };
                let again = if on { "again" } else { "until you turn it on" };
                Ok(format!("{will} stop at {place} {again}."))
            }
            ("delete", [address]) => {
                let place = self.place(address)?;
                let before = self.debugger.breakpoints.len();
                self.debugger
                    .breakpoints
                    .retain(|it| Place::of(it) != place);
                if self.debugger.breakpoints.len() == before {
                    return Err(format!("There is no breakpoint at {place}."));
                }
                Ok(format!("Will no longer stop at {place}."))
            }

            (
                "until" | "u" | "jump" | "j" | "mem" | "m" | "uses" | "blocks" | "set" | "poke"
                | "name" | "watch" | "on" | "off" | "delete",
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
        let place = self.place(address)?;
        let condition = match rest {
            [] => None,
            ["if", words @ ..] => {
                // It reads whatever shows at the time.
                let in_bank = Cell::new(None);
                let condition = Condition::parse(&words.join(" "), |name| {
                    let place = self.named(name)?;
                    if place.bank.is_some() {
                        in_bank.set(Some((name.to_string(), place)));
                    }
                    Some(place.first)
                });
                if let Some((
                    name,
                    Place {
                        bank: Some(bank),
                        first,
                        ..
                    },
                )) = in_bank.take()
                {
                    return Err(format!(
                        "'{name}' is only in bank {bank}, and a condition reads whichever bank \
                         shows. To do that, use its address, {first:04X}."
                    ));
                }
                Some(condition.map_err(|error| capitalized(&error.to_string()))?)
            }
            [word, ..] => {
                return Err(format!(
                    "'{word}' should be read, written, changed or if. Type help to see."
                ))
            }
        };
        self.debugger.add(Breakpoint {
            last: place.last,
            bank: place.bank,
            condition,
            ..Breakpoint::new(place.first, when)
        });
        let when = match when {
            When::Run => format!("at {place}"),
            When::Read => format!("when {place} is read"),
            When::Written => format!("when {place} is written"),
            When::Changed => format!("when {place} changes"),
        };
        let condition = condition.map_or(String::new(), |it| format!(" if {it}"));
        Ok(format!("Will stop {when}{condition}."))
    }

    /// What is called something, in either case. If several banks have one, the one that shows.
    fn named(&self, name: &str) -> Option<Place> {
        let places = self.notes.named(name).map(|it| Place {
            bank: it.bank,
            first: it.address,
            last: it.address,
        });
        let places: Vec<Place> = places.collect();
        let showing = places.iter().find(|it| self.is_showing(it));
        showing.or(places.first()).copied()
    }

    /// Whether a place is where its address leads now.
    fn is_showing(&self, place: &Place) -> bool {
        place.bank.is_none() || place.bank == self.target.machine.bank_at(place.first)
    }

    /// Read a name, or what [`Place::parse`] does, with names for the first and last address too.
    fn place(&self, text: &str) -> Result<Place, String> {
        Place::parse(text, |part, bank| {
            let Some(usual) = self.named(part) else {
                return Ok((bank, parse_address(part)?));
            };
            let Some(bank) = bank else {
                return Ok((usual.bank, usual.first));
            };
            let mut all = self.notes.named(part);
            match all.find(|it| it.bank.is_none_or(|own| own == bank)) {
                Some(it) => Ok((Some(bank), it.address)),
                None => Err(format!("'{part}' is at {usual}, not in bank {bank}.")),
            }
        })
    }

    /// Read a name or an address, for a command that is about what is there now.
    fn address(&self, text: &str) -> Result<u16, String> {
        match self.named(text) {
            Some(place) if self.is_showing(&place) => Ok(place.first),
            Some(place) => Err(format!(
                "{text} is at {place}, which isn't in view. banks shows what is."
            )),
            None => parse_address(text),
        }
    }

    /// The place to name or write about. Where banks can switch, it is in the one that shows.
    fn noted(&self, text: &str) -> Result<Place, String> {
        let place = self.place(text)?;
        if place.first != place.last {
            return Err("That is about one address.".into());
        }
        Ok(Place {
            bank: place.bank.or(self.target.machine.bank_at(place.first)),
            ..place
        })
    }

    /// Name an address, or take its name away.
    fn name(&mut self, address: &str, name: &str) -> Reply {
        let Place { bank, first, .. } = self.noted(address)?;
        let place = format::place(bank, first);
        let old = self.notes.name_at(first, bank).map(String::from);
        if name.is_empty() && old.is_none() {
            return Err(format!("{place} has no name."));
        }
        let kind = self.kind_at(first, bank);
        let named = self.notes.set_name(first, bank, name, kind);
        named.map_err(|error| capitalized(&error.to_string()))?;
        Ok(match old {
            Some(old) if name.is_empty() => format!("{place} is no longer called {old}."),
            Some(old) if old != name => format!("{place} is now called {name}. It was {old}."),
            _ => format!("{place} is now called {name}."),
        })
    }

    /// What is at an address: what someone said, or else code if the program gets there.
    fn kind_at(&mut self, address: u16, bank: Option<u16>) -> NoteKind {
        let mut notes = self.notes.all.iter();
        let known = notes.find(|it| it.address == address && it.bank == bank);
        match known.map(|it| it.kind) {
            Some(NoteKind::Unknown) | None => {}
            Some(kind) => return kind,
        }
        if bank != self.target.machine.bank_at(address) {
            return NoteKind::Unknown;
        }
        self.find_code();
        match self.debugger.code.bytes[usize::from(address)] {
            ByteKind::Start => NoteKind::Code,
            _ => NoteKind::Unknown,
        }
    }

    /// Write a comment beside an address, or take it away.
    fn note(&mut self, address: &str, text: &str) -> Reply {
        let Place { bank, first, .. } = self.noted(address)?;
        let place = format::place(bank, first);
        let old = self.notes.comment_at(first, bank).map(String::from);
        if text.is_empty() && old.is_none() {
            return Err(format!("There is no comment at {place}."));
        }
        self.notes.set_comment(first, bank, text);
        Ok(match old {
            Some(old) if text.is_empty() => format!("Took this away from {place}: {old}"),
            Some(old) if old != text => format!("Wrote that at {place}, in place of: {old}"),
            _ => format!("Wrote that at {place}."),
        })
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

    /// Read an address, or several, that may say which bank it is in. That one has to be showing.
    fn in_view(&self, text: &str) -> Result<Place, String> {
        let place = self.place(text)?;
        if !self.is_showing(&place) {
            return Err(format!("{place} isn't in view. banks shows what is."));
        }
        Ok(place)
    }

    /// The instructions that name an address, or any of several.
    fn uses(&mut self, place: Place) -> String {
        self.find_code();
        let machine = self.target.machine.as_ref();
        let uses = self.debugger.code.uses(machine, place.first..=place.last);
        if uses.is_empty() {
            let address = place.to_string().replace('$', "").to_lowercase();
            return format!(
                "Nothing found names {place}. To catch a use through a pointer: break {address} read"
            );
        }
        let lines = uses.iter().map(|it| {
            let does = match it.kind {
                UseKind::Call => "calls",
                UseKind::Jump => "jumps",
                UseKind::Branch => "branches",
                UseKind::Read => "reads",
                UseKind::Write => "writes",
                UseKind::Change => "changes",
            };
            format!("{does:<8}  {}", self.instruction(it.by))
        });
        lines.collect::<Vec<_>>().join("\n")
    }

    /// The routine that an address is in, with where the processor can go after each block.
    fn blocks(&mut self, address: u16) -> String {
        self.find_code();
        let machine = self.target.machine.as_ref();
        let start = self.debugger.code.routine_at(machine, address);
        let blocks = self.debugger.code.blocks(machine, start, MOST_BLOCKS);
        let place = |way: &Way| {
            let place = format::place(machine.bank_at(way.to), way.to);
            let other = if way.leaves {
                ", which is another routine"
            } else {
                ""
            };
            // Only one of a branch's two ways may be there, if the other leads to data.
            let when = match way.kind {
                WayKind::Taken => " if it jumps",
                WayKind::NotTaken => " if it doesn't jump",
                WayKind::On | WayKind::Jump => "",
            };
            (place, when, other)
        };
        let texts = blocks.iter().map(|block| {
            let lines = block.instructions.iter().map(|it| self.listed(it));
            let then = match &block.ways[..] {
                [] => None,
                [way] => {
                    let (place, when, other) = place(way);
                    Some(format!("        then {place}{when}{other}"))
                }
                [taken, not_taken, ..] => {
                    let ((to, when, other), (next, _, last)) = (place(taken), place(not_taken));
                    Some(format!("        {to}{when}{other}, or else {next}{last}"))
                }
            };
            lines.chain(then).collect::<Vec<_>>().join("\n")
        });
        let mut text = texts.collect::<Vec<_>>().join("\n\n");
        if blocks.len() == MOST_BLOCKS {
            text += &format!(
                "\n\nThere may be more. These are the {MOST_BLOCKS} nearest to its start."
            );
        }
        text
    }

    /// Lines of source around the one that made what is at an address.
    fn source(&self, address: u16, count: usize) -> Reply {
        let Some(program) = self.target.ours else {
            return Err(
                "There is only source for the programs that come with this project.".into(),
            );
        };
        let machine = &self.target.machine;
        let source = program.source();
        let offset = machine.offset_in(program.file, address);
        let line = offset.and_then(|offset| source.line_at(offset).map(|line| (offset, line)));
        let Some((offset, line)) = line else {
            return Err(format!("None of its source is at ${address:04X}."));
        };
        let first = line.number.saturating_sub(count / 3).max(1);
        let around = line
            .file
            .text
            .lines()
            .enumerate()
            .skip(first - 1)
            .take(count);
        let around = around.map(|(index, text)| {
            let mark = if index + 1 == line.number { '>' } else { ' ' };
            format!("{mark}{:>5}  {text}", index + 1)
                .trim_end()
                .to_string()
        });
        let mut lines = vec![line.file.path.to_string()];
        lines.extend(around);
        let len = usize::from(machine.disassemble(address).opcode.len());
        let end = (offset + len).min(line.first + line.len);
        let made = &program.file[offset..end];
        let now: Vec<u8> = (0..made.len())
            .map(|index| machine.peek(address.wrapping_add(index as u16)))
            .collect();
        if now != made {
            lines.push(format!(
                "Memory has changed since. This line made {} at ${address:04X}, and now it is {}.",
                format::hex(made),
                format::hex(&now)
            ));
        }
        Ok(lines.join("\n"))
    }

    fn instruction(&self, address: u16) -> String {
        self.show(&self.target.machine.disassemble(address))
    }

    /// An instruction in one line, with names for addresses, and any comment.
    fn show(&self, line: &Instruction) -> String {
        let machine = &self.target.machine;
        let bank = machine.bank_at(line.address);
        let mut text = line.to_string();
        let name = Use::of(line).and_then(|it| {
            let bank = machine.bank_at(it.address);
            self.notes.name_at(it.address, bank)
        });
        if let (Some(name), Some(start)) = (name, text.find('$')) {
            let digits = text[start + 1..].bytes().take_while(u8::is_ascii_hexdigit);
            let end = start + 1 + digits.count();
            text.replace_range(start..end, name);
        }
        if let Some(comment) = self.notes.comment_at(line.address, bank) {
            text += &format!("  ; {comment}");
        }
        format::instruction_as(bank, line, &text)
    }

    /// The same, with a line above for its name if it has one.
    fn listed(&self, line: &Instruction) -> String {
        let bank = self.target.machine.bank_at(line.address);
        match self.notes.name_at(line.address, bank) {
            Some(name) => format!("{name}:\n{}", self.show(line)),
            None => self.show(line),
        }
    }

    /// One line of the list of breakpoints.
    fn describe(&self, it: &Breakpoint) -> String {
        let place = Place::of(it);
        let is_showing = self.is_showing(&place);
        let mut text = match it.when {
            When::Run if it.first == it.last && is_showing => self.instruction(it.first),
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
                let address = self.address(value)?;
                self.target.machine.cpu_mut().jump_to(address);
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
        format!("{registers}\n{}", self.listed(&line))
    }

    /// What the next instruction will do, before it does.
    fn next(&self) -> String {
        let machine = &self.target.machine;
        let (now, ahead) = (machine.cpu(), machine.look_ahead());
        let waits = ahead.cycles.iter().filter(|cycle| cycle.stalled).count();
        let takes = plural(ahead.cycles.len() - waits, "cycle");
        let is_whole = now.is_between_instructions();
        let mut lines = vec![match (ahead.instruction, ahead.interrupt) {
            _ if now.is_jammed() => return "The processor has jammed, so nothing.".into(),
            (Some(line), _) => {
                let rest = if is_whole { "" } else { "The rest of " };
                let end = match ahead.takes_branch() {
                    _ if ahead.cpu.is_jammed() => ", and jams the processor",
                    Some(true) => ", and jumps",
                    Some(false) => ", and doesn't jump",
                    None => "",
                };
                format!("{rest}{line} takes {takes}{end}.")
            }
            (None, interrupt) => {
                let name = interrupt.map_or(String::new(), |it| format!("{it:?}").to_uppercase());
                let rest = if is_whole { "" } else { "The rest of " };
                format!("{rest}{name} interrupt takes {takes}.")
            }
        }];
        if waits > 0 {
            lines.push(format!(
                "It waits {} for another chip.",
                plural(waits, "cycle")
            ));
        }
        for cycle in ahead.cycles.iter().filter(|cycle| is_the_point(cycle)) {
            let does = if cycle.is_write { "written" } else { "read" };
            lines.push(format!("{:04X}  {does} {:02X}", cycle.address, cycle.value));
        }
        let then = &ahead.cpu;
        let after = ahead.instruction.map(|line| line.next_address());
        if Some(then.pc) != after && !then.is_jammed() {
            lines.push(format!("PC    to {:04X}", then.pc));
        }
        let registers = [
            ("A", now.a, then.a),
            ("X", now.x, then.x),
            ("Y", now.y, then.y),
            ("SP", now.sp, then.sp),
        ];
        for (name, from, to) in registers {
            if from != to {
                lines.push(format!("{name:<4}  {from:02X} to {to:02X}"));
            }
        }
        for (name, from, to) in [
            ("N", now.flags.negative, then.flags.negative),
            ("V", now.flags.overflow, then.flags.overflow),
            ("D", now.flags.decimal, then.flags.decimal),
            (
                "I",
                now.flags.interrupt_disable,
                then.flags.interrupt_disable,
            ),
            ("Z", now.flags.zero, then.flags.zero),
            ("C", now.flags.carry, then.flags.carry),
        ] {
            if from != to {
                lines.push(format!("{name:<4}  {} to {}", from as u8, to as u8));
            }
        }
        if lines.len() == 1 && ahead.takes_branch().is_none() && !then.is_jammed() {
            lines.push("Nothing changes.".into());
        }
        lines.join("\n")
    }

    /// What something means, and what is so about it now. Without a name, the next instruction.
    fn what_is(&self, name: &str) -> Reply {
        let facts = Facts::ours();
        let machine = &self.target.machine;
        if name.is_empty() {
            let line = machine.disassemble(machine.current_instruction());
            let entry = facts.instruction(line.opcode.mnemonic);
            let entry = entry.ok_or("There is nothing about it.")?;
            return Ok(explain::page(&facts, entry, &[]));
        }
        let named = || {
            self.address(name)
                .ok()
                .filter(|_| facts.find(name).is_err())
        };
        if let Some(address) = explain::as_address(name).or_else(named) {
            let region = machine.region_at(address).ok_or("Nothing is there.")?;
            let board = machine.board().map(|it| it.name());
            let heard = board.and_then(|it| facts.part(M::COMPUTER, it, address));
            // On a board whose registers can be read, that is what is there. On others it is the program.
            let is_there = machine.register_at(address).is_some();
            let entry = heard.filter(|_| is_there);
            let entry = entry.or_else(|| facts.at(M::COMPUTER, region.name, address));
            let entry = entry.ok_or("There is nothing about it.")?;
            let held = self.held_at(address);
            let value = held.value;
            let mut now = vec![if held.can_read {
                format!("reading {address:04X} gives {}.", decimal(value))
            } else {
                format!("{address:04X} was set to {}.", decimal(value))
            }];
            now.extend(entry.describe_value(held.bits));
            now.extend(held.set_to(entry));
            now.extend(machine.led_to(address));
            if let Some(register) = heard.filter(|_| !is_there) {
                let board = board.unwrap_or_default();
                now.push(format!(
                    "A store there is for the {board}: explain {}.",
                    register.id
                ));
            }
            return Ok(explain::page(&facts, entry, &now));
        }
        let entry = facts.find(name).map_err(|error| error.to_string())?;
        let mut now: Vec<String> = now(&entry.id, machine.cpu())
            .map(|it| format!("{it}."))
            .into_iter()
            .collect();
        match self.held_by(entry)[..] {
            [(address, ref held)] => {
                now.push(format!("it holds {}.", decimal(held.value)));
                now.extend(entry.describe_value(held.bits));
                now.extend(held.set_to(entry));
                now.extend(machine.led_to(address));
            }
            ref several => now.extend(several.iter().map(|(address, held)| {
                let holds = format!("{address:04X} holds {}", decimal(held.value));
                match held.told(entry) {
                    Some(it) => format!("{holds}, and was set to {}.", decimal(it)),
                    None => format!("{holds}."),
                }
            })),
        }
        Ok(explain::page(&facts, entry, &now))
    }

    /// What is at an address, and what was last stored in it if it is a register that keeps that.
    /// For one that can't be read, the first is what was stored too.
    fn held_at(&self, address: u16) -> Held {
        let machine = &self.target.machine;
        match machine.register_at(address) {
            None => Held::byte(machine.peek(address)),
            Some(it) => Held {
                value: it.reads.or(it.stored).unwrap_or_default(),
                bits: it.bits(),
                answers: it.answers,
                stored: it.stored,
                can_read: it.reads.is_some(),
            },
        }
    }

    /// Where the registers are that an entry is about, and what each holds. Only those that this
    /// machine has, and that are there now.
    fn held_by(&self, entry: &Entry) -> Vec<(u16, Held)> {
        let machine = &self.target.machine;
        let holds = |it: &emu6502_facts::Place| {
            if entry.bits.is_empty() || it.computer != M::COMPUTER || it.is_whole() {
                return None;
            }
            let held = match machine.board() {
                // The MMC5 has some that can be read, which then say something else.
                Some(board) if board.name() == it.area => match machine.register_at(it.first) {
                    Some(register) if register.reads.is_some() => self.held_at(it.first),
                    _ => Held::byte(board.register_at(it.first)?),
                },
                _ => {
                    let region = machine.region_at(it.first)?;
                    (region.name == it.area).then(|| self.held_at(it.first))?
                }
            };
            Some((it.first, held))
        };
        entry.places.iter().filter_map(holds).collect()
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

/// What is at an address, or in a register.
struct Held {
    /// What reading it gives, or what was last stored there if a program can't read it.
    value: u8,
    /// The same, but with what was stored in those bits that no chip answers for.
    bits: u8,
    /// Which bits a chip answers with.
    answers: u8,
    stored: Option<u8>,
    can_read: bool,
}

impl Held {
    fn byte(value: u8) -> Self {
        Held {
            value,
            bits: value,
            answers: 0xFF,
            stored: None,
            can_read: true,
        }
    }

    /// What was last stored in it, if reading doesn't say that. The bits that do nothing don't matter.
    fn told(&self, entry: &Entry) -> Option<u8> {
        let says = |stored: &u8| {
            let answers = entry.is_same(self.answers, 0xFF);
            self.can_read && !(answers && entry.is_same(*stored, self.value))
        };
        self.stored.filter(says)
    }

    fn set_to(&self, entry: &Entry) -> Option<String> {
        let told = self.told(entry)?;
        Some(format!("It was set to {}.", decimal(told)))
    }
}

/// Whether a cycle does what its instruction is for, and not something on the way
/// there, such as reading the instruction itself.
fn is_the_point(cycle: &BusCycle) -> bool {
    !cycle.stalled
        && matches!(
            cycle.stage,
            Stage::PointerLow
                | Stage::PointerHigh
                | Stage::Read
                | Stage::Write
                | Stage::Push
                | Stage::PushPcHigh
                | Stage::PushPcLow
                | Stage::PushStatus
                | Stage::Pull
                | Stage::PullStatus
                | Stage::PullPcLow
                | Stage::PullPcHigh
                | Stage::VectorLow
                | Stage::VectorHigh
        )
}

fn plural(count: usize, what: &str) -> String {
    format!("{count} {what}{}", if count == 1 { "" } else { "s" })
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

/// What a breakpoint is about: an address, or the first and last of several,
/// maybe in one bank only.
#[derive(Clone, Copy, PartialEq)]
struct Place {
    bank: Option<u16>,
    first: u16,
    last: u16,
}

impl Place {
    /// Read `0200`, `0200-02ff` or `3:8123`. `read` is for each address in it. It gets the bank
    /// that the text has, if any, and returns the one that the address is in.
    fn parse(
        text: &str,
        read: impl Fn(&str, Option<u16>) -> Result<(Option<u16>, u16), String>,
    ) -> Result<Self, String> {
        let (bank, addresses) = match text.split_once(':') {
            Some((bank, addresses)) => {
                let number = bank.parse().map_err(|_| {
                    format!("'{bank}' is not a bank. Write its number and an address: 3:8123.")
                })?;
                (Some(number), addresses)
            }
            None => (None, text),
        };
        let (from, to) = addresses.split_once('-').unwrap_or((addresses, addresses));
        let ((one, first), (other, last)) = (read(from, bank)?, read(to, bank)?);
        if one.is_some() && other.is_some() && one != other {
            let [first, last] = [(one, first), (other, last)].map(|(bank, at)| Self {
                bank,
                first: at,
                last: at,
            });
            return Err(format!(
                "'{from}' is at {first} and '{to}' at {last}, which are never there together."
            ));
        }
        if first > last {
            return Err(format!("{text} ends before it starts."));
        }
        Ok(Self {
            bank: one.or(other),
            first,
            last,
        })
    }

    fn of(it: &Breakpoint) -> Self {
        Self {
            bank: it.bank,
            first: it.first,
            last: it.last,
        }
    }
}

impl std::fmt::Display for Place {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some(bank) = self.bank {
            write!(f, "{bank}:")?;
        }
        write!(f, "${:04X}", self.first)?;
        if self.last != self.first {
            write!(f, "-${:04X}", self.last)?;
        }
        Ok(())
    }
}

fn capitalized(text: &str) -> String {
    let mut letters = text.chars();
    let first = letters.next().map(|letter| letter.to_ascii_uppercase());
    first.into_iter().chain(letters).chain(['.']).collect()
}
