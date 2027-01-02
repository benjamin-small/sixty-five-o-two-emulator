//! The `debug` prompt for DOS programs. It has the same words as the one for the 6502.

use std::io::{self, BufRead, Write};

use emu6502_pc::x86::Size;
use emu6502_pc::{
    text, Address, Breakpoint, CallKind, Cause, Condition, Event, Goal, History, Kind, Pause, Pc,
    Subject, Touch, When,
};

use super::{format, place, split, typed, within, within_segment, Session};

const HELP: &str = "\
Moving:
  step [count]          run one instruction, or several   (s)
  over                  run one instruction, or a whole routine if it calls one (o)
  out                   run until this routine returns
  until <address>       run to an address, or once around (u)
  start                 run to where 32-bit code begins. That is where a game with a DOS
                        extender does
  back [count]          go back one instruction, or several
  continue              run to a breakpoint               (c)
  jump <address>        continue from another address     (j)
Typing:
  type [text]           type a line for the program, and Enter
  key <text>            the same without Enter, for a program that waits for one key
Looking:
  regs                  registers and flags               (r)
  next                  what the next instruction will do (n)
  mem <address> [count] memory                            (m)
  dis [address] [count] assembly                          (d)
  stack                 what is on the stack
  calls                 the calls that led here, latest first
  files                 the files that are open, and all that there are
  areas                 what each part of memory is for
Changing:
  set <name> <value>    a register such as ax, al, eax, ds or ip, or a flag as 0 or 1:
                        cf pf af zf sf tf if df of
  poke <address> <byte> [byte...]
Breakpoints:
  break <address>       stop there                        (b)
  break <address> read, written or changed
                        stop after an instruction does that to a byte
  watch <address>       the same as break <address> changed
  break dos [number]    stop before the program asks DOS for something, or for that
  break int <number>    the same for another interrupt
  break ... if ax = 5   only if that is true. Also <>, < and >, a flag or an address
  break                 list them
  off, on, delete       followed by what came after break: off 0100, or delete dos 3d
quit                    (q)

An address is 0742:0100, ds:0080, ds:esi, an offset in the program's code such as 0100,
or $ and one number. Two offsets make a range: 0742:0200-02ff.
Numbers are hexadecimal, except counts. Enter repeats the last command.";

/// How many instructions to run before handing back the prompt.
const CONTINUE_LIMIT: u64 = 100_000_000;
/// How many of the bytes that an instruction touches to list.
const MOST_TOUCHES: usize = 16;

pub struct Debugger {
    session: Session,
    debugger: emu6502_pc::Debugger,
    history: History,
    /// Where the program starts. Its segment names addresses.
    code: Address,
    /// An address in the segment that each breakpoint's address was given in.
    segments: Vec<(What, Address)>,
}

/// What a command prints, or what was wrong with it.
type Reply = Result<String, String>;

/// What a breakpoint is about.
#[derive(Clone, Copy, PartialEq)]
enum What {
    Place { first: u32, last: u32 },
    Asked { interrupt: u8, number: Option<u8> },
}

impl What {
    fn of(it: &Breakpoint) -> Self {
        match it.when {
            When::Asked { interrupt, number } => Self::Asked {
                interrupt: interrupt.unwrap_or(0x21),
                number,
            },
            _ => Self::Place {
                first: it.first,
                last: it.last,
            },
        }
    }
}

impl Debugger {
    /// Keeps up to `copies` moments to go back to.
    pub fn new(session: Session, copies: usize) -> Self {
        let mut history = History::default();
        history.limit = copies;
        Self {
            code: session.pc.next_address(),
            session,
            debugger: emu6502_pc::Debugger::default(),
            history,
            segments: Vec::new(),
        }
    }

    /// Read commands until `quit` or the end of the input. Then save the program's files if
    /// that was asked for.
    pub fn run(
        &mut self,
        input: impl BufRead,
        out: &mut impl Write,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.session.folder.warn();
        writeln!(out, "Type help for the commands.\n{}", self.position())?;
        self.read_commands(input, out)?;
        out.flush()?;
        let session = &self.session;
        let changes = session
            .folder
            .save(&session.pc.drive, session.save_changes.as_deref())?;
        for line in changes {
            eprintln!("{line}");
        }
        Ok(())
    }

    fn read_commands(&mut self, input: impl BufRead, out: &mut impl Write) -> io::Result<()> {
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
                // Spaces count here.
                [command @ ("type" | "key"), ..] => {
                    let line = last.trim_start()[command.len()..].to_string();
                    let line = line.strip_prefix(' ').unwrap_or(&line);
                    writeln!(out, "{}", self.press(command == "type", line))?;
                }
                [command, ref arguments @ ..] => {
                    let reply = self.execute(command, arguments);
                    let printed = self.session.printed();
                    if !printed.is_empty() {
                        write!(out, "{}", quoted(&printed))?;
                    }
                    writeln!(out, "{}", reply.unwrap_or_else(|problem| problem))?;
                }
            }
        }
    }

    fn pc(&self) -> &Pc {
        &self.session.pc
    }

    fn press(&mut self, is_line: bool, line: &str) -> String {
        let mut keys = typed(line);
        if !is_line {
            keys.pop();
        }
        if keys.is_empty() {
            return "Which key? For Enter alone, use type.".into();
        }
        self.session.pc.type_text(&keys);
        self.history.changed();
        "The program gets that when it reads.".into()
    }

    fn execute(&mut self, command: &str, arguments: &[&str]) -> Reply {
        match (command, arguments) {
            ("help" | "h" | "?", _) => Ok(HELP.into()),
            ("step" | "s", _) => {
                for _ in 0..count(arguments.first(), 1)? {
                    let pause = self.go(Some(Goal::Instruction));
                    if pause != Pause::Arrived {
                        return Ok(self.explain(pause));
                    }
                }
                Ok(self.position())
            }
            ("over" | "o", _) => {
                let goal = self.debugger.over(self.pc());
                let pause = self.go(Some(goal));
                Ok(self.explain(pause))
            }
            ("out", _) => match self.debugger.out() {
                Some(goal) => {
                    let pause = self.go(Some(goal));
                    Ok(self.explain(pause))
                }
                None => Err("Nothing called this, so there is nothing to go back to.".into()),
            },
            ("until" | "u", [target]) => {
                let goal = Goal::Address(place(self.pc(), target)?.linear());
                let pause = self.go(Some(goal));
                Ok(self.explain(pause))
            }
            ("start", _) => {
                if self.pc().next_address().is_wide {
                    return Err("32-bit code runs already. To see its start, go back.".into());
                }
                match self.go(Some(Goal::Wide)) {
                    Pause::Arrived => Ok(format!("{}\n{}", self.about_start(), self.position())),
                    pause => Ok(self.explain(pause)),
                }
            }
            ("continue" | "c", _) => {
                let pause = self.go(None);
                Ok(self.explain(pause))
            }
            ("back", _) => {
                let count = count(arguments.first(), 1)? as u64;
                let pc = &mut self.session.pc;
                let went = self.history.back(&mut self.debugger, pc, count);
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
            ("jump" | "j", [target]) => {
                let to = place(self.pc(), target)?;
                if !self.session.pc.jump_to(to) {
                    return Err(format!("There is no segment to run {target} in."));
                }
                // One that ended can start again.
                self.session.pc.stopped = None;
                self.changed();
                Ok(self.position())
            }

            ("regs" | "r", _) => Ok(self.position()),
            ("next" | "n", _) => Ok(self.next()),
            ("mem" | "m", [start, rest @ ..]) => {
                let start = place(self.pc(), start)?;
                Ok(self.memory(start, count(rest.first(), 64)?))
            }
            ("dis" | "d", _) => {
                let mut at = match arguments.first() {
                    Some(start) => place(self.pc(), start)?,
                    None => self.pc().next_address(),
                };
                let mut lines = Vec::new();
                for _ in 0..count(arguments.get(1), 10)? {
                    let line = self.pc().instruction_at(at);
                    lines.push(self.show(at));
                    at = at.plus(line.length.into());
                }
                Ok(lines.join("\n"))
            }
            ("stack", _) => {
                let (pc, stack) = (self.pc(), self.pc().cpu.segments[2]);
                // 32-bit code pushes four bytes at a time.
                let is_wide = stack.rights.is_wide();
                let (top, size) = match is_wide {
                    true => (pc.cpu.registers[4], 4),
                    false => (pc.cpu.sp().into(), 2),
                };
                let top = Address::in_segment(&stack, top);
                let entries = (0..8).map(|index| top.plus(index * size)).map(|at| {
                    let low = pc.peek_word(at.linear());
                    match is_wide {
                        true => format!("{at}  {:04X}{low:04X}", pc.peek_word(at.plus(2).linear())),
                        false => format!("{at}  {low:04X}"),
                    }
                });
                Ok(entries.collect::<Vec<_>>().join("\n"))
            }
            ("calls", _) => Ok(self.calls()),
            ("files", _) => Ok(self.files()),
            ("areas", _) => {
                let regions = self.pc().regions().into_iter();
                let lines =
                    regions.map(|it| format!("{:06X}-{:06X}  {}", it.start, it.end, it.name));
                Ok(lines.collect::<Vec<_>>().join("\n"))
            }

            ("set", [name, value]) => {
                self.set(name, value)?;
                self.changed();
                Ok(self.position())
            }
            ("poke", [start, bytes @ ..]) if !bytes.is_empty() => {
                let start = place(self.pc(), start)?;
                let bytes: Vec<u8> = bytes
                    .iter()
                    .map(|text| byte(text))
                    .collect::<Result<_, _>>()?;
                self.session.pc.poke_all(start.linear(), &bytes);
                self.changed();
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
            ("break" | "b", _) => {
                let (what, rest) = self.what(arguments)?;
                let (when, rest) = match (what, rest) {
                    (What::Asked { interrupt, number }, rest) => {
                        let interrupt = Some(interrupt);
                        (When::Asked { interrupt, number }, rest)
                    }
                    (_, ["read", rest @ ..]) => (When::Read, rest),
                    (_, ["written", rest @ ..]) => (When::Written, rest),
                    (_, ["changed", rest @ ..]) => (When::Changed, rest),
                    _ => (When::Run, rest),
                };
                self.add_breakpoint(what, when, rest)
            }
            ("watch", [_, ..]) => match self.what(arguments)? {
                (what @ What::Place { .. }, rest) => self.add_breakpoint(what, When::Changed, rest),
                _ => Err("Only an address can be watched. For a request, use break.".into()),
            },
            ("on" | "off" | "delete", [_, ..]) => {
                let what = match self.what(arguments)? {
                    (what, []) => what,
                    (_, [word, ..]) => return Err(format!("'{word}' is one too many.")),
                };
                let name = self.name_what(what);
                let all = &mut self.debugger.breakpoints;
                if !all.iter().any(|it| What::of(it) == what) {
                    return Err(format!("There is no breakpoint for {name}."));
                }
                if command == "delete" {
                    all.retain(|it| What::of(it) != what);
                    return Ok(format!("Will no longer stop for {name}."));
                }
                for it in all.iter_mut().filter(|it| What::of(it) == what) {
                    it.enabled = command == "on";
                }
                Ok(match command {
                    "on" => format!("Will stop for {name} again."),
                    _ => format!("Will no longer stop for {name} until you turn it on."),
                })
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

    /// Note that the PC isn't as the last run left it.
    fn changed(&mut self) {
        self.history.changed();
    }

    /// Run to a goal or a breakpoint, but not for ever.
    fn go(&mut self, goal: Option<Goal>) -> Pause {
        self.debugger.goal = goal;
        let pc = &mut self.session.pc;
        let (_, pause) = self.history.run(&mut self.debugger, pc, CONTINUE_LIMIT);
        self.debugger.goal = None;
        pause
    }

    /// Why it stopped, and where.
    fn explain(&self, pause: Pause) -> String {
        let why = match pause {
            Pause::Arrived => return self.position(),
            Pause::TickLimit => "Still running after 100 million instructions. Paused.".into(),
            Pause::Stopped(stop) => return format!("Stopped: {stop}."),
            Pause::Waiting(request) => {
                format!("The program waits for typing ({request}). Use type or key.")
            }
            Pause::Reached { .. } => "Breakpoint.".into(),
            Pause::Asked { request, .. } => {
                let asked = format!("Breakpoint: the program asks for {request}.");
                match self.debugger.asked_for() {
                    Some(from) => {
                        let line = self.pc().instruction_at(from);
                        let line = format::instruction(self.pc(), from, &line);
                        format!("{asked} This is for 32-bit code:\n{line}")
                    }
                    None => asked,
                }
            }
            Pause::Touched {
                breakpoint,
                touch: Touch { address, from, to },
                by,
            } => {
                let about = What::of(&self.debugger.breakpoints[breakpoint]);
                let at = within(self.segment_of(about), address);
                let at = format::address(at.unwrap_or(split(self.pc(), address)));
                let what = match self.debugger.breakpoints[breakpoint].when {
                    When::Read => format!("{at} was read as {to:02X}"),
                    When::Written => format!("{at} was written with {to:02X}"),
                    _ => format!("{at} changed from {from:02X} to {to:02X}"),
                };
                match by {
                    Cause::Instruction(by) => format!("Breakpoint: {what} by\n{}", self.show(by)),
                    Cause::Interrupt => format!("Breakpoint: {what} by an interrupt starting."),
                    Cause::Request(request) => {
                        let name = request.name().unwrap_or("a request");
                        format!("Breakpoint: {what} by {request}, {name}.")
                    }
                }
            }
        };
        format!("{why}\n{}", self.position())
    }

    /// What is known about the place where 32-bit code begins, once it is there.
    fn about_start(&self) -> &'static str {
        match &self.session.start {
            Some(start) if start.is_next(self.pc()) => "This is where the 32-bit program begins.",
            Some(_) => {
                "32-bit code begins here. It isn't how the 32-bit program in the file does, so it may \
                 be part of its extender."
            }
            None => {
                "32-bit code begins here. The file doesn't say where its own does, so this may be \
                 part of an extender."
            }
        }
    }

    /// The registers, and what the processor will do next.
    fn position(&self) -> String {
        let pc = self.pc();
        let registers = format::registers(pc);
        if let Some(stop) = pc.stopped {
            return format!("{registers}\nStopped: {stop}.");
        }
        format!("{registers}\n{}", self.show(pc.next_address()))
    }

    /// An instruction, and what it asks for if it is the next one and asks for something.
    fn show(&self, at: Address) -> String {
        let pc = self.pc();
        let is_next = at == pc.next_address();
        if is_next {
            if let Some(request) = pc.arrived() {
                return format!(
                    "{}  {request}, {}",
                    format::address(at),
                    request.describe(pc)
                );
            }
        }
        let line = format::instruction(pc, at, &pc.instruction_at(at));
        match pc.next_request().filter(|_| is_next) {
            Some(request) => format!("{line}  ; {request}, {}", request.describe(pc)),
            None => line,
        }
    }

    /// What the next instruction will do, before it does.
    fn next(&self) -> String {
        let pc = self.pc();
        if let Some(stop) = pc.stopped {
            return format!("Nothing: {stop}.");
        }
        let ahead = pc.look_ahead();
        let mut lines = vec![match ahead.event {
            Event::Answered(request, _) => {
                format!("DOS answers {request}, {}.", request.describe(pc))
            }
            Event::Waiting(request) => {
                return format!("{request} waits for typing. Use type or key.")
            }
            Event::Stopped(stop) => return format!("It stops here: {stop}."),
            Event::Idle => "Nothing runs until the next interrupt.".into(),
            Event::Interrupted(8) => "The timer interrupts.".into(),
            Event::Interrupted(9) => "The keyboard interrupts.".into(),
            Event::Interrupted(interrupt) => {
                format!("{} calls interrupt {interrupt:02X}.", ahead.instruction)
            }
            Event::Repeats => format!("{} runs its next round.", ahead.instruction),
            Event::Done => match (ahead.request, ahead.takes_branch()) {
                (Some(request), _) => format!(
                    "{} asks for {request}, {}.",
                    ahead.instruction,
                    request.describe(pc)
                ),
                (_, Some(true)) => format!("{} jumps.", ahead.instruction),
                (_, Some(false)) => format!("{} doesn't jump.", ahead.instruction),
                _ => format!("{} runs.", ahead.instruction),
            },
        }];
        for access in ahead.accesses.iter().take(MOST_TOUCHES) {
            let does = if access.is_write { "written" } else { "read" };
            lines.push(match access.for_pages {
                true => format!(
                    "{}  {does} {:02X}, to find a page",
                    format::address(format::only_number(access.physical)),
                    access.to
                ),
                false => format!(
                    "{}  {does} {:02X}",
                    format::address(self.name(access.address)),
                    access.to
                ),
            });
        }
        if let Some(more) = ahead.accesses.len().checked_sub(MOST_TOUCHES + 1) {
            lines.push(format!("and {} more", more + 1));
        }
        let (now, then) = (&pc.cpu, &ahead.cpu);
        for register in 0..8 {
            let [from, to] = [now, then].map(|cpu| cpu.register(register, Size::Dword));
            if from != to {
                let is_wide = from >> 16 != to >> 16;
                let size = if is_wide { Size::Dword } else { Size::Word };
                let name = Subject::Register(register, size).to_string();
                let digits = size.bytes() as usize * 2;
                let [from, to] = [from, to].map(|it| it & size.mask());
                lines.push(format!("{name:<9}  {from:0digits$X} to {to:0digits$X}"));
            }
        }
        for register in 0..4 {
            let [from, to] = [now, then].map(|cpu| cpu.control[register]);
            if from != to {
                let name = format!("CR{register}");
                lines.push(format!("{name:<9}  {from:08X} to {to:08X}"));
            }
        }
        for (name, from, to) in [
            ("GDT", now.segment_table, then.segment_table),
            ("IDT", now.interrupt_table, then.interrupt_table),
        ] {
            if from != to {
                let [from, to] = [from, to].map(|it| {
                    let end = it.base.wrapping_add(it.limit.into());
                    format!("${:08X}-{end:08X}", it.base)
                });
                lines.push(format!("{name:<9}  {from} to {to}"));
            }
        }
        for segment in 0..6 {
            let [from, to] = [now, then].map(|cpu| cpu.segments[segment].selector);
            if from != to {
                let name = Subject::Segment(segment as u8).to_string();
                lines.push(format!("{name:<9}  {from:04X} to {to:04X}"));
            }
        }
        let is_plain = matches!(ahead.event, Event::Done);
        let is_near = now.cs() == then.cs();
        if !is_plain || !is_near || then.ip != ahead.instruction.next_address() {
            lines.push(match then.segments[1].rights.is_wide() {
                true => format!("{:<9}  to {:08X}", "EIP", then.ip),
                false => format!("{:<9}  to {:04X}", "IP", then.ip),
            });
        }
        for bit in [0, 2, 4, 6, 7, 8, 9, 10, 11] {
            let [from, to] = [now, then].map(|cpu| cpu.flags.to_bits() >> bit & 1);
            if from != to {
                let name = Subject::Flag(bit).to_string();
                lines.push(format!("{name:<9}  {from} to {to}"));
            }
        }
        if lines.len() == 1 && is_plain && ahead.takes_branch().is_none() {
            lines.push("Nothing changes.".into());
        }
        lines.join("\n")
    }

    fn calls(&self) -> String {
        if self.debugger.calls.is_empty() {
            return "Nothing called this.".into();
        }
        let calls = self.debugger.calls.iter().rev().map(|call| {
            let from =
                format::instruction(self.pc(), call.from, &self.pc().instruction_at(call.from));
            match call.kind {
                CallKind::Interrupt(interrupt) => {
                    format!("{from}  interrupted ({interrupt:02X})")
                }
                _ => from,
            }
        });
        calls.collect::<Vec<_>>().join("\n")
    }

    fn files(&self) -> String {
        let pc = self.pc();
        let mut lines = Vec::new();
        for handle in 0..pc.dos.handles.len() as u16 {
            let Some(file) = pc.dos.at(handle) else {
                continue;
            };
            let name = match &file.kind {
                Kind::Console => "the screen and the keyboard".into(),
                Kind::Nothing => "nothing".into(),
                Kind::Later => "the input".into(),
                Kind::Input(input) => format!("the input, at {} of {}", file.position, input.len()),
                Kind::File(name) => format!("{name}, at {}", file.position),
            };
            lines.push(format!("handle {handle}  {name}"));
        }
        for file in &pc.drive.files {
            let change = if file.is_changed { "  changed" } else { "" };
            lines.push(format!(
                "{:<12}  {} bytes{change}",
                file.name,
                file.contents.len()
            ));
        }
        lines.join("\n")
    }

    /// A name for an address that an instruction uses: from the start of the nearest segment that
    /// the program has in a register.
    fn name(&self, linear: u32) -> Address {
        let segments = self.pc().cpu.segments.iter();
        let names = segments.filter_map(|it| within_segment(it, linear));
        // Everything low is near segment 0, and that says less.
        let names = names.filter(|it| it.segment > 0);
        names
            .max_by_key(|it| it.base)
            .unwrap_or_else(|| split(self.pc(), linear))
    }

    /// The segment that a breakpoint's address was given in.
    fn segment_of(&self, what: What) -> Address {
        let given = self.segments.iter().find(|it| it.0 == what);
        given.map_or(self.code, |it| it.1)
    }

    /// Read what a breakpoint is about. Returns the words after that too.
    fn what<'a, 'b>(&mut self, words: &'a [&'b str]) -> Result<(What, &'a [&'b str]), String> {
        match words {
            ["dos", rest @ ..] => {
                let (number, rest) = match rest {
                    [] | ["if", ..] => (None, rest),
                    [number, rest @ ..] => (Some(byte(number)?), rest),
                };
                let interrupt = 0x21;
                Ok((What::Asked { interrupt, number }, rest))
            }
            ["int", number, rest @ ..] => {
                let (interrupt, number) = (byte(number)?, None);
                Ok((What::Asked { interrupt, number }, rest))
            }
            ["int"] => Err("Which interrupt? Such as: break int 10".into()),
            [text, rest @ ..] => {
                let (start, end) = match text.split_once('-') {
                    Some((start, end)) => (start, Some(end)),
                    None => (*text, None),
                };
                let first = place(self.pc(), start)?;
                let segment = first;
                let first = first.linear();
                let last = match (end, start.split_once(':')) {
                    (None, _) => first,
                    // The end counts from the same segment.
                    (Some(end), Some((segment, _))) if !end.contains(':') => {
                        place(self.pc(), &format!("{segment}:{end}"))?.linear()
                    }
                    (Some(end), _) if start.starts_with('$') && !end.starts_with('$') => {
                        place(self.pc(), &format!("${end}"))?.linear()
                    }
                    (Some(end), _) => place(self.pc(), end)?.linear(),
                };
                if first > last {
                    return Err(format!("{text} ends before it starts."));
                }
                let what = What::Place { first, last };
                // The latest way that someone wrote it is the one to use.
                self.segments.retain(|it| it.0 != what);
                self.segments.push((what, segment));
                Ok((what, rest))
            }
            [] => Err("Type help to see how that works.".into()),
        }
    }

    fn name_what(&self, what: What) -> String {
        match what {
            What::Place { first, last } => {
                let segment = self.segment_of(what);
                let [start, end] = [first, last]
                    .map(|it| within(segment, it).unwrap_or_else(|| split(self.pc(), it)));
                let digits = if start.is_wide { 8 } else { 4 };
                let [from, to] = [start, end].map(format::address);
                match (first == last, start.segment == end.segment) {
                    (true, _) => from,
                    (_, true) => format!("{from}-{:0digits$X}", end.offset),
                    _ => format!("{from}-{to}"),
                }
            }
            What::Asked { interrupt, number } => {
                emu6502_pc::Request::name_of_kind(Some(interrupt), number)
            }
        }
    }

    fn add_breakpoint(&mut self, what: What, when: When, rest: &[&str]) -> Reply {
        let condition = match rest {
            [] => None,
            ["if", words @ ..] => {
                let find = |text: &str| place(self.pc(), text).ok().map(Address::linear);
                let condition = Condition::parse(&words.join(" "), find);
                Some(condition.map_err(|error| format!("Not a condition: {error}."))?)
            }
            [word, ..] => {
                return Err(format!(
                    "'{word}' should be read, written, changed or if. Type help to see."
                ))
            }
        };
        let (first, last) = match what {
            What::Place { first, last } => (first, last),
            What::Asked { .. } => (0, 0),
        };
        let name = self.name_what(what);
        self.debugger.add(Breakpoint {
            last,
            condition,
            ..Breakpoint::new(first, when)
        });
        let when = match when {
            When::Run => format!("at {name}"),
            When::Read => format!("when {name} is read"),
            When::Written => format!("when {name} is written"),
            When::Changed => format!("when {name} changes"),
            When::Asked { .. } => format!("before {name}"),
        };
        let condition = condition.map_or(String::new(), |it| format!(" if {it}"));
        Ok(format!("Will stop {when}{condition}."))
    }

    /// One line of the list of breakpoints.
    fn describe(&self, it: &Breakpoint) -> String {
        let name = self.name_what(What::of(it));
        let mut text = match it.when {
            When::Run if it.first == it.last => {
                let segment = self.segment_of(What::of(it));
                let at = within(segment, it.first).unwrap_or_else(|| split(self.pc(), it.first));
                format::instruction(self.pc(), at, &self.pc().instruction_at(at))
            }
            When::Run => format!("{name} when it runs"),
            When::Read => format!("{name} when it is read"),
            When::Written => format!("{name} when it is written"),
            When::Changed => format!("{name} when it changes"),
            When::Asked { .. } => name,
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
        let Some(subject) = Subject::named(name) else {
            return Err(format!("There is no register or flag called '{name}'."));
        };
        // A condition knows how large each may be.
        let condition = Condition::parse(&format!("{name}={value}"), |_| None);
        let value = condition
            .map_err(|error| format!("Can't do that: {error}."))?
            .value;
        let pc = &mut self.session.pc;
        if matches!(subject, Subject::Segment(_)) && pc.segment(value as u16).is_none() {
            return Err(format!(
                "In protected mode, {subject} has to be in the program's table, and {value:04X} isn't."
            ));
        }
        subject.set(pc, value);
        Ok(())
    }

    /// Rows of 16 bytes, with their characters.
    fn memory(&self, start: Address, count: usize) -> String {
        let bytes: Vec<u8> = (0..count.min(0x1_0000))
            .map(|offset| start.plus(offset as u32).linear())
            .map(|address| self.pc().peek(address))
            .collect();
        let rows = bytes.chunks(16).enumerate().map(|(row, bytes)| {
            let at = start.plus(row as u32 * 16);
            let text: String = bytes
                .iter()
                .map(|&byte| match byte {
                    0..=0x1F | 0x7F | 0xFF => '.',
                    _ => text::character(byte),
                })
                .collect();
            format!(
                "{}  {:<47}  {text}",
                format::address(at),
                format::hex(bytes)
            )
        });
        rows.collect::<Vec<_>>().join("\n")
    }
}

/// What a program printed, marked so that nobody takes it for the debugger's words.
fn quoted(printed: &[u8]) -> String {
    let text = text::from_dos(printed);
    let mut lines: Vec<&str> = text.split('\n').collect();
    if lines.last().is_some_and(|line| line.is_empty()) {
        lines.pop();
    }
    let lines = lines.iter().map(|line| {
        let line = line
            .trim_end_matches('\r')
            .replace(|it: char| it.is_control(), " ");
        format!("| {line}").trim_end().to_string() + "\n"
    });
    lines.collect()
}

fn byte(text: &str) -> Result<u8, String> {
    let is_number = text.bytes().all(|it| it.is_ascii_hexdigit());
    let value = u8::from_str_radix(text, 16).ok().filter(|_| is_number);
    value.ok_or(format!("'{text}' is not a hexadecimal byte from 00 to FF"))
}

fn count(argument: Option<&&str>, default: usize) -> Result<usize, String> {
    argument.map_or(Ok(default), |text| {
        text.parse()
            .map_err(|_| format!("'{text}' is not a count, such as 10"))
    })
}
