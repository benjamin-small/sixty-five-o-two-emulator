//! What DOS and the BIOS do for a program, in Rust.
//!
//! A program asks with an `INT` instruction. Where that leads, the PC calls
//! [`answer`](Pc::answer) here, and then runs the `IRET` that is there.

use alloc::collections::VecDeque;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt;

use emu6502_x86::Tick;

use crate::board::board;
use crate::{Address, DateTime, Drive, Pages, Pc, Request, Stop};

mod files;
mod memory;
pub(crate) mod records;

pub use files::{Kind, OpenFile};
pub use memory::Piece;
pub(crate) use memory::{END, FIRST};

/// Why DOS couldn't do something. The numbers are the ones that programs get in AX.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(missing_docs)] // Each says what it is, and `Display` says it in words.
pub enum DosError {
    BadRequest = 1,
    FileNotFound = 2,
    PathNotFound = 3,
    TooManyFiles = 4,
    AccessDenied = 5,
    BadHandle = 6,
    MemoryDamaged = 7,
    NotEnoughMemory = 8,
    BadPiece = 9,
    BadMode = 12,
    BadDrive = 15,
    NoMoreFiles = 18,
    FileExists = 80,
}

impl fmt::Display for DosError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::BadRequest => "there is no such request",
            Self::FileNotFound => "there is no such file",
            Self::PathNotFound => "there is no such folder",
            Self::TooManyFiles => "too many files are open",
            Self::AccessDenied => "that isn't allowed",
            Self::BadHandle => "that handle isn't open",
            Self::MemoryDamaged => "DOS's notes about memory are damaged",
            Self::NotEnoughMemory => "there isn't enough memory",
            Self::BadPiece => "no part of memory starts there",
            Self::BadMode => "files can't be opened that way",
            Self::BadDrive => "there is no such drive",
            Self::NoMoreFiles => "there are no more files",
            Self::FileExists => "there already is such a file",
        })
    }
}

impl core::error::Error for DosError {}

/// How a request can end, other than by being done.
pub(crate) enum Otherwise {
    /// DOS can't do it, and tells the program.
    Failed(DosError),
    /// There is no such request here.
    Unknown,
    /// It needs something that only the app can give. It will be asked again.
    Waits,
    /// It needs a key that nobody has pressed yet. It will be asked again.
    WaitsForKey,
    /// It is done at this tick. It will be asked again.
    WaitsUntil(u64),
    /// The rest is a routine at this offset in the BIOS.
    GoesOn(u16),
    /// The program can't go on.
    Stops(Stop),
}

impl From<DosError> for Otherwise {
    fn from(error: DosError) -> Self {
        Self::Failed(error)
    }
}

/// Places in the notes about a program: where to go when it ends, and which program started it.
/// One that was started from outside has itself there.
const ON_END: u32 = 0x0A;
const PARENT: u32 = 0x16;

pub(crate) type Answer = Result<(), Otherwise>;

/// What DOS keeps track of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dos {
    /// The program that is running, as the segment of its first 256 bytes, where DOS keeps notes
    /// about it.
    pub program: u16,
    /// Where DOS puts files that it found, and the records of files opened by a block.
    pub transfer: Address,
    /// The files and devices that are open. Several handles can be for the same one.
    pub open: Vec<Option<OpenFile>>,
    /// For each handle, its place in [`open`](Self::open).
    pub handles: Vec<Option<usize>>,
    /// The date and time when the PC started. Time goes on from there as it runs.
    pub started: DateTime,
    /// The date and time that a program set, and at which tick.
    pub set: Option<(DateTime, u64)>,
    /// The rest of a line that was typed, for the next read.
    pub line: VecDeque<u8>,
    /// What was typed of a line whose end hasn't come yet.
    pub unfinished: Vec<u8>,
    /// The number of a key such as an arrow, which a program reads after a 0.
    pub rest_of_key: Option<u8>,
    /// Whether it has dropped earlier keys for a request that still waits for a new one.
    pub forgot_keys: bool,
    /// Whether keys are printed as programs read them. An app whose own window shows them
    /// already can turn it off.
    pub echoes: bool,
    /// The character that starts an option, which programs can change. `/` at first.
    pub option: u8,
    /// Whether programs asked for Ctrl+C to be looked for more often. Only remembered.
    pub checks_break: bool,
    /// Whether programs asked for what is written to be checked. Only remembered.
    pub verifies: bool,
    /// What went wrong last.
    pub last_error: Option<DosError>,
    /// The code of the last program that ended and returned to another.
    pub last_code: u8,
}

impl Default for Dos {
    fn default() -> Self {
        let device = |kind| Some(OpenFile::new(kind));
        Self {
            program: 0,
            transfer: Address::default(),
            open: vec![device(Kind::Console), device(Kind::Nothing)],
            // For typing, printing and errors. Then for a serial port and a printer, and there
            // are none.
            handles: [Some(0), Some(0), Some(0), Some(1), Some(1)]
                .into_iter()
                .chain([None; 15])
                .collect(),
            started: DateTime::default(),
            set: None,
            line: VecDeque::new(),
            unfinished: Vec::new(),
            rest_of_key: None,
            forgot_keys: false,
            echoes: true,
            option: b'/',
            checks_break: false,
            verifies: false,
            last_error: None,
            last_code: 0,
        }
    }
}

/// Where the BIOS keeps what some requests give the address of.
pub(crate) const FAR_RETURN: u16 = 0x100;
pub(crate) const ZEROS: u16 = 0x102;
/// A jump to interrupt 30, for the far call in a program's notes.
pub(crate) const OLD_CALL: u16 = 0x110;
/// DOS's own tables. In front of them is where the first part of memory is, which is what most
/// programs want from here. The rest say that there is nothing.
pub(crate) const TABLES: u16 = 0x122;

impl Pc {
    /// The date and time in the PC, which come from how many ticks it ran.
    pub fn now(&self) -> DateTime {
        let (from, tick) = self.dos.set.unwrap_or((self.dos.started, 0));
        let ticks = self.cpu.ticks.saturating_sub(tick);
        let rate = self.ticks_per_second.max(1);
        let hundredths = ticks as u128 * 100 / rate as u128;
        from.after(hundredths as u64)
    }

    /// The two bytes on the stack that the program's flags come back from.
    fn returned_flags(&self) -> u32 {
        let sp = self.cpu.sp().wrapping_add(4);
        self.cpu.segments[2].base.wrapping_add(sp as u32)
    }

    /// Set or clear a flag for when the program goes on.
    pub(crate) fn return_flag(&mut self, bit: u16, on: bool) {
        let at = self.returned_flags();
        let flags = self.peek_word(at);
        let flags = if on { flags | bit } else { flags & !bit };
        self.bus_write_word(at, flags);
    }

    /// Do what a program asks.
    pub(crate) fn answer(&mut self, request: Request) -> Answer {
        if request.interrupt != 0x21 {
            return self.answer_other(request);
        }
        // Newer requests say with a flag whether they worked.
        let has_result = (0x38..0xFF).contains(&request.number);
        let done = self.answer_dos(request.number);
        if let Err(Otherwise::Failed(error)) = done {
            self.dos.last_error = Some(error);
            self.cpu.set_ax(error as u16);
            self.return_flag(1, true);
        } else if done.is_ok() && has_result {
            self.return_flag(1, false);
        }
        done
    }

    fn answer_other(&mut self, request: Request) -> Answer {
        match request.interrupt {
            // The processor itself calls these, when an instruction can't be done.
            0x00 => {
                self.print(b"\r\nDivide overflow\r\n");
                self.finish(0)
            }
            6 | 7 | 12 | 13 => {
                let interrupt = request.interrupt;
                let at = self.asked_from();
                Err(Otherwise::Stops(Stop::Fault { interrupt, at }))
            }
            // A number that is out of bounds, or a program that wants the screen printed.
            5 => match self.returns_to_fault(5) {
                Some(at) => Err(Otherwise::Stops(Stop::Fault { interrupt: 5, at })),
                None => Ok(()),
            },
            // Ctrl+C, and a program that ends.
            0x20 => self.finish_by_segment(),
            0x23 | 0x27 => self.finish(0),
            0x29 => {
                self.print(&[self.cpu.al()]);
                Ok(())
            }
            // Nothing happens, as on a PC where no program has replaced them. With 2F a program
            // asks whether another one is there, and no answer means no.
            0x01 | 0x03 | 0x04 | 0x1B | 0x1C | 0x28 | 0x2F => Ok(()),
            _ => self.answer_bios(request),
        }
    }

    /// The instruction that this request returns to, if all it would do is call the same
    /// interrupt again. Then the processor asked about a mistake, and not the program.
    fn returns_to_fault(&self, interrupt: u8) -> Option<Address> {
        let mut later = self.clone();
        let mut board = board!(later);
        later.cpu.tick(&mut board); // the `IRET`
        let at = later.next_address();
        let mut board = board!(later);
        let next = later.cpu.tick(&mut board);
        (next == Tick::Interrupted(interrupt)).then_some(at)
    }

    fn answer_dos(&mut self, number: u8) -> Answer {
        let al = self.cpu.al();
        match number {
            0x00 => return self.finish_by_segment(),
            0x31 | 0x4C => return self.finish(al),
            0x4D => self.cpu.set_ax(self.dos.last_code as u16),

            0x01 => {
                let key = self.take_key(self.is_console(0))?;
                self.echo(&[key]);
                self.cpu.set_al(key);
            }
            0x07 | 0x08 => {
                let key = self.take_key(self.is_console(0))?;
                self.cpu.set_al(key);
            }
            0x02 => {
                self.print(&[self.cpu.dl()]);
                self.cpu.set_al(self.cpu.dl());
            }
            0x06 if self.cpu.dl() == 0xFF => {
                let has_key = self.has_key()?;
                let key = if has_key {
                    self.take_key(self.is_console(0))?
                } else {
                    0
                };
                self.cpu.set_al(key);
                self.return_flag(1 << 6, !has_key);
            }
            0x06 => {
                self.print(&[self.cpu.dl()]);
                self.cpu.set_al(self.cpu.dl());
            }
            0x09 => {
                let mut at = self.data();
                loop {
                    let letter = self.bus_read(at.linear());
                    if letter == b'$' {
                        break;
                    }
                    self.print(&[letter]);
                    at = at.plus(1);
                    if at == self.data() {
                        break; // the whole segment has no $
                    }
                }
                self.cpu.set_al(b'$');
            }
            0x0A => self.read_line()?,
            0x0B => {
                let has_key = self.has_key()?;
                self.cpu.set_al(if has_key { 0xFF } else { 0 });
            }
            0x0C => {
                // What an app typed as text stays: it can't know when the program is ready, so
                // that is what the program waits for.
                if !self.dos.forgot_keys {
                    self.dos.rest_of_key = None;
                    self.forget_keys();
                }
                if matches!(al, 1 | 6 | 7 | 8 | 0x0A) {
                    let done = self.answer_dos(al);
                    let waits = matches!(done, Err(Otherwise::Waits | Otherwise::WaitsForKey));
                    self.dos.forgot_keys = waits;
                    return done;
                }
                self.typed.clear();
                self.dos.line.clear();
                self.cpu.set_al(0);
            }

            0x0D => {}
            0x0E => self.cpu.set_al(3),
            0x19 => self.cpu.set_al(2),
            0x0F..=0x17 | 0x21..=0x24 | 0x27..=0x29 => return self.use_block(number),
            0x1A => self.dos.transfer = self.data(),
            0x2F => {
                self.cpu.set_segment(0, self.dos.transfer.segment);
                self.cpu.set_bx(self.dos.transfer.offset as u16);
            }

            0x25 => {
                let entry = al as u32 * 4;
                self.bus_write_word(entry, self.cpu.dx());
                self.bus_write_word(entry + 2, self.cpu.ds());
            }
            0x35 => {
                let entry = al as u32 * 4;
                let offset = self.bus_read_word(entry);
                let segment = self.bus_read_word(entry + 2);
                self.cpu.set_bx(offset);
                self.cpu.set_segment(0, segment);
            }
            0x26 => {
                let [from, to] = [self.dos.program, self.cpu.dx()].map(|it| it as u32 * 16);
                for offset in 0..0x100 {
                    let byte = self.bus_read(from + offset);
                    self.bus_write(to + offset, byte);
                }
                // Where to go when that program ends is what interrupts 22 to 24 say now.
                for offset in 0..12 {
                    let byte = self.bus_read(0x22 * 4 + offset);
                    self.bus_write(to + ON_END + offset, byte);
                }
            }
            0x52 => {
                self.cpu.set_segment(0, crate::BIOS_SEGMENT);
                self.cpu.set_bx(TABLES);
            }
            0x50 => self.dos.program = self.cpu.bx(),
            0x51 | 0x62 => self.cpu.set_bx(self.dos.program),

            0x2A => {
                let now = self.now();
                self.cpu.set_cx(now.year);
                self.cpu.set_dh(now.month);
                self.cpu.set_dl(now.day);
                self.cpu.set_al(now.weekday());
            }
            0x2B => {
                let (year, month, day) = (self.cpu.cx(), self.cpu.dh(), self.cpu.dl());
                let now = self.now();
                let date = DateTime::midnight(year, month, day);
                self.set_clock(
                    date.and_then(|it| it.at(now.hour, now.minute, now.second, now.hundredths)),
                );
            }
            0x2C => {
                let now = self.now();
                self.cpu.set_ch(now.hour);
                self.cpu.set_cl(now.minute);
                self.cpu.set_dh(now.second);
                self.cpu.set_dl(now.hundredths);
            }
            0x2D => {
                let (cpu, now) = (&self.cpu, self.now());
                self.set_clock(now.at(cpu.ch(), cpu.cl(), cpu.dh(), cpu.dl()));
            }

            0x2E => self.dos.verifies = al != 0,
            0x54 => self.cpu.set_al(self.dos.verifies as u8),
            0x30 => {
                // Version 5, by nobody in particular.
                self.cpu.set_ax(0x0005);
                self.cpu.set_bx(0);
                self.cpu.set_cx(0);
            }
            0x33 => match al {
                0 => self.cpu.set_dl(self.dos.checks_break as u8),
                1 => self.dos.checks_break = self.cpu.dl() != 0,
                5 => self.cpu.set_dl(3),
                _ => return Err(Otherwise::Unknown),
            },
            0x34 => {
                self.cpu.set_segment(0, crate::BIOS_SEGMENT);
                self.cpu.set_bx(ZEROS);
            }
            0x36 if matches!(self.cpu.dl(), 0 | 3) => {
                // In parts of 32 times 512 bytes.
                let parts = |bytes: u64| (bytes / (32 * 512)) as u16;
                self.cpu.set_ax(32);
                self.cpu.set_bx(parts(self.drive.free()));
                self.cpu.set_cx(512);
                self.cpu.set_dx(parts(Drive::SIZE));
            }
            0x36 => self.cpu.set_ax(0xFFFF),
            0x37 => match al {
                0 => {
                    self.cpu.set_dl(self.dos.option);
                    self.cpu.set_al(0);
                }
                1 => {
                    self.dos.option = self.cpu.dl();
                    self.cpu.set_al(0);
                }
                _ => return Err(Otherwise::Unknown),
            },
            0x38 if self.cpu.dx() != 0xFFFF => self.describe_country(),
            0x63 if al == 0 => {
                // There are none. The list ends with two zeros.
                self.cpu.set_segment(3, crate::BIOS_SEGMENT);
                self.cpu.set_si(ZEROS);
            }
            0x59 => {
                let error = self.dos.last_error.map_or(0, |error| error as u16);
                self.cpu.set_ax(error);
                // Of what kind, what to do about it, and where it was: all unknown.
                self.cpu.set_bx(0x0D05);
                self.cpu.set_ch(1);
            }

            0x39..=0x47 | 0x4E | 0x4F | 0x56 | 0x57 | 0x5A | 0x5B | 0x67 | 0x68 => {
                return self.use_files(number)
            }
            0x48..=0x4A | 0x58 => return self.use_memory(number),
            // No DOS has that many requests, and this is its answer to all past its last. A DOS
            // extender that is there already would answer with something else.
            0xFF => self.cpu.set_al(0),
            _ => return Err(Otherwise::Unknown),
        }
        Ok(())
    }

    /// End the program whose notes are in the segment that the request came from. The oldest
    /// two ways to end count on that.
    fn finish_by_segment(&mut self) -> Answer {
        let segment = self.asked_from().segment;
        if self.peek_word(segment as u32 * 16) == 0x20CD {
            self.dos.program = segment;
        }
        self.finish(0)
    }

    /// End the program. If another one started it, that goes on, where it said it wants to.
    fn finish(&mut self, code: u8) -> Answer {
        let notes = self.dos.program as u32 * 16;
        let parent = self.peek_word(notes + PARENT);
        if parent == self.dos.program {
            return Err(Otherwise::Stops(Stop::Finished { code }));
        }
        let place = Address::real(self.cpu.ss(), self.cpu.sp());
        // The routine's own `IRET` leads there.
        for offset in 0..4 {
            let byte = self.bus_read(notes + ON_END + offset);
            self.bus_write(place.plus(offset).linear(), byte);
        }
        for offset in 0..12 {
            let byte = self.bus_read(notes + ON_END + offset);
            self.bus_write(0x22 * 4 + offset, byte);
        }
        for piece in self.pieces() {
            if piece.owner == self.dos.program {
                self.note_piece(Piece { owner: 0, ..piece });
            }
        }
        self.dos.last_code = code;
        self.dos.program = parent;
        Ok(())
    }

    /// DS:DX, where many requests find what they are about.
    fn data(&self) -> Address {
        Address::real(self.cpu.ds(), self.cpu.dx())
    }

    fn set_clock(&mut self, now: Option<DateTime>) {
        self.cpu.set_al(if now.is_some() { 0 } else { 0xFF });
        if let Some(now) = now {
            self.dos.set = Some((now, self.cpu.ticks));
        }
    }

    /// The United States', as DOS has unless told otherwise.
    fn describe_country(&mut self) {
        let mut about = [0; 34];
        for (offset, sign) in [
            (2, b'$'),
            (7, b','),
            (9, b'.'),
            (11, b'-'),
            (13, b':'),
            (22, b','),
        ] {
            about[offset] = sign;
        }
        about[16] = 2;
        // A routine that turns letters into capitals, and here leaves them.
        about[18..20].copy_from_slice(&FAR_RETURN.to_le_bytes());
        about[20..22].copy_from_slice(&crate::BIOS_SEGMENT.to_le_bytes());
        self.put(self.data(), &about);
        self.cpu.set_ax(1);
        self.cpu.set_bx(1);
    }

    /// Read bytes for a request.
    fn take(&mut self, from: Address, len: u16) -> Vec<u8> {
        let bytes = (0..len).map(|offset| self.bus_read(from.plus(offset.into()).linear()));
        bytes.collect()
    }

    /// Write what a request gives.
    fn put(&mut self, to: Address, bytes: &[u8]) {
        for (offset, &byte) in bytes.iter().enumerate() {
            self.bus_write(to.plus(offset as u32).linear(), byte);
        }
    }

    /// Print to wherever the program's text goes.
    fn print(&mut self, bytes: &[u8]) {
        // A program can close it, and then nothing hears it.
        let _ = self.write_handle(1, bytes);
    }

    /// Print what was typed. What a program reads from a file, its app hasn't shown.
    fn echo(&mut self, bytes: &[u8]) {
        if self.dos.echoes || !self.is_console(0) {
            self.print(bytes);
        } else {
            self.show_on_screen(bytes);
        }
    }

    fn has_key(&mut self) -> Result<bool, Otherwise> {
        Ok(match self.dos.at(0) {
            Some(file) if file.kind == Kind::Console => self.has_typed(),
            Some(file) if file.kind == Kind::Later => return Err(Otherwise::Waits),
            Some(file) => self.byte_at(&file.kind, file.position).is_some(),
            None => false,
        })
    }

    /// Whether something was typed that no program has read yet.
    fn has_typed(&mut self) -> bool {
        self.dos.rest_of_key.is_some() || self.first_old_key().is_some()
    }

    /// The next character that was typed. A key without one gives 0, and then its number.
    fn take_typed(&mut self) -> Option<u8> {
        if let Some(rest) = self.dos.rest_of_key.take() {
            return Some(rest);
        }
        let (letter, code) = self.take_old_key()?;
        if letter == 0 && code != 0 {
            self.dos.rest_of_key = Some(code);
        }
        Some(letter)
    }

    fn byte_at(&self, kind: &Kind, position: usize) -> Option<u8> {
        match kind {
            Kind::File(name) => self.drive.file(*name)?.contents.get(position),
            Kind::Input(contents) => contents.get(position),
            Kind::Console | Kind::Nothing | Kind::Later => None,
        }
    }

    /// The next key, or the next byte of what the program reads in place of the keyboard.
    fn take_key(&mut self, is_typed: bool) -> Result<u8, Otherwise> {
        if is_typed {
            return self.take_typed().ok_or(Otherwise::WaitsForKey);
        }
        self.has_key()?;
        let byte = self
            .dos
            .at(0)
            .and_then(|it| self.byte_at(&it.kind, it.position));
        if let Some(file) = self.dos.at_mut(0) {
            file.position += 1;
        }
        byte.ok_or(Otherwise::Stops(Stop::NoMoreInput))
    }

    /// Take a line that was typed, without what ends it. Erases what was taken back.
    /// `most` letters fit.
    fn take_line(&mut self, is_typed: bool, most: usize) -> Result<Vec<u8>, Otherwise> {
        // An app that types text gives whole lines.
        if is_typed && !self.keyboard.is_live && !self.typed.contains(&b'\r') {
            return Err(Otherwise::Waits);
        }
        // Someone may still be at it.
        let mut line = core::mem::take(&mut self.dos.unfinished);
        let mut is_first = true;
        loop {
            let key = match self.take_key(is_typed) {
                Err(Otherwise::WaitsForKey) => {
                    self.dos.unfinished = line;
                    return Err(Otherwise::WaitsForKey);
                }
                // The last line of a file may not have an end.
                Err(Otherwise::Stops(_)) if !line.is_empty() => return Ok(line),
                key => key?,
            };
            match key {
                // Arrows and their like do nothing here.
                0 if is_typed && self.dos.rest_of_key.take().is_some() => {}
                b'\r' => return Ok(line),
                // From a file, where each line ends with two.
                b'\n' if is_first => {}
                b'\n' => self.echo(b"\r\n"),
                0x08 | 0x7F => {
                    if line.pop().is_some() {
                        self.echo(b"\x08 \x08");
                    }
                }
                // A beep.
                _ if line.len() >= most => self.echo(b"\x07"),
                key => {
                    line.push(key);
                    self.echo(&[key]);
                }
            }
            is_first = false;
        }
    }

    /// Read a line into a block that starts with how much fits.
    fn read_line(&mut self) -> Answer {
        let block = self.data();
        let room = self.peek(block.linear()) as usize;
        if room == 0 {
            return Ok(());
        }
        let mut line = self.take_line(self.is_console(0), room - 1)?;
        self.echo(b"\r");
        self.put(block.plus(1), &[line.len() as u8]);
        line.push(b'\r');
        self.put(block.plus(2), &line);
        Ok(())
    }

    /// Give the program a file to read in place of what is typed, as `SORT < NAMES.TXT` does.
    pub fn redirect_input(&mut self, contents: &[u8]) {
        self.put_first(Kind::Input(Pages::from(contents)));
    }

    /// Promise the program a file to read in place of what is typed, for an app that would have
    /// to wait to know what is in it. The first request that depends on that is
    /// [`Event::Waiting`](crate::Event::Waiting). Then give it with
    /// [`redirect_input`](Self::redirect_input).
    pub fn expect_input(&mut self) {
        self.put_first(Kind::Later);
    }

    /// Have the first handle read from something else.
    fn put_first(&mut self, kind: Kind) {
        // Other handles may have been promised the same.
        let mut open = self.dos.open.iter_mut().flatten();
        if let Some(file) = open.find(|file| file.kind == Kind::Later) {
            file.kind = kind;
            return;
        }
        let index = self.dos.keep(OpenFile::new(kind));
        self.dos.handles[0] = Some(index);
    }

    /// Type text, for an app that has characters and not keys. A program gets them when it asks
    /// DOS or the BIOS for some, and not from the keyboard's own port. A line ends with `\r`, as
    /// the Enter key gives. There is no limit to how much.
    pub fn type_text(&mut self, text: &[u8]) {
        self.typed.extend(text);
    }

    /// Whether DOS requests may use what is pressed, or read a file instead.
    fn is_console(&self, handle: u16) -> bool {
        self.dos
            .at(handle)
            .is_some_and(|file| file.kind == Kind::Console)
    }

    /// The `INT` instruction that led here, going by where it returns.
    /// Only means something while [`arrived`](Pc::arrived) says that it is at a request.
    pub fn asked_from(&self) -> Address {
        let stack = Address::real(self.cpu.ss(), self.cpu.sp());
        let [offset, segment] = [0, 2].map(|at| self.peek_word(stack.plus(at).linear()));
        let back = Address::real(segment, offset);
        // When the processor calls a routine itself, it returns to the instruction at fault.
        let before = back.plus(0xFFFE);
        if self.peek(before.linear()) == 0xCD {
            before
        } else {
            back
        }
    }
}
