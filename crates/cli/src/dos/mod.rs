//! `run`, `trace` and `disasm` for DOS programs, on a PC.

pub mod debug;
mod folder;
mod format;

use std::error::Error;
use std::io::{self, BufRead, IsTerminal, Read, Write};
use std::path::{Path, PathBuf};

use clap::Args;
use emu6502_pc::x86::{Segment, Size};
use emu6502_pc::{
    text, Address, DateTime, Event, Key, Loaded, Name, Pc, Request, Stop, Subject, WideStart,
};
use serde_json::{json, Value};

use crate::program::{has_extension, read};
use crate::{Limits, MachineArgs, ProgramArgs};

/// How many instructions a program may run unless someone says otherwise.
const MOST_TICKS: u64 = 1_000_000_000;
/// How many to run before showing what was printed.
const SOME_TICKS: u64 = 1_000_000;

/// What a DOS program gets to work with.
#[derive(Args)]
pub struct DosArgs {
    /// Give a DOS program a copy of the files in this folder
    #[arg(long, value_name = "FOLDER")]
    folder: Option<PathBuf>,
    /// Give a DOS program this file to read, in place of what is typed
    #[arg(long, value_name = "FILE")]
    pub input: Option<PathBuf>,
    /// The date when the PC starts, and the time if you like: 1995-12-09T18:30
    /// [default: 1990-01-01T12:00]
    #[arg(long, value_name = "DATE", value_parser = parse_date)]
    date: Option<DateTime>,
    /// Write the files that a DOS program made or changed into this folder. It never
    /// replaces one that is there
    #[arg(long, value_name = "FOLDER")]
    save_changes: Option<PathBuf>,
    /// A DOS program's arguments, after --
    #[arg(last = true, value_name = "ARGUMENTS")]
    arguments: Vec<String>,
}

impl DosArgs {
    /// Refuse these options for a program that has no use for them.
    pub fn check_unused(&self) -> Result<(), String> {
        let is_used = self.folder.is_some()
            || self.input.is_some()
            || self.date.is_some()
            || self.save_changes.is_some()
            || !self.arguments.is_empty();
        if is_used {
            return Err(
                "--folder, --input, --date, --save-changes and arguments after -- are \
                        only for .com and .exe programs"
                    .into(),
            );
        }
        Ok(())
    }
}

/// Whether a file is a DOS program, going by its name.
pub fn is_dos(file: &Path) -> bool {
    has_extension(file, "com") || has_extension(file, "exe")
}

/// Refuse what only 6502 machines have.
pub fn check_options(
    program: &ProgramArgs,
    machine: &MachineArgs,
    limits: &Limits,
) -> Result<(), String> {
    check_places(program)?;
    check_machine(machine)?;
    if limits.run_brk {
        return Err("--run-brk is only for 6502 programs".into());
    }
    Ok(())
}

/// Refuse a place of the user's own for a DOS program.
pub fn check_places(program: &ProgramArgs) -> Result<(), String> {
    if program.load.is_some() || program.start.is_some() {
        return Err("DOS decides where a program goes, so --load and --start can't".into());
    }
    Ok(())
}

/// Refuse another machine for a DOS program.
pub fn check_machine(machine: &MachineArgs) -> Result<(), String> {
    if machine.machine.is_some() || machine.roms.any() {
        return Err("a .com or .exe program always runs on a PC".into());
    }
    Ok(())
}

/// Keys to press while a program runs, as `--keys` has them.
#[derive(Debug, Clone, PartialEq)]
pub struct Press {
    /// After how many seconds.
    seconds: f64,
    /// All go down at once.
    keys: Vec<Key>,
}

/// How long a key stays down, in seconds.
const HELD: f64 = 0.1;

/// Read `2:left+space`.
pub fn parse_press(text: &str) -> Result<Press, String> {
    let (seconds, keys) = text
        .split_once(':')
        .ok_or("it needs a time and a key, such as 2:left+space")?;
    let seconds: f64 = seconds
        .trim()
        .parse()
        .ok()
        .filter(|seconds| (0.0..=3600.0).contains(seconds))
        .ok_or(format!("'{seconds}' is not a number of seconds"))?;
    let key = |name: &str| {
        Key::named(name.trim()).ok_or_else(|| {
            let names: Vec<_> = Key::ALL.iter().map(|key| key.name()).collect();
            format!(
                "there is no key '{}'. These are: {}",
                name.trim(),
                names.join(", ")
            )
        })
    };
    let keys = keys.split('+').map(key).collect::<Result<_, _>>()?;
    Ok(Press { seconds, keys })
}

/// What `screen` does with a DOS program: run it for a while, and leave it there.
pub fn run_for(
    file: &Path,
    args: &DosArgs,
    seconds: f64,
    presses: &[Press],
) -> Result<Pc, Box<dyn Error>> {
    let mut session = Session::start_paused(file, args)?;
    session.folder.warn();
    let pc = &mut session.pc;
    pc.keyboard.is_live = true;
    let ticks = |seconds: f64| (seconds * pc.ticks_per_second as f64) as u64;
    let end = ticks(seconds);
    let mut changes: Vec<(u64, Key, bool)> = Vec::new();
    for press in presses {
        for &key in &press.keys {
            changes.push((ticks(press.seconds), key, true));
            changes.push((ticks(press.seconds + HELD), key, false));
        }
    }
    changes.sort_by_key(|(tick, _, is_down)| (*tick, *is_down));
    for (tick, key, is_down) in changes.into_iter().filter(|change| change.0 < end) {
        pc.run(tick - pc.cpu.ticks.min(tick));
        if is_down {
            pc.press(key);
        } else {
            pc.release(key);
        }
    }
    pc.run(end - pc.cpu.ticks.min(end));
    match pc.stopped {
        None | Some(Stop::Finished { code: 0 }) => {}
        Some(Stop::Finished { code }) => eprintln!("The program ended with code {code}."),
        Some(stop) => eprintln!("warning: {stop}"),
    }
    for line in session
        .folder
        .save(&session.pc.drive, session.save_changes.as_deref())?
    {
        eprintln!("{line}");
    }
    Ok(session.pc)
}

/// Refuse a command that the PC can't do yet.
pub fn check_no_pc(file: &Path, command: &str) -> Result<(), String> {
    if is_dos(file) {
        return Err(format!("{command} isn't there for DOS programs yet"));
    }
    Ok(())
}

/// Read `1995-12-09` or `1995-12-09T18:30`.
fn parse_date(text: &str) -> Result<DateTime, String> {
    let read = || {
        let (date, time) = text.split_once('T').unwrap_or((text, "00:00"));
        let numbers = |text: &str, sign| -> Option<Vec<u16>> {
            text.split(sign).map(|it| it.parse().ok()).collect()
        };
        let (date, time) = (numbers(date, '-')?, numbers(time, ':')?);
        let small = |number: u16| u8::try_from(number).ok();
        let ([year, month, day], [hour, minute]) = (&date[..], &time[..]) else {
            return None;
        };
        DateTime::midnight(*year, small(*month)?, small(*day)?)?.at(
            small(*hour)?,
            small(*minute)?,
            0,
            0,
        )
    };
    read().ok_or(format!(
        "'{text}' is not a date from 1980 to 2099, such as 1995-12-09 or 1995-12-09T18:30"
    ))
}

/// Where a program's input comes from when it waits for some.
enum Input {
    /// A person, a line at a time.
    Terminal,
    /// Another program or a file, all at once. Only read once the program looks for it.
    Piped,
    /// Nowhere.
    Nothing,
}

/// A program on a PC, and everything it was given.
pub struct Session {
    pub pc: Pc,
    /// Where the program is in memory.
    pub loaded: Loaded,
    /// How its 32-bit part begins, if it has one.
    pub start: Option<WideStart>,
    folder: folder::Folder,
    save_changes: Option<PathBuf>,
    input: Input,
    until: Option<u32>,
    most_ticks: u64,
    /// How much of what was printed has been shown.
    shown: usize,
}

/// How a run came to its end.
enum End {
    Stopped(Stop),
    Address,
    Limit,
}

impl Session {
    pub fn start(file: &Path, args: &DosArgs, limits: &Limits) -> Result<Self, Box<dyn Error>> {
        let mut session = Self::start_paused(file, args)?;
        if args.input.is_none() {
            let is_typed = io::stdin().is_terminal();
            session.input = if is_typed {
                Input::Terminal
            } else {
                Input::Piped
            };
            if !is_typed {
                // Reading it can take as long as whatever writes it.
                session.pc.expect_input();
            }
            // A terminal shows what is typed by itself.
            session.pc.dos.echoes = !is_typed;
        }
        session.most_ticks = limits.max_cycles.unwrap_or(MOST_TICKS);
        let until = limits.until.as_deref();
        let until = until.map(|it| place(&session.pc, it)).transpose()?;
        session.until = until.map(Address::linear);
        Ok(session)
    }

    /// For `debug`, whose own prompt has the terminal.
    pub fn start_paused(file: &Path, args: &DosArgs) -> Result<Self, Box<dyn Error>> {
        let bytes = read(file)?;
        let mut pc = Pc::default();
        pc.dos.started = args.date.unwrap_or_default();
        let folder = match &args.folder {
            Some(folder) => folder::Folder::read(folder, &mut pc.drive)?,
            None => folder::Folder::default(),
        };
        let name = name_of(file);
        // Some programs read more of themselves as they go.
        if pc.drive.file(name).is_none() {
            pc.drive.add(name, &bytes);
        }
        let loaded = pc
            .load(name, &bytes, &args.arguments.join(" "))
            .map_err(|error| format!("cannot run {}: {error}", file.display()))?;
        if let Some(input) = &args.input {
            pc.redirect_input(&with_dos_lines(&read(input)?));
        }
        Ok(Self {
            pc,
            loaded,
            start: WideStart::in_file(&bytes),
            folder,
            save_changes: args.save_changes.clone(),
            input: Input::Nothing,
            until: None,
            most_ticks: MOST_TICKS,
            shown: 0,
        })
    }

    /// Whether it is time to end. Ask before each instruction.
    fn end(&self) -> Option<End> {
        if let Some(stop) = self.pc.stopped {
            Some(End::Stopped(stop))
        } else if self.until == Some(self.pc.next_address().linear()) && !self.pc.repeats {
            Some(End::Address)
        } else {
            (self.pc.cpu.ticks >= self.most_ticks).then_some(End::Limit)
        }
    }

    /// Give the program what it waits for, or stop it if there is no more.
    fn answer(&mut self) -> io::Result<()> {
        match self.input {
            Input::Terminal => {
                let mut line = String::new();
                if io::stdin().lock().read_line(&mut line)? > 0 {
                    self.pc
                        .type_text(&typed(line.trim_end_matches(['\r', '\n'])));
                    return Ok(());
                }
                println!();
            }
            Input::Piped => {
                self.input = Input::Nothing;
                let mut all = Vec::new();
                io::stdin().lock().read_to_end(&mut all)?;
                self.pc.redirect_input(&with_dos_lines(&all));
                return Ok(());
            }
            Input::Nothing => {}
        }
        self.pc.stopped = Some(Stop::NoMoreInput);
        Ok(())
    }

    /// Run on until something is worth doing between instructions, or the end.
    fn run(&mut self, mut show: impl FnMut(&[u8]) -> io::Result<()>) -> io::Result<End> {
        loop {
            if let Some(end) = self.end() {
                show(&self.printed())?;
                return Ok(end);
            }
            let left = self.most_ticks - self.pc.cpu.ticks;
            // An address to stop at has to be looked for before each.
            let some = if self.until.is_some() { 1 } else { SOME_TICKS };
            let event = self.pc.run(left.min(some));
            let is_waiting = matches!(event, Some(Event::Waiting(_)));
            if is_waiting || self.pc.printed.len() > self.shown {
                show(&self.printed())?;
            }
            if is_waiting {
                self.answer()?;
            }
        }
    }

    /// What was printed since the last time.
    pub fn printed(&mut self) -> Vec<u8> {
        // Going back takes some of it back.
        let from = self.shown.min(self.pc.printed.len());
        self.shown = self.pc.printed.len();
        self.pc.printed.read(from, usize::MAX)
    }

    /// Save the files that changed, or say which there are. Then say how it went.
    fn finish(&self, end: &End) -> Result<(), Box<dyn Error>> {
        for line in self
            .folder
            .save(&self.pc.drive, self.save_changes.as_deref())?
        {
            eprintln!("{line}");
        }
        let instructions = self.pc.steps;
        if !self.pc.video.shows_text() {
            eprintln!("note: this program shows a picture; emu6502 screen --png <file> saves it");
        }
        match end {
            End::Stopped(Stop::Finished { code: 0 }) => {}
            End::Stopped(Stop::Finished { code }) => {
                eprintln!("The program ended with code {code}.");
            }
            End::Stopped(stop) => return Err(stop.to_string().into()),
            End::Address => eprintln!(
                "Stopped at {} after {instructions} instructions: reached the address you chose.\n{}",
                format::address(self.pc.next_address()),
                format::registers(&self.pc)
            ),
            End::Limit => {
                return Err(format!(
                    "still running after {instructions} instructions. --max-cycles sets how many"
                )
                .into())
            }
        }
        Ok(())
    }
}

pub fn run(session: &mut Session, json: bool, out: &mut impl Write) -> Result<(), Box<dyn Error>> {
    session.folder.warn();
    if !json {
        let is_shown = io::stdout().is_terminal();
        let end = session.run(|printed| {
            match is_shown {
                true => out.write_all(text::on_screen(printed).as_bytes())?,
                // Whatever reads it gets the program's own bytes.
                false => out.write_all(printed)?,
            }
            out.flush()
        })?;
        let count = session.pc.printed.len();
        let last = count
            .checked_sub(1)
            .and_then(|at| session.pc.printed.get(at));
        if is_shown && last.is_some_and(|it| it != b'\n') {
            writeln!(out)?;
            out.flush()?;
        }
        return session.finish(&end);
    }

    let mut printed = String::new();
    let end = session.run(|more| {
        printed += &text::from_dos(more);
        Ok(())
    })?;
    let saved = session
        .folder
        .save(&session.pc.drive, session.save_changes.as_deref());
    let mut result = end_json(&end);
    let pc = &session.pc;
    result["instructions"] = pc.steps.into();
    result["registers"] = format::registers_json(pc);
    result["printed"] = printed.into();
    result["files"] = session.folder.changes_json(&pc.drive);
    writeln!(out, "{result}")?;
    out.flush()?;
    saved.map(|_| ())
}

fn end_json(end: &End) -> Value {
    let (name, message) = match end {
        End::Address => ("address", "reached the address you chose".into()),
        End::Limit => ("instruction_limit", "reached the limit".into()),
        End::Stopped(stop) => {
            let name = match stop {
                Stop::Finished { .. } => "finished",
                Stop::Unknown { .. } => "unknown_request",
                Stop::NoMode { .. } => "unknown_mode",
                Stop::Fault { .. } => "fault",
                Stop::Task { .. } => "task_switch",
                Stop::Virtual { .. } => "virtual_8086",
                Stop::Shutdown => "shutdown",
                Stop::Halted => "halted",
                Stop::NoMoreInput => "no_more_input",
            };
            (name, stop.to_string())
        }
    };
    let code = match end {
        End::Stopped(Stop::Finished { code }) => Some(code),
        _ => None,
    };
    json!({ "stop": name, "message": message, "exit_code": code })
}

pub fn trace(
    session: &mut Session,
    only_requests: bool,
    json: bool,
    out: &mut impl Write,
) -> Result<(), Box<dyn Error>> {
    session.folder.warn();
    let end = loop {
        if let Some(end) = session.end() {
            break end;
        }
        // What the timer and the keyboard ask isn't the program's doing.
        let request = session.pc.arrived();
        if let Some(request) = request.filter(|request| !request.is_from_chip()) {
            let line = trace_request(session, request, json)?;
            writeln!(out, "{line}")?;
            continue;
        }
        if !only_requests && !session.pc.repeats {
            let pc = &session.pc;
            let (at, line) = (pc.next_address(), pc.next_instruction());
            if json {
                let mut entry = format::instruction_json(pc, at, &line);
                entry["instruction"] = pc.steps.into();
                entry["registers"] = format::registers_json(pc);
                writeln!(out, "{entry}")?;
            } else {
                let line = format::instruction(pc, at, &line);
                // 32-bit addresses and numbers are longer.
                let width = if at.is_wide { 64 } else { 56 };
                writeln!(out, "{line:<width$}{}", format::registers_on_one_line(pc))?;
            }
        }
        session.pc.tick();
    };
    out.flush()?;
    session.finish(&end)
}

/// Let DOS answer a request, and describe how that went.
fn trace_request(session: &mut Session, request: Request, json: bool) -> io::Result<String> {
    let from = session.pc.asked_from();
    let what = request.describe(&session.pc);
    let how = loop {
        match session.pc.tick() {
            Event::Answered(answered, how) if answered == request => break Ok(how),
            Event::Waiting(_) => session.answer()?,
            Event::Stopped(stop) => break Err(Some(stop)),
            // Interrupts come in between while it waits.
            _ if session.pc.cpu.ticks >= session.most_ticks => break Err(None),
            _ => {}
        }
    };
    let result = match how {
        Ok(how) => request.result(&session.pc, how),
        Err(Some(stop)) => stop.to_string(),
        Err(None) => "still waiting".into(),
    };
    if json {
        let entry = json!({
            "address": format::address_json(from),
            "request": request.to_string(),
            "interrupt": request.interrupt,
            "number": request.has_number().then_some(request.number),
            "description": what,
            "worked": matches!(how, Ok(Ok(())) | Err(Some(Stop::Finished { .. }))),
            "result": result,
        });
        return Ok(entry.to_string());
    }
    let request = request.to_string();
    Ok(format!("{from}  {request:<10}  {what}  ->  {result}"))
}

pub fn disasm(file: &Path, json: bool, out: &mut impl Write) -> Result<(), Box<dyn Error>> {
    let args = DosArgs {
        folder: None,
        input: None,
        date: None,
        save_changes: None,
        arguments: Vec::new(),
    };
    let session = Session::start_paused(file, &args)?;
    let pc = &session.pc;
    let entry = pc.next_address();
    let mut at = session.loaded.start.linear();
    let end = at + session.loaded.len as u32;
    // Offsets count from the code segment that the program starts in, as when it runs. What
    // is in front of that, or too far away, counts from the start of the program.
    let name = |linear: u32| {
        within(entry, linear)
            .or_else(|| within(session.loaded.start, linear))
            .unwrap_or_else(|| split(pc, linear))
    };
    while at < end {
        let address = name(at);
        let line = pc.instruction_at(address);
        // Where the program starts is certain to be an instruction.
        let stop = if at < entry.linear() {
            entry.linear().min(end)
        } else {
            end
        };
        let len = u32::from(line.length).min(stop - at);
        let is_whole = len == u32::from(line.length);
        let bytes: Vec<u8> = (at..at + len).map(|at| pc.peek(at)).collect();
        let entry = match (json, is_whole) {
            (true, true) => format::instruction_json(pc, address, &line).to_string(),
            (true, false) => format::data_json(address, &bytes).to_string(),
            (false, true) => format::instruction(pc, address, &line),
            (false, false) => format::data(address, &bytes),
        };
        writeln!(out, "{}", entry.trim_end())?;
        at += len;
    }
    Ok(())
}

/// A program's name as DOS has it, or a made-up one if DOS can't.
fn name_of(file: &Path) -> Name {
    let name = file.file_name().and_then(|name| name.to_str());
    let is_com = has_extension(file, "com");
    let other = if is_com { "PROGRAM.COM" } else { "PROGRAM.EXE" };
    name.and_then(Name::parse)
        .or_else(|| Name::parse(other))
        .expect("that is a good name")
}

/// What someone types on a line, as a PC's letters, and the Enter key.
fn typed(line: &str) -> Vec<u8> {
    let letters = line.chars().map(|it| text::byte(it).unwrap_or(b'?'));
    letters.chain(std::iter::once(b'\r')).collect()
}

/// End lines as DOS does, wherever a file from another system doesn't.
fn with_dos_lines(bytes: &[u8]) -> Vec<u8> {
    let mut all = Vec::with_capacity(bytes.len());
    for &byte in bytes {
        if byte == b'\n' && all.last() != Some(&b'\r') {
            all.push(b'\r');
        }
        all.push(byte);
    }
    all
}

/// Read an address: `0742:0100`, `ds:0080`, `esi`, an offset in the program's code such as `0100`,
/// or `$` and one number.
pub fn place(pc: &Pc, text: &str) -> Result<Address, String> {
    let read = || {
        if let Some(digits) = text.strip_prefix('$') {
            return Some(split(pc, hexadecimal(digits, 8)?));
        }
        let (segment, offset) = match text.split_once(':') {
            Some((segment, offset)) => (segment_named(pc, segment)?, offset),
            None => (pc.cpu.segments[1], text),
        };
        let at = Address::in_segment(&segment, number(pc, offset)?);
        // Eight digits are an address from 32-bit code. That has other segments than real mode.
        let is_short = at.offset <= 0xFFFF && offset.len() <= 4;
        let is_far = (0x1_0000..=segment.limit).contains(&at.offset);
        (at.is_wide || is_short || is_far).then_some(at)
    };
    read().ok_or_else(|| {
        let such_as = match pc.cpu.is_protected() {
            true => "0008:00000155, ds:esi, 00000155 or $00007575",
            false => "0742:0100, ds:0080, 0100 or $07520",
        };
        format!("'{text}' is not an address, such as {such_as}")
    })
}

/// A name for an address where nothing says which segment it is in. Real mode has one for the
/// first megabyte. Above it, and in protected mode, it is in the code segment or only a number.
fn split(pc: &Pc, linear: u32) -> Address {
    if pc.cpu.is_protected() {
        let code = pc.cpu.segments[1];
        return within_segment(&code, linear).unwrap_or(format::only_number(linear));
    }
    match (u16::try_from(linear), u16::try_from(linear >> 4)) {
        (Ok(offset), _) => Address::real(0, offset),
        (_, Ok(segment)) => Address::real(segment, linear as u16 & 15),
        _ => format::only_number(linear),
    }
}

/// The address counted from the start of the segment that another one is in, if it is within
/// reach.
fn within(segment: Address, linear: u32) -> Option<Address> {
    let offset = linear.checked_sub(segment.base)?;
    (segment.is_wide || offset <= 0xFFFF).then_some(Address { offset, ..segment })
}

/// The same for a segment that says how large it is.
fn within_segment(segment: &Segment, linear: u32) -> Option<Address> {
    let offset = linear.checked_sub(segment.base)?;
    let at = Address::in_segment(segment, offset);
    let is_there = (at.offset <= segment.limit) != segment.rights.grows_down();
    (is_there && segment.rights.is_segment()).then_some(at)
}

/// The segment in a register, or the one with that number, which any register can hold.
fn segment_named(pc: &Pc, text: &str) -> Option<Segment> {
    match Subject::named(text) {
        Some(Subject::Segment(register)) => Some(pc.cpu.segments[register as usize]),
        Some(it @ (Subject::Register(_, Size::Word) | Subject::Ip(Size::Word))) => {
            pc.segment(it.value(pc) as u16)
        }
        _ => pc.segment(hexadecimal(text, 4)? as u16),
    }
}

/// An offset, or what a register with that name holds.
fn number(pc: &Pc, text: &str) -> Option<u32> {
    match Subject::named(text) {
        Some(
            it @ (Subject::Register(_, Size::Word | Size::Dword)
            | Subject::Segment(_)
            | Subject::Ip(_)),
        ) => Some(it.value(pc)),
        _ => hexadecimal(text, 8),
    }
}

fn hexadecimal(text: &str, most_digits: usize) -> Option<u32> {
    let is_number = text.bytes().all(|it| it.is_ascii_hexdigit()) && text.len() <= most_digits;
    u32::from_str_radix(text, 16).ok().filter(|_| is_number)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_are_read_and_checked() {
        let day = DateTime::midnight(1995, 12, 9).unwrap();
        assert_eq!(parse_date("1995-12-09"), Ok(day));
        assert_eq!(
            parse_date("1995-12-09T18:30"),
            Ok(day.at(18, 30, 0, 0).unwrap())
        );
        for text in [
            "",
            "1995",
            "1995-13-01",
            "1979-01-01",
            "1995-02-30",
            "1995-12-09T25:00",
        ] {
            assert!(parse_date(text).is_err(), "{text}");
        }
    }

    #[test]
    fn only_lone_line_ends_change() {
        assert_eq!(with_dos_lines(b"a\nb\r\nc"), b"a\r\nb\r\nc");
    }

    #[test]
    fn addresses_can_be_written_in_several_ways() {
        let mut pc = Pc::default();
        pc.load(Name::parse("a.com").unwrap(), &[0x90], "").unwrap();
        pc.cpu.set_bx(0x200);
        pc.cpu.registers[6] = 0x1_0000;
        for (text, linear) in [
            ("0742:0100", 0x7520),
            ("cs:100", 0x7520),
            ("100", 0x7520),
            ("$7520", 0x7520),
            ("ds:bx", 0x7620),
            ("BX", 0x7620),
            ("cs:ip", 0x7520),
            ("$84", 0x84),
            ("$100000", 0x10_0000),
            ("ds:ebx", 0x7620),
        ] {
            assert_eq!(place(&pc, text).map(Address::linear), Ok(linear), "{text}");
        }
        for text in [
            "",
            "0742:",
            ":",
            "xyz",
            "$",
            "$123456789",
            "12345",
            "+5",
            "ds:esi",
            "0008:00000151",
        ] {
            assert!(place(&pc, text).is_err(), "{text}");
        }
    }
}
