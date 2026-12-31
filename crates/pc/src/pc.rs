//! The machine.

use alloc::collections::VecDeque;
use alloc::vec::Vec;
use core::fmt;

use emu6502_x86::{Cpu, Instruction, Mnemonic, Operand, Tick};

use crate::dos::Otherwise;
use crate::remembered::Remembered;
use crate::{Address, Dos, DosError, Drive, Memory, Pages, Request, MEMORY};

/// The segment where the BIOS is. Interrupt `n` leads to offset `n`, unless a program changes
/// that.
pub const BIOS_SEGMENT: u16 = 0xF000;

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
    /// 8 MB of memory. DOS programs reach the first 1 MB of it.
    pub memory: Memory,
    /// The files that programs can use.
    pub drive: Drive,
    /// What DOS keeps track of.
    pub dos: Dos,
    /// Keys that were pressed, and that no program has read yet.
    pub keyboard: VecDeque<u8>,
    /// All that was printed, as a PC's letters. See [`text`](crate::text).
    pub printed: Pages,
    /// How fast the PC's clock goes.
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
    /// An instruction couldn't be done, and the program has no routine for that.
    Fault {
        /// The interrupt that the processor called about it.
        interrupt: u8,
        /// The instruction.
        at: Address,
    },
    /// The program is about to enter protected mode, which isn't emulated yet.
    ProtectedMode {
        /// The instruction that would do it.
        at: Address,
    },
    /// The processor couldn't even call the routine for what went wrong. A real PC restarts.
    Shutdown,
    /// The processor waits for an interrupt, and nothing here sends any yet.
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
            Self::ProtectedMode { at } => {
                write!(
                    f,
                    "the program enters protected mode at {at}, which isn't there yet"
                )
            }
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
    /// Called the routine for this interrupt, because an instruction couldn't be done or the trap
    /// flag is set.
    Interrupted(u8),
    /// Did what the program asked of DOS or the BIOS, or told it why not. Then it returned to the
    /// program.
    Answered(Request, Result<(), DosError>),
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
            drive: Drive::default(),
            dos: Dos::default(),
            keyboard: VecDeque::new(),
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
    /// asked of DOS.
    #[inline]
    pub fn tick(&mut self) -> Event {
        self.tick_by_kind().0
    }

    /// The same, and what kind of instruction it was, which only a debugger needs.
    #[inline(always)]
    pub(crate) fn tick_by_kind(&mut self) -> (Event, Flow) {
        if let Some(stop) = self.stopped {
            return (Event::Stopped(stop), Flow::Other);
        }
        if let Some(request) = self.arrived() {
            return (self.serve(request), Flow::Return);
        }
        let line = self.remembered.next(&self.cpu, &mut self.memory);
        let flow = line.map_or(Flow::Other, |line| Flow::of(line.mnemonic));
        let done = self.cpu.tick_with(&mut self.memory, line);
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
            Tick::Halted => self.stop(Stop::Halted),
            Tick::Stopped(emu6502_x86::Stop::Shutdown) => self.stop(Stop::Shutdown),
            Tick::Stopped(emu6502_x86::Stop::ProtectedMode) => {
                let at = self.next_address();
                self.stop(Stop::ProtectedMode { at })
            }
        };
        (event, flow)
    }

    fn stop(&mut self, stop: Stop) -> Event {
        self.stopped = Some(stop);
        Event::Stopped(stop)
    }

    #[cold]
    #[inline(never)]
    fn serve(&mut self, request: Request) -> Event {
        let how = match self.answer(request) {
            Ok(()) => Ok(()),
            Err(Otherwise::Failed(error)) => Err(error),
            Err(Otherwise::Waits) => return Event::Waiting(request),
            Err(Otherwise::Stops(stop)) => return self.stop(stop),
            Err(Otherwise::Unknown) => {
                let at = self.asked_from();
                return self.stop(Stop::Unknown { request, at });
            }
        };
        // Now the `IRET` that is there.
        self.cpu.tick(&mut self.memory);
        self.steps += 1;
        Event::Answered(request, how)
    }

    /// The request whose routine the processor has got to, if it is at one.
    #[inline(always)]
    pub fn arrived(&self) -> Option<Request> {
        if self.cpu.segments[1].base != (BIOS_SEGMENT as u32) << 4 || self.cpu.ip > 0xFF {
            return None;
        }
        Some(self.request(self.cpu.ip as u8))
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
    /// BIOS.
    pub fn next_request(&self) -> Option<Request> {
        let line = self.next_instruction();
        let interrupt = match (line.mnemonic, line.operands[0]) {
            (Mnemonic::Interrupt, Operand::Number(interrupt, _)) => interrupt as u8,
            _ => return self.arrived(),
        };
        let entry = interrupt as u32 * 4;
        let leads_to = (
            self.memory.peek_word(entry),
            self.memory.peek_word(entry + 2),
        );
        (leads_to == (interrupt as u16, BIOS_SEGMENT)).then(|| self.request(interrupt))
    }

    /// Run until something other than plain instructions happens, for at most this many ticks.
    /// Returns what happened, or `None` if nothing did.
    ///
    /// Requests that DOS answered don't count. A [`Debugger`](crate::Debugger) can pause for
    /// those.
    pub fn run(&mut self, ticks: u64) -> Option<Event> {
        let end = self.cpu.ticks.saturating_add(ticks);
        while self.cpu.ticks < end {
            let event = self.tick();
            if matches!(event, Event::Waiting(_) | Event::Stopped(_)) {
                return Some(event);
            }
        }
        None
    }

    /// Where the next instruction is, as a program would name it.
    pub fn next_address(&self) -> Address {
        Address {
            segment: self.cpu.cs(),
            offset: self.cpu.ip as u16,
        }
    }

    /// The next instruction.
    pub fn next_instruction(&self) -> Instruction {
        self.cpu
            .next_instruction(|address| self.memory.peek(address))
    }

    /// The instruction at any address.
    pub fn instruction_at(&self, address: Address) -> Instruction {
        Instruction::read(address.offset as u32, |offset| {
            self.memory
                .peek((address.segment as u32) * 16 + (offset & 0xFFFF))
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
            } else if piece.segment == self.memory.peek_word(environment) {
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
