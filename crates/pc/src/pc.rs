//! The machine.

use alloc::collections::{BTreeSet, VecDeque};
use alloc::vec::Vec;
use core::fmt;

use emu6502_x86::{Bus, Cpu, Flags, Instruction, Mnemonic, Operand, Rights, Segment, Size, Tick};

use crate::bios::Bios;
use crate::board::{board, is_video};
use crate::dos::Otherwise;
use crate::remembered::Remembered;
use crate::timer::rescale;
use crate::{
    Address, Dos, DosError, Drive, Interrupts, Key, Keyboard, Memory, Pages, Picture, Request,
    Timer, Video, MEMORY,
};

/// The segment where the BIOS is. Interrupt `n` leads to offset `n`, and those that nothing uses
/// all lead to `FF`, unless a program changes that.
pub const BIOS_SEGMENT: u16 = 0xF000;

/// Where the interrupts that nothing uses lead.
const NOTHING: u8 = 0xFF;

/// Where an interrupt leads at first, in the BIOS's segment. On a real PC too, those that
/// nothing uses share one address. That is how a program finds one that is free.
pub(crate) const fn routine_of(interrupt: u8) -> u8 {
    match interrupt {
        0x60..=0x66 | 0x68..=0x6F | 0x78..=0xFF => NOTHING,
        _ => interrupt,
    }
}

/// How many instructions a PC runs in a second unless an app says otherwise, about as many as a
/// fast 486.
const TICKS_PER_SECOND: u64 = 20_000_000;

/// A PC with DOS.
///
/// Load a program with [`Pc::load`] and call [`Pc::tick`]. Everything is public, and may be
/// changed between ticks. Copies share what is the same, so keeping many is cheap.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pc {
    /// The processor.
    pub cpu: Cpu,
    /// 16 MB of memory. In real mode, programs reach the first 1 MB of it.
    pub memory: Memory,
    /// The video card.
    pub video: Video,
    /// The timer.
    pub timer: Timer,
    /// The chip that passes interrupts from the others to the processor.
    pub interrupts: Interrupts,
    /// The keyboard.
    pub keyboard: Keyboard,
    /// The ports that a program tried and that nothing answers, such as those of a sound card.
    pub tried_ports: BTreeSet<u16>,
    /// What the BIOS keeps track of beside its notes in memory.
    pub bios: Bios,
    /// The files that programs can use.
    pub drive: Drive,
    /// What DOS keeps track of.
    pub dos: Dos,
    /// Characters that an app typed with [`Pc::type_text`], and that no program has read yet.
    pub typed: VecDeque<u8>,
    /// All that was printed through DOS or the BIOS, as a PC's letters. See
    /// [`text`](crate::text).
    pub printed: Pages,
    /// How fast the PC's clock goes. Once a program runs, change it with
    /// [`set_speed`](Self::set_speed).
    pub ticks_per_second: u64,
    /// Why it can't go on, once it can't. Clear it to try all the same.
    pub stopped: Option<Stop>,
    /// How many steps it ran. A step is an instruction, and all rounds of one that repeats count
    /// as one.
    pub steps: u64,
    /// Whether it is partway through an instruction that repeats.
    pub repeats: bool,
    /// Only for speed.
    remembered: Remembered,
}

/// Why a PC can't go on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stop {
    /// The program ended, with this code. 0 usually means that all went well.
    Finished {
        /// The code.
        code: u8,
    },
    /// The program asked for something that isn't there.
    Unknown {
        /// What it asked for.
        request: Request,
        /// The instruction that asked.
        at: Address,
    },
    /// The program asked for a mode of the screen that isn't there.
    NoMode {
        /// Its number.
        mode: u8,
        /// The instruction that asked.
        at: Address,
    },
    /// An instruction couldn't be done, and the program has no routine for that.
    Fault {
        /// The interrupt that the processor called about it.
        interrupt: u8,
        /// The instruction.
        at: Address,
    },
    /// The program, which is in protected mode, has the processor switch to another task. That isn't
    /// emulated, and DOS programs hardly ever do it.
    Task {
        /// The instruction that did it, or that an interrupt came before.
        at: Address,
    },
    /// The program switches to virtual 8086 mode, which is for running real-mode programs under
    /// protection. That isn't emulated either.
    Virtual {
        /// The instruction that did it, or that an interrupt came before.
        at: Address,
    },
    /// The processor couldn't even call the routine for what went wrong. A real PC restarts.
    Shutdown,
    /// The processor waits for an interrupt, and none can come.
    Halted,
    /// The program waits for a key, and what it was given to read has ended.
    NoMoreInput,
}

impl fmt::Display for Stop {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Finished { code } => write!(f, "the program ended with code {code}"),
            Self::Unknown { request, at } => {
                write!(f, "the program asked for {request}")?;
                if let Some(name) = request.name() {
                    write!(f, " ({name})")?;
                }
                write!(f, " at {at}, which isn't there yet")
            }
            Self::NoMode { mode, at } => write!(
                f,
                "the program asked for screen mode {mode:02X} at {at}, which isn't there"
            ),
            Self::Fault { interrupt, at } => {
                let what = match interrupt {
                    5 => "found a number that is out of its bounds",
                    6 => "isn't one that a 386 has",
                    7 => "is for a math chip, which isn't there",
                    12 => "goes past the end of the stack's segment",
                    13 => "goes past the end of a segment",
                    _ => "couldn't be done",
                };
                write!(f, "the instruction at {at} {what}")
            }
            Self::Task { at } => write!(
                f,
                "the program switches to another task at {at}, which isn't there yet"
            ),
            Self::Virtual { at } => write!(
                f,
                "the program switches to virtual 8086 mode at {at}, which isn't there yet"
            ),
            Self::Shutdown => {
                f.write_str("the stack or the interrupts are so damaged that a PC would restart")
            }
            Self::Halted => f.write_str("the program waits for an interrupt, and none will come"),
            Self::NoMoreInput => f.write_str("the program wants more input, and there is none"),
        }
    }
}

/// What one tick did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Event {
    /// Ran an instruction, or its last round.
    Done,
    /// Ran one round of an instruction that repeats. The next tick runs another.
    Repeats,
    /// Called the routine for this interrupt, because a chip asked for it, an instruction couldn't
    /// be done or the trap flag is set.
    Interrupted(u8),
    /// Did what the program asked of DOS or the BIOS, or told it why not. Then it returned to the
    /// program.
    Answered(Request, Result<(), DosError>),
    /// Let time pass, as the program or the processor waits for something. No instruction ran.
    Idle,
    /// Nothing: the program waits for this to have a key.
    Waiting(Request),
    /// Nothing: it can't go on.
    Stopped(Stop),
}

/// What an instruction does to the order in which others run.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Flow {
    Other,
    NearCall,
    FarCall,
    Interrupt,
    Return,
}

impl Flow {
    #[inline(always)]
    pub(crate) fn of(mnemonic: Mnemonic) -> Self {
        match mnemonic {
            Mnemonic::Call => Self::NearCall,
            Mnemonic::CallFar => Self::FarCall,
            Mnemonic::Interrupt
            | Mnemonic::InterruptOne
            | Mnemonic::InterruptThree
            | Mnemonic::InterruptOverflow => Self::Interrupt,
            Mnemonic::Return | Mnemonic::ReturnFar | Mnemonic::ReturnInterrupt => Self::Return,
            _ => Self::Other,
        }
    }
}

/// A part of memory, by what it is for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Region {
    /// What it is for.
    pub name: &'static str,
    /// Its first address.
    pub start: u32,
    /// Its last address.
    pub end: u32,
}

impl Region {
    /// Whether an address is in this area.
    pub fn contains(&self, address: u32) -> bool {
        (self.start..=self.end).contains(&address)
    }
}

impl Default for Pc {
    fn default() -> Self {
        Self {
            cpu: Cpu::new(),
            memory: Memory::default(),
            video: Video::default(),
            timer: Timer::new(TICKS_PER_SECOND),
            interrupts: Interrupts::default(),
            keyboard: Keyboard::default(),
            tried_ports: BTreeSet::new(),
            bios: Bios::default(),
            drive: Drive::default(),
            dos: Dos::default(),
            typed: VecDeque::new(),
            printed: Pages::default(),
            ticks_per_second: TICKS_PER_SECOND,
            stopped: None,
            steps: 0,
            repeats: false,
            remembered: Remembered::default(),
        }
    }
}

impl Pc {
    /// Run one instruction, or one round of one that repeats. Or do one thing that the program
    /// asked of DOS, or call the routine for an interrupt.
    ///
    /// If the program waits, all the time until the next interrupt passes at once.
    #[inline]
    pub fn tick(&mut self) -> Event {
        self.tick_by_kind(u64::MAX).0
    }

    /// The same, and what kind of instruction it was, which only a debugger needs. If the program
    /// waits, time passes up to the tick `end` at most.
    #[inline(always)]
    pub(crate) fn tick_by_kind(&mut self, end: u64) -> (Event, Flow) {
        if let Some(stop) = self.stopped {
            return (Event::Stopped(stop), Flow::Other);
        }
        let now = self.cpu.ticks;
        // An instruction that repeats is finished first.
        if (now >= self.timer.next || now >= self.keyboard.next || self.interrupts.asked != 0)
            && !self.repeats
        {
            if let Some(event) = self.hear_chips() {
                return (event, Flow::Other);
            }
        }
        if self.cpu.halted {
            return (self.wait_halted(end), Flow::Other);
        }
        if let Some(request) = self.arrived() {
            let event = self.serve(request, end);
            let flow = match event {
                Event::Answered(..) => Flow::Return,
                _ => Flow::Other,
            };
            return (event, flow);
        }
        let mut board = board!(self);
        let line = self.remembered.next(&mut self.cpu, &mut board);
        let flow = line.map_or(Flow::Other, |line| Flow::of(line.mnemonic));
        let done = self.cpu.tick_with(&mut board, line);
        self.repeats = done == Tick::Repeats;
        let event = match done {
            Tick::Done => {
                self.steps += 1;
                Event::Done
            }
            Tick::Repeats => Event::Repeats,
            Tick::Interrupted(interrupt) => {
                self.steps += 1;
                Event::Interrupted(interrupt)
            }
            // It only gets here if an app halted it by hand in between.
            Tick::Halted => Event::Idle,
            Tick::Stopped(stop) => self.stop_as(stop),
        };
        (event, flow)
    }

    /// Stop because the processor did.
    #[cold]
    fn stop_as(&mut self, stop: emu6502_x86::Stop) -> Event {
        let at = self.next_address();
        self.stop(match stop {
            emu6502_x86::Stop::Shutdown => Stop::Shutdown,
            emu6502_x86::Stop::Task => Stop::Task { at },
            emu6502_x86::Stop::Virtual => Stop::Virtual { at },
        })
    }

    fn stop(&mut self, stop: Stop) -> Event {
        self.stopped = Some(stop);
        Event::Stopped(stop)
    }

    /// Find out which chips have something new, and call the routine for the most important
    /// one, if the program lets it.
    #[cold]
    #[inline(never)]
    fn hear_chips(&mut self) -> Option<Event> {
        let (now, rate) = (self.cpu.ticks, self.ticks_per_second);
        if self.timer.take(now, rate) {
            self.interrupts.ask(0);
        }
        if self.keyboard.take(now, rate) {
            self.interrupts.ask(1);
        }
        if !self.cpu.accepts_interrupts() {
            return None;
        }
        let interrupt = self.interrupts.take()?;
        let mut board = board!(self);
        if let Err(stop) = self.cpu.interrupt(&mut board, interrupt) {
            return Some(self.stop_as(stop));
        }
        self.cpu.ticks += 1;
        self.steps += 1;
        Some(Event::Interrupted(interrupt))
    }

    /// Let time pass until something may happen, and call its routine if there is one. No
    /// further than to the tick `end`.
    fn wait(&mut self, end: u64) -> Event {
        let now = self.cpu.ticks;
        let next = self.timer.next.min(self.keyboard.next).min(end);
        self.cpu.ticks = next.max(now + 1);
        self.hear_chips().unwrap_or(Event::Idle)
    }

    /// The processor waits for an interrupt.
    #[cold]
    #[inline(never)]
    fn wait_halted(&mut self, end: u64) -> Event {
        let timer_comes = self.timer.next != u64::MAX && self.interrupts.hears(0);
        let key_comes = self.keyboard.is_live || self.keyboard.next != u64::MAX;
        let wakes = timer_comes || key_comes && self.interrupts.hears(1);
        if !self.cpu.flags.has(Flags::INTERRUPTS) || !wakes {
            return self.stop(Stop::Halted);
        }
        // Without a timer, the next key is all there is to wait for.
        self.wait(end.min(self.cpu.ticks.saturating_add(self.ticks_per_second)))
    }

    #[cold]
    #[inline(never)]
    fn serve(&mut self, request: Request, end: u64) -> Event {
        let how = match self.answer(request) {
            Ok(()) => Ok(()),
            Err(Otherwise::Failed(error)) => Err(error),
            Err(Otherwise::Waits) => return Event::Waiting(request),
            Err(Otherwise::WaitsForKey) if !self.keyboard.is_live => {
                return Event::Waiting(request)
            }
            // It will be asked again after the next interrupt.
            Err(Otherwise::WaitsForKey) => return self.wait_in_bios(end),
            Err(Otherwise::WaitsUntil(tick)) => return self.wait_in_bios(end.min(tick)),
            Err(Otherwise::GoesOn(offset)) => {
                self.cpu.ip = offset as u32;
                self.cpu.ticks += 1;
                self.steps += 1;
                return Event::Done;
            }
            Err(Otherwise::Stops(stop)) => return self.stop(stop),
            Err(Otherwise::Unknown) => {
                let at = self.asked_from();
                return self.stop(Stop::Unknown { request, at });
            }
        };
        // Now the `IRET` that is there.
        let mut board = board!(self);
        self.cpu.tick(&mut board);
        self.steps += 1;
        Event::Answered(request, how)
    }

    /// Let time pass while the program waits for the BIOS or DOS.
    fn wait_in_bios(&mut self, end: u64) -> Event {
        // A program can count on interrupts coming while it waits.
        self.cpu.flags.set(Flags::INTERRUPTS, true);
        self.wait(end.min(self.cpu.ticks.saturating_add(self.ticks_per_second)))
    }

    /// Have a key go down. The program is interrupted, and finds the key's number at port 60h.
    /// Unless it handles that itself, the BIOS keeps what the key types.
    ///
    /// Set [`Keyboard::is_live`] for programs that wait for a key.
    pub fn press(&mut self, key: Key) {
        self.keyboard.press(key);
    }

    /// Let go of a key.
    pub fn release(&mut self, key: Key) {
        self.keyboard.release(key);
    }

    /// Have the PC run this many ticks in a second from now on. The time in it goes on from where
    /// it is, and so does everything that waits for some moment.
    ///
    /// That needs new numbers for all of those, and for [`Cpu::ticks`] too. If you keep a
    /// [`History`](crate::History), call its [`changed`](crate::History::changed).
    pub fn set_speed(&mut self, ticks_per_second: u64) {
        let (old, new) = (self.ticks_per_second.max(1), ticks_per_second.max(1));
        self.ticks_per_second = new;
        self.timer.rescale(old, new);
        let waits = self.bios.waits_until.values_mut();
        let set = self.dos.set.iter_mut().map(|(_, tick)| tick);
        let ticks = [&mut self.cpu.ticks, &mut self.keyboard.next];
        for tick in ticks.into_iter().chain(waits).chain(set) {
            *tick = rescale(*tick, old, new);
        }
    }

    /// What the screen shows now.
    pub fn picture(&self) -> Picture {
        let pictures = self.video.pictures(self.cpu.ticks, self.ticks_per_second);
        self.video.picture(pictures)
    }

    /// Where an address that the program uses really is in memory, or `None` if its page isn't
    /// there.
    ///
    /// Only a program in protected mode that has switched pages on uses other addresses. All
    /// others get the same one back, or one that is 1 MB lower if [line 20](Memory::wraps) is off.
    /// Every address that other methods of the PC and its debugger take is one that the program
    /// uses. [`memory`](Self::memory) has the others.
    #[inline(always)]
    pub fn physical(&self, address: u32) -> Option<u32> {
        if !self.cpu.has_pages() {
            return Some(self.memory.resolve(address));
        }
        let at = self
            .cpu
            .physical(address, |address| self.memory.peek(address))?;
        Some(self.memory.resolve(at))
    }

    /// Look at a byte, in memory or on the video card, without changing anything. Where there is
    /// nothing, every bit is 1.
    pub fn peek(&self, address: u32) -> u8 {
        let Some(at) = self.physical(address) else {
            return 0xFF;
        };
        if is_video(at) {
            self.video.peek(at)
        } else {
            self.memory.peek(at)
        }
    }

    /// Look at two bytes, the low one first.
    pub fn peek_word(&self, address: u32) -> u16 {
        u16::from_le_bytes([self.peek(address), self.peek(address.wrapping_add(1))])
    }

    /// Change a byte, in memory, on the video card or even in the BIOS. Nothing else notices.
    pub fn poke(&mut self, address: u32, value: u8) {
        let Some(at) = self.physical(address) else {
            return;
        };
        if is_video(at) {
            self.video.poke(at, value);
        } else {
            self.memory.poke(at, value);
        }
    }

    /// Change two bytes, the low one first.
    pub fn poke_word(&mut self, address: u32, value: u16) {
        self.poke_all(address, &value.to_le_bytes());
    }

    /// Change several bytes in a row.
    pub fn poke_all(&mut self, address: u32, bytes: &[u8]) {
        for (offset, byte) in bytes.iter().enumerate() {
            self.poke(address.wrapping_add(offset as u32), *byte);
        }
    }

    /// Read a byte as a program does, with all that this changes on the video card.
    pub fn bus_read(&mut self, address: u32) -> u8 {
        match self.physical(address) {
            Some(at) => board!(self, Some(address)).read(at),
            None => 0xFF,
        }
    }

    /// Read two bytes as a program does.
    pub fn bus_read_word(&mut self, address: u32) -> u16 {
        if self.cpu.has_pages() {
            let high = address.wrapping_add(1);
            return u16::from_le_bytes([self.bus_read(address), self.bus_read(high)]);
        }
        board!(self).read_word(address)
    }

    /// Write a byte as a program does. The BIOS keeps what it has.
    pub fn bus_write(&mut self, address: u32, value: u8) {
        if let Some(at) = self.physical(address) {
            board!(self, Some(address)).write(at, value);
        }
    }

    /// Write two bytes as a program does.
    pub fn bus_write_word(&mut self, address: u32, value: u16) {
        if self.cpu.has_pages() {
            let [low, high] = value.to_le_bytes();
            self.bus_write(address, low);
            self.bus_write(address.wrapping_add(1), high);
            return;
        }
        board!(self).write_word(address, value);
    }

    /// Read a port as a program does.
    pub fn input(&mut self, port: u16) -> u8 {
        board!(self).input(port)
    }

    /// Write to a port as a program does.
    pub fn output(&mut self, port: u16, value: u8) {
        board!(self).output(port, value);
    }

    /// The request whose routine the processor has got to, if it is at one.
    #[inline(always)]
    pub fn arrived(&self) -> Option<Request> {
        let is_there = self.cpu.segments[1].base == (BIOS_SEGMENT as u32) << 4
            && self.cpu.ip <= 0xFF
            && !self.cpu.is_protected();
        if !is_there {
            return None;
        }
        let interrupt = match self.cpu.ip as u8 {
            NOTHING => self.called_from_program(),
            interrupt => interrupt,
        };
        Some(self.request(interrupt))
    }

    /// Which of the interrupts that share a routine led there. The instruction that called it
    /// knows.
    #[cold]
    fn called_from_program(&self) -> u8 {
        let from = self.asked_from();
        let is_call = self.peek(from.linear()) == 0xCD;
        let interrupt = self.peek(from.plus(1).linear());
        if is_call && routine_of(interrupt) == NOTHING {
            interrupt
        } else {
            NOTHING
        }
    }

    fn request(&self, interrupt: u8) -> Request {
        let request = Request {
            interrupt,
            number: self.cpu.ah(),
        };
        Request {
            number: if request.has_number() {
                request.number
            } else {
                0
            },
            ..request
        }
    }

    /// What the next instruction asks for, if it is an `INT` that leads straight to DOS or the
    /// BIOS. One in protected mode leads to the program's own routine instead.
    pub fn next_request(&self) -> Option<Request> {
        if self.cpu.is_protected() {
            return None;
        }
        let line = self.next_instruction();
        let interrupt = match (line.mnemonic, line.operands[0]) {
            (Mnemonic::Interrupt, Operand::Number(interrupt, _)) => interrupt as u8,
            _ => return self.arrived(),
        };
        let entry = interrupt as u32 * 4;
        let leads_to = (self.peek_word(entry), self.peek_word(entry + 2));
        (leads_to == (routine_of(interrupt) as u16, BIOS_SEGMENT)).then(|| self.request(interrupt))
    }

    /// Run until something other than plain instructions happens, for at most this many ticks.
    /// Returns what happened, or `None` if nothing did.
    ///
    /// Requests that DOS answered don't count. A [`Debugger`](crate::Debugger) can pause for
    /// those.
    pub fn run(&mut self, ticks: u64) -> Option<Event> {
        let end = self.cpu.ticks.saturating_add(ticks);
        while self.cpu.ticks < end {
            let event = self.tick_by_kind(end).0;
            if matches!(event, Event::Waiting(_) | Event::Stopped(_)) {
                return Some(event);
            }
        }
        None
    }

    /// The segment that a number stands for now. In real mode, every number is one. In protected
    /// mode the processor's tables say, and `None` means that they have none for it. If a segment
    /// register has that number, it is what the program loaded into that.
    pub fn segment(&self, selector: u16) -> Option<Segment> {
        let mut loaded = self.cpu.segments.iter();
        if let Some(segment) = loaded.find(|it| it.selector == selector && it.rights.is_segment()) {
            return Some(*segment);
        }
        if !self.cpu.is_protected() {
            return Some(Segment {
                selector,
                base: (selector as u32) << 4,
                limit: 0xFFFF,
                rights: Rights::REAL_MODE,
            });
        }
        let entry = self
            .cpu
            .descriptor(selector, |address| self.peek(address))?;
        entry.rights().is_segment().then(|| entry.segment(selector))
    }

    /// Continue at an address. If its number [isn't a segment](Self::segment) now, or that ends
    /// before the address, this changes nothing and returns `false`.
    #[must_use]
    pub fn jump_to(&mut self, to: Address) -> bool {
        let segment = self.segment(to.segment).filter(|it| to.offset <= it.limit);
        if let Some(segment) = segment {
            self.cpu.segments[1] = segment;
            self.cpu.ip = to.offset;
            self.cpu.halted = false;
        }
        segment.is_some()
    }

    /// Where the next instruction is, as a program would name it.
    pub fn next_address(&self) -> Address {
        Address::in_segment(&self.cpu.segments[1], self.cpu.ip)
    }

    /// The next instruction.
    pub fn next_instruction(&self) -> Instruction {
        self.cpu.next_instruction(|address| self.peek(address))
    }

    /// The instruction at any address.
    pub fn instruction_at(&self, address: Address) -> Instruction {
        let size = if address.is_wide {
            Size::Dword
        } else {
            Size::Word
        };
        Instruction::read(address.offset, size, |offset| {
            let distance = offset.wrapping_sub(address.offset);
            // In protected mode, a segment can be longer than 16-bit code usually reaches.
            let linear = match self.cpu.is_protected() {
                true => address.linear().wrapping_add(distance),
                false => address.plus(distance).linear(),
            };
            self.peek(linear)
        })
    }

    /// What memory is for, in order. The parts that DOS gave out follow the program as it asks
    /// for more or gives some back.
    pub fn regions(&self) -> Vec<Region> {
        let area = |name, start, end| Region { name, start, end };
        let mut regions = Vec::from([
            area("Interrupts", 0, 0x3FF),
            area("BIOS notes", 0x400, 0x4FF),
        ]);
        let mut add = |name, start: u32, len: u32| {
            if len > 0 {
                regions.push(area(name, start, start + len - 1));
            }
        };
        for piece in self.pieces() {
            let (start, len) = (piece.segment as u32 * 16, piece.size as u32 * 16);
            add("DOS notes", start - 16, 16);
            let environment = self.dos.program as u32 * 16 + 0x2C;
            if piece.owner == 0 {
                add("Free", start, len);
            } else if piece.segment == self.dos.program {
                let notes = len.min(0x100);
                add("Notes about the program", start, notes);
                add("Program", start + notes, len - notes);
            } else if piece.segment == self.peek_word(environment) {
                add("Environment", start, len);
            } else {
                add("Asked for", start, len);
            }
        }
        regions.extend([
            area("Screen", 0xA_0000, 0xB_FFFF),
            area("BIOS", 0xF_0000, 0xF_FFFF),
            area("Above 1 MB", 0x10_0000, MEMORY as u32 - 1),
        ]);
        regions
    }
}
