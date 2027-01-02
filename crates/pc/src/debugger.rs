//! Running a PC until something worth looking at happens.
//!
//! It works like the debugger of the 6502 machines, with the same words.

use alloc::collections::VecDeque;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt;

use emu6502_x86::{Instruction, Mnemonic, Operand, Size};

use crate::pc::{Flow, BIOS_SEGMENT};
use crate::{Address, Condition, Event, Pc, Request, Stop};

/// What has to happen for a breakpoint to pause the PC.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum When {
    /// An instruction there is about to run.
    Run,
    /// An instruction has read it, or DOS has for the program. Fetching the program itself
    /// doesn't count.
    Read,
    /// Something has been written to it, even the value it already had.
    Written,
    /// What is there has changed.
    Changed,
    /// The program is about to ask DOS or the BIOS for something. The breakpoint's addresses don't
    /// matter.
    Asked {
        /// The interrupt it asks with, or `None` for any. That leaves out those of the timer and
        /// the keyboard, which the program doesn't ask for.
        interrupt: Option<u8>,
        /// The number in AH, or `None` for any.
        number: Option<u8>,
    },
}

/// A reason to pause.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Breakpoint {
    /// The first address it is about, as one number.
    pub first: u32,
    /// The last one. The same as `first` for a single address.
    pub last: u32,
    /// What has to happen there.
    pub when: When,
    /// What else has to be true at that moment, if anything.
    pub condition: Option<Condition>,
    /// While false, it does nothing.
    pub enabled: bool,
    /// How often it has paused the PC.
    pub hits: u32,
}

impl Breakpoint {
    /// A breakpoint for one address, without a condition.
    pub fn new(address: u32, when: When) -> Self {
        Self {
            first: address,
            last: address,
            when,
            condition: None,
            enabled: true,
            hits: 0,
        }
    }

    /// A breakpoint for when the program asks DOS for something. With `None`, that is anything.
    pub fn for_dos(number: Option<u8>) -> Self {
        let interrupt = Some(0x21);
        Self::new(0, When::Asked { interrupt, number })
    }

    /// Whether an address is one of its own.
    pub fn contains(&self, address: u32) -> bool {
        (self.first..=self.last).contains(&address)
    }

    fn is_same_place(&self, other: &Self) -> bool {
        (self.first, self.last, self.when) == (other.first, other.last, other.when)
    }

    fn is_for(&self, request: Request) -> bool {
        match self.when {
            When::Asked { interrupt, number } => {
                interrupt.map_or(!request.is_from_chip(), |it| it == request.interrupt)
                    && number.is_none_or(|it| it == request.number)
            }
            _ => false,
        }
    }
}

/// What put an entry in the record of calls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallKind {
    /// A `CALL` within a segment.
    Near,
    /// A `CALL` to a segment and an offset.
    Far,
    /// An `INT` instruction, with this number.
    Asked(u8),
    /// The processor, because a chip asked for it, an instruction couldn't be done or the trap flag
    /// is set.
    Interrupt(u8),
}

/// A call or an interrupt that hasn't returned yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Call {
    /// The instruction that made it.
    pub from: Address,
    /// Where it went.
    pub to: Address,
    /// Where the program carries on once it is over.
    pub back: Address,
    /// SS and SP before it. The call is over once the stack is back there.
    pub stack: Address,
    /// SS and SP after it, where the return address is. How much it takes up to `stack` depends on the
    /// call: 2 or 4 bytes for a near one, 4 or 8 for a far one, and 6 with the flags of an interrupt.
    pub frame: Address,
    /// What made it.
    pub kind: CallKind,
}

/// Something that the program asked of DOS or the BIOS, and how that went.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asked {
    /// The instruction that asked.
    pub from: Address,
    /// The instruction in 32-bit code that it was for. A DOS extender asks for that code, in real
    /// mode, so `from` is in the extender then. `None` if the program asked by itself.
    pub for_program: Option<Address>,
    /// What it asked for.
    pub request: Request,
    /// That in words, as [`Request::describe`] had it then.
    pub description: String,
    /// How it went in words, or `None` while the program still waits for it.
    pub result: Option<String>,
    /// How often it asked for the same in a row, as programs do that wait for a key.
    pub times: u32,
}

/// Where a step ends. [`Debugger::run`] pauses there and forgets it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Goal {
    /// The end of the current instruction, with all its rounds if it repeats.
    Instruction,
    /// The instruction at an address, whenever it is about to run.
    Address(u32),
    /// The first instruction in a 32-bit segment.
    Wide,
    /// The next instruction of the same routine, or of its caller.
    Over {
        /// How many calls there were when it began.
        depth: usize,
        /// For a call, the address after it.
        back: Option<u32>,
        /// Whether that call is over.
        returned: bool,
    },
    /// The instruction after the call that led here.
    Out {
        /// How many calls there were when it began.
        depth: usize,
        /// The address after the call.
        back: u32,
        /// Whether the call is over.
        returned: bool,
    },
}

/// What happened to a byte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Touch {
    /// Which byte.
    pub address: u32,
    /// Its value before.
    pub from: u8,
    /// Its value after. For a write, the value that was sent to it, which the BIOS doesn't keep.
    pub to: u8,
}

/// Who did something to a byte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cause {
    /// The instruction at this address.
    Instruction(Address),
    /// The processor, calling the routine for a chip or for an instruction that couldn't be done.
    Interrupt,
    /// DOS or the BIOS, doing what the program asked for.
    Request(Request),
}

/// Why [`Debugger::run`] came back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pause {
    /// It ran for as many ticks as you asked.
    TickLimit,
    /// The program ended, or can't go on.
    Stopped(Stop),
    /// The program waits for a key, with this request.
    Waiting(Request),
    /// It got to the debugger's goal.
    Arrived,
    /// An instruction with a breakpoint is about to run.
    Reached {
        /// Which of the debugger's breakpoints it was.
        breakpoint: usize,
        /// The instruction's address.
        address: Address,
    },
    /// The last instruction did something that a breakpoint waits for.
    Touched {
        /// Which of the debugger's breakpoints it was.
        breakpoint: usize,
        /// What happened.
        touch: Touch,
        /// What did it.
        by: Cause,
    },
    /// The program is about to ask for something that a breakpoint waits for.
    Asked {
        /// Which of the debugger's breakpoints it was.
        breakpoint: usize,
        /// What it asks for.
        request: Request,
    },
}

/// How many instructions [`Ran`] remembers.
pub const MOST_RAN: usize = 64;

/// The latest instructions that ran, up to [`MOST_RAN`].
///
/// This only has where they are. So if a program has changed its own code since, reading what is
/// there now gives the new code.
#[derive(Clone, PartialEq, Eq)]
pub struct Ran {
    /// A ring: the next one goes over the oldest.
    places: [Address; MOST_RAN],
    /// How many are in it. From then on, one size more than where the next one goes.
    count: usize,
}

impl Ran {
    /// Up to this many of them, latest last.
    pub fn latest(&self, count: usize) -> Vec<Address> {
        let count = count.min(MOST_RAN).min(self.count);
        let first = self.count - count;
        let places = (first..self.count).map(|at| self.places[at % MOST_RAN]);
        places.collect()
    }

    /// Note one more.
    #[inline(always)]
    pub fn add(&mut self, at: Address) {
        self.places[self.count % MOST_RAN] = at;
        self.count += 1;
        // Once it is full, all that matters is where the next one goes.
        if self.count == 2 * MOST_RAN {
            self.count = MOST_RAN;
        }
    }
}

impl Default for Ran {
    fn default() -> Self {
        Self {
            places: [Address::default(); MOST_RAN],
            count: 0,
        }
    }
}

impl fmt::Debug for Ran {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let places = self.latest(MOST_RAN);
        f.debug_list()
            .entries(places.iter().map(|it| it.to_string()))
            .finish()
    }
}

/// How many calls to remember. A program that never returns from some would add more and more.
const MOST_CALLS: usize = 1000;

/// Runs a PC, pausing for breakpoints and at the end of steps, and keeps a record of the calls
/// that led to where it is.
///
/// Everything here can be changed whenever the PC isn't running. The record of calls only knows
/// what ran through this debugger.
#[derive(Debug, Clone)]
pub struct Debugger {
    /// The reasons to pause.
    pub breakpoints: Vec<Breakpoint>,
    /// The calls and interrupts that haven't returned, latest last.
    pub calls: Vec<Call>,
    /// Where a step in progress ends. Set it to `None` to give up on one.
    pub goal: Option<Goal>,
    /// What the program asked for lately, latest last. What the timer and the keyboard lead to
    /// isn't here.
    pub asked: VecDeque<Asked>,
    /// The most of those to keep: 100, unless you change it. With 0 it keeps none.
    pub most_asked: usize,
    /// The program's instructions that ran lately. What DOS and the BIOS do isn't here.
    pub ran: Ran,

    /// Where the instruction in progress is.
    at: Address,
    /// What it has done to bytes that some breakpoint is for.
    touches: Vec<(When, Touch)>,
    /// Whether the next instruction is an `INT` that asks for something. It says so then, and not
    /// again on getting to the routine.
    is_asking: bool,
    /// Where the stack was when it last stopped running.
    left_at: Address,
}

impl Default for Debugger {
    fn default() -> Self {
        Self {
            breakpoints: Vec::new(),
            calls: Vec::new(),
            goal: None,
            asked: VecDeque::new(),
            most_asked: 100,
            ran: Ran::default(),
            at: Address::default(),
            touches: Vec::new(),
            is_asking: false,
            left_at: Address::default(),
        }
    }
}

/// Which kinds of breakpoints there are, to skip what nobody waits for.
#[derive(Clone, Copy)]
struct Wanted {
    /// The first and last address that some breakpoint waits to run.
    runs: (u32, u32),
    touches: bool,
    requests: bool,
}

impl Call {
    /// Whether it can be over, now that the stack is where it was before the call. An interrupt in
    /// 32-bit code goes to a DOS extender, and some keep the return address elsewhere. So that
    /// is only over when its own code runs again.
    fn may_be_over(&self, pc: &Pc) -> bool {
        let is_call = matches!(self.kind, CallKind::Near | CallKind::Far);
        is_call || !self.from.is_wide || pc.cpu.cs() == self.from.segment && pc.cpu.is_protected()
    }
}

impl Debugger {
    /// Add a breakpoint. It replaces one for the same thing at the same place.
    pub fn add(&mut self, breakpoint: Breakpoint) {
        let mut all = self.breakpoints.iter_mut();
        match all.find(|other| other.is_same_place(&breakpoint)) {
            Some(other) => *other = breakpoint,
            None => self.breakpoints.push(breakpoint),
        }
    }

    /// Run until a breakpoint, the [`goal`](Self::goal) if there is one, or for this many ticks.
    /// Returns how many ticks it ran.
    ///
    /// At least one tick runs, so calling this again moves on from a breakpoint. After a
    /// [`Pause::TickLimit`] or [`Pause::Waiting`] the goal is still there, and the next call goes
    /// on towards it.
    pub fn run(&mut self, pc: &mut Pc, max_ticks: u64) -> (u64, Pause) {
        let has = |wanted: fn(When) -> bool| {
            let mut enabled = self.breakpoints.iter().filter(|it| it.enabled);
            enabled.any(|it| wanted(it.when))
        };
        let enabled = self.breakpoints.iter().filter(|it| it.enabled);
        let runs = enabled.filter(|it| it.when == When::Run);
        let wanted = Wanted {
            runs: runs.fold((u32::MAX, 0), |(first, last), it| {
                (first.min(it.first), last.max(it.last))
            }),
            touches: has(|when| matches!(when, When::Read | When::Written | When::Changed)),
            requests: has(|when| matches!(when, When::Asked { .. })),
        };
        let stack = stack_of(pc);
        if stack != self.left_at {
            // Moved by hand, so all we can say is which calls it is now past.
            self.drop_calls_past(pc, stack);
        }
        if !pc.repeats {
            self.touches.clear();
        }
        self.is_asking = pc.arrived().is_none() && pc.next_request().is_some();

        // An app may keep notes of its own, so put back what was there.
        let theirs = pc.memory.notes.take();
        if wanted.touches {
            pc.memory.notes = Some(Vec::new());
        }
        let result = self.run_prepared(pc, max_ticks, wanted);
        pc.memory.notes = theirs;
        self.left_at = stack_of(pc);
        result
    }

    /// Run until the PC has done this many steps since it started, and only follow calls.
    pub(crate) fn run_to_step(&mut self, pc: &mut Pc, step: u64) {
        while pc.steps < step {
            let stack = stack_of(pc);
            self.at = pc.next_address();
            let (event, flow) = pc.tick_by_kind(u64::MAX);
            self.note_asked(pc, event);
            match event {
                Event::Stopped(_) | Event::Waiting(_) => break,
                Event::Repeats | Event::Idle => {}
                _ => {
                    self.note_ran(event);
                    self.note_calls(pc, event, flow, stack);
                }
            }
        }
        self.left_at = stack_of(pc);
    }

    fn run_prepared(&mut self, pc: &mut Pc, max_ticks: u64, wanted: Wanted) -> (u64, Pause) {
        let start = pc.cpu.ticks;
        let end = start.saturating_add(max_ticks);
        while pc.cpu.ticks < end {
            let stack = stack_of(pc);
            self.at = pc.next_address();
            let (event, flow) = pc.tick_by_kind(end);
            self.note_asked(pc, event);
            let ran = pc.cpu.ticks - start;
            match event {
                Event::Stopped(stop) => {
                    self.goal = None;
                    return (ran, Pause::Stopped(stop));
                }
                Event::Waiting(request) => return (ran, Pause::Waiting(request)),
                _ => {}
            }
            if wanted.touches {
                self.note_touches(pc);
            }
            if matches!(event, Event::Repeats | Event::Idle) {
                continue;
            }

            self.note_ran(event);
            let returned = self.note_calls(pc, event, flow, stack);
            let next = pc.cpu.next_address();
            let is_wide = pc.cpu.segments[1].rights.is_wide();
            let arrived = self.has_arrived(next, is_wide, returned);
            let mut pause = arrived.then_some(Pause::Arrived);
            let may_be_there = (wanted.runs.0..=wanted.runs.1).contains(&next);
            if may_be_there || wanted.touches || wanted.requests {
                // Being at a breakpoint says more than having finished a step.
                pause = self.breakpoint_due(pc, event, wanted).or(pause);
                self.touches.clear();
            }
            if let Some(pause) = pause {
                self.goal = None;
                return (ran, pause);
            }
        }
        (pc.cpu.ticks - start, Pause::TickLimit)
    }

    /// Run one instruction, or a whole routine if it is a call or an interrupt.
    ///
    /// If that takes more than `max_ticks`, call [`run`](Self::run) to go on.
    pub fn step_over(&mut self, pc: &mut Pc, max_ticks: u64) -> (u64, Pause) {
        self.goal = Some(self.over(pc));
        self.run(pc, max_ticks)
    }

    /// Run to the end of the current routine, and pause after the call that led here. Returns
    /// `None`, and runs nothing, if there was no call.
    ///
    /// If that takes more than `max_ticks`, call [`run`](Self::run) to go on.
    pub fn step_out(&mut self, pc: &mut Pc, max_ticks: u64) -> Option<(u64, Pause)> {
        self.goal = Some(self.out()?);
        Some(self.run(pc, max_ticks))
    }

    /// Run until the instruction at an address is about to. If it already is, that is the next
    /// time it is, such as once around a loop.
    ///
    /// If that takes more than `max_ticks`, call [`run`](Self::run) to go on.
    pub fn run_to(&mut self, pc: &mut Pc, address: u32, max_ticks: u64) -> (u64, Pause) {
        self.goal = Some(Goal::Address(address));
        self.run(pc, max_ticks)
    }

    /// Run until 32-bit code is about to. In a game that a DOS extender loads, that is where the game
    /// itself begins. [`WideStart`](crate::WideStart) can tell whether it is.
    ///
    /// If that takes more than `max_ticks`, call [`run`](Self::run) to go on.
    pub fn run_to_32_bit(&mut self, pc: &mut Pc, max_ticks: u64) -> (u64, Pause) {
        self.goal = Some(Goal::Wide);
        self.run(pc, max_ticks)
    }

    /// The goal for [`step_over`](Self::step_over), if it began now.
    pub fn over(&self, pc: &Pc) -> Goal {
        let line = pc.next_instruction();
        let calls = matches!(
            Flow::of(line.mnemonic),
            Flow::NearCall | Flow::FarCall | Flow::Interrupt
        );
        let back = pc.next_address().plus(line.length.into()).linear();
        Goal::Over {
            depth: self.calls.len(),
            back: calls.then_some(back),
            returned: false,
        }
    }

    /// The goal for [`step_out`](Self::step_out), if it began now.
    pub fn out(&self) -> Option<Goal> {
        self.calls.last().map(|call| Goal::Out {
            depth: self.calls.len(),
            back: call.back.linear(),
            returned: false,
        })
    }

    /// Carry on from another moment, giving up on any step.
    pub(crate) fn follow(&mut self, calls: Vec<Call>, asked: VecDeque<Asked>, ran: Ran, pc: &Pc) {
        self.calls = calls;
        self.asked = asked;
        self.ran = ran;
        self.left_at = stack_of(pc);
        self.touches.clear();
        self.goal = None;
    }

    /// Note the instruction that just ended, if that is what it was.
    #[inline(always)]
    fn note_ran(&mut self, event: Event) {
        // The few instructions in the BIOS only pass the timer's interrupt on.
        if matches!(event, Event::Done) && self.at.base != (BIOS_SEGMENT as u32) << 4 {
            self.ran.add(self.at);
        }
    }

    /// Note what the program asked for, and how it went.
    #[inline(always)]
    fn note_asked(&mut self, pc: &Pc, event: Event) {
        let ended = matches!(event, Event::Answered(..) | Event::Stopped(_));
        if ended {
            self.note_answer(pc, event);
        }
        if let Some(request) = pc.arrived() {
            self.note_request(pc, request);
        }
    }

    #[cold]
    #[inline(never)]
    fn note_answer(&mut self, pc: &Pc, event: Event) {
        let Some(last) = self.asked.back_mut() else {
            return;
        };
        if last.result.is_some() {
            return;
        }
        last.result = match event {
            Event::Answered(request, how) if request == last.request => {
                Some(request.result(pc, how))
            }
            Event::Stopped(stop) => Some(stop.to_string()),
            _ => return,
        };
    }

    #[inline(never)]
    fn note_request(&mut self, pc: &Pc, request: Request) {
        if request.is_from_chip() || pc.stopped.is_some() || self.most_asked == 0 {
            return;
        }
        let (from, for_program) = (pc.asked_from(), self.asked_for());
        let last = self.asked.back_mut();
        let last = last.filter(|last| {
            (last.from, last.for_program, last.request) == (from, for_program, request)
        });
        if let Some(last) = last {
            if last.result.is_none() {
                return; // The program still waits for it.
            }
            // Programs ask some things many thousands of times a second, and have nothing more to
            // say about them.
            if !request.has_details() || request.describe(pc) == last.description {
                last.times = last.times.saturating_add(1);
                last.result = None;
                return;
            }
        }
        while self.asked.len() >= self.most_asked {
            self.asked.pop_front();
        }
        self.asked.push_back(Asked {
            from,
            for_program,
            request,
            description: request.describe(pc),
            result: None,
            times: 1,
        });
    }

    /// The `INT` in 32-bit code that what runs now is for, if it hasn't returned yet. DOS
    /// extenders do those, in real mode. The routine for a chip isn't for the code that the chip
    /// interrupted.
    pub fn asked_for(&self) -> Option<Address> {
        let calls = self.calls.iter().rev();
        calls
            .take_while(|call| !matches!(call.kind, CallKind::Interrupt(_)))
            .find(|call| matches!(call.kind, CallKind::Asked(_)) && call.from.is_wide)
            .map(|call| call.from)
    }

    /// Note what one tick did to the bytes that somebody is watching.
    fn note_touches(&mut self, pc: &mut Pc) {
        let Some(notes) = &mut pc.memory.notes else {
            return;
        };
        for access in notes.drain(..).filter(|access| !access.for_pages) {
            let address = access.address;
            let mut enabled = self.breakpoints.iter().filter(|it| it.enabled);
            if !enabled.any(|it| it.contains(address)) {
                continue;
            }
            let kinds: &[When] = match access.is_write {
                true => &[When::Written, When::Changed],
                false => &[When::Read],
            };
            for &kind in kinds {
                // An instruction can write to a byte more than once. What counts is what it was
                // before all that.
                let mut earlier = self.touches.iter_mut();
                match earlier.find(|(when, touch)| *when == kind && touch.address == address) {
                    Some((_, touch)) => touch.to = access.to,
                    None => self.touches.push((
                        kind,
                        Touch {
                            address,
                            from: access.from,
                            to: access.to,
                        },
                    )),
                }
            }
        }
    }

    /// Bring the record of calls up to date with the instruction that just ended. Returns whether
    /// it was one that ended a call.
    #[inline(always)]
    fn note_calls(&mut self, pc: &Pc, event: Event, flow: Flow, before: Address) -> bool {
        let now = stack_of(pc);
        let count = self.calls.len();
        if now != before && count > 0 {
            if now.base != before.base {
                self.drop_calls_past(pc, now);
            } else {
                // Which calls it went past, counting up from where it was, as the stack can wrap
                // around.
                let up = before.distance_to(now);
                let is_past = |call: &Call| {
                    let distance = before.distance_to(call.stack);
                    call.stack.base == now.base
                        && (0..=up).contains(&distance)
                        && call.may_be_over(pc)
                };
                while self.calls.last().is_some_and(is_past) {
                    self.calls.pop();
                }
                let is_elsewhere = |call: &Call| call.stack.base != now.base;
                if up > 0 && self.calls.last().is_some_and(is_elsewhere) {
                    self.drop_calls_past(pc, now);
                }
            }
        }
        let kind = match (event, flow) {
            (Event::Interrupted(interrupt), _) => CallKind::Interrupt(interrupt),
            (_, Flow::NearCall) => CallKind::Near,
            (_, Flow::FarCall) => CallKind::Far,
            // One that depends on a flag may not have gone anywhere.
            (_, Flow::Interrupt) if now == before => return false,
            (_, Flow::Interrupt) => CallKind::Asked(called_by(&pc.instruction_at(self.at))),
            (_, Flow::Return) => return self.calls.len() < count,
            (_, Flow::Other) => return false,
        };
        self.add_call(pc, kind, before);
        false
    }

    #[inline(never)]
    fn add_call(&mut self, pc: &Pc, kind: CallKind, stack: Address) {
        if self.calls.len() >= MOST_CALLS {
            self.calls.remove(0);
            if let Some(Goal::Over { depth, .. } | Goal::Out { depth, .. }) = &mut self.goal {
                *depth = depth.saturating_sub(1);
            }
        }
        let back = match kind {
            CallKind::Interrupt(interrupt) => self.back_from(pc, interrupt, stack),
            _ => {
                let length = pc.instruction_at(self.at).length;
                self.at.plus(length.into())
            }
        };
        self.calls.push(Call {
            from: self.at,
            to: pc.next_address(),
            back,
            stack,
            frame: stack_of(pc),
            kind,
        });
    }

    /// Where the routine that has just been called for an interrupt will return to. That is on
    /// the stack, below where that was before.
    fn back_from(&self, pc: &Pc, interrupt: u8, before: Address) -> Address {
        let stack = stack_of(pc);
        let word = |at| pc.peek_word(stack.plus(at).linear());
        if !pc.cpu.is_protected() {
            return Address::real(word(2), word(0));
        }
        let gate = pc.cpu.gate(interrupt, |address| pc.peek(address));
        let size = gate.map_or(Size::Word, |gate| gate.gate_size());
        let number = |place| match size {
            Size::Dword => word(place * 4) as u32 | (word(place * 4 + 2) as u32) << 16,
            _ => word(place * 2) as u32,
        };
        // The address, its segment and the flags are there, and some errors put a code on top. A
        // routine in another ring has a stack of its own. That has the old one's place too, behind the flags.
        let has_code = if stack.segment == before.segment {
            stack.distance_to(before) == 4 * size.bytes() as i32
        } else {
            let old = (before.offset & size.mask(), before.segment);
            (number(3), number(4) as u16) != old
        };
        let place = has_code as u32;
        let (offset, selector) = (number(place), number(place + 1) as u16);
        if selector == self.at.segment {
            return Address { offset, ..self.at };
        }
        match pc.cpu.descriptor(selector, |address| pc.peek(address)) {
            Some(entry) => Address::in_segment(&entry.segment(selector), offset),
            None => Address::real(selector, offset as u16),
        }
    }

    /// Forget the calls whose return addresses the stack is past, and those that came after them.
    ///
    /// The number in SS doesn't tell stacks apart, as it means something else in the other mode.
    /// So this goes by where they start. A routine that changes the mode can also return on
    /// what has another start by then, and is still the same place in memory.
    fn drop_calls_past(&mut self, pc: &Pc, stack: Address) {
        let mut keep = self.calls.len();
        for (index, call) in self.calls.iter().enumerate().rev() {
            let is_same = call.stack.base == stack.base;
            let is_past = if is_same {
                stack.offset >= call.stack.offset
            } else {
                stack.linear() == call.stack.linear()
            };
            if is_past && call.may_be_over(pc) {
                keep = index;
            } else if is_same && !is_past {
                break;
            }
        }
        self.calls.truncate(keep);
    }

    /// Whether the goal has been reached, now that an instruction has ended.
    #[inline(always)]
    fn has_arrived(&mut self, next: u32, is_wide: bool, returned_now: bool) -> bool {
        let now = self.calls.len();
        match &mut self.goal {
            None => false,
            Some(Goal::Instruction) => true,
            Some(Goal::Address(address)) => next == *address,
            Some(Goal::Wide) => is_wide,
            // Interrupts add a call of their own, so they don't end it early.
            Some(Goal::Over {
                depth, back: None, ..
            }) => now <= *depth,
            Some(Goal::Over {
                depth,
                back,
                returned,
            }) => {
                *returned |= now <= *depth;
                *returned && Some(next) == *back
            }
            Some(Goal::Out {
                depth,
                back,
                returned,
            }) => {
                let ended = !*returned && now < *depth;
                *returned |= ended;
                // It may not come back to where it was called from, if it drops its return
                // address. Then its caller's end will do.
                (ended && returned_now) || (*returned && next == *back) || now + 1 < *depth
            }
        }
    }

    /// Which breakpoint to pause for, now that an instruction has ended.
    fn breakpoint_due(&mut self, pc: &Pc, event: Event, wanted: Wanted) -> Option<Pause> {
        let next = pc.cpu.next_address();
        let mut request = None;
        if wanted.requests {
            let is_there = pc.arrived().is_some();
            request = pc.next_request();
            if is_there && self.is_asking {
                request = None; // that was said at the `INT`
            }
            self.is_asking = !is_there && request.is_some();
        }
        let by = match event {
            Event::Answered(request, _) => Cause::Request(request),
            // With the trap flag, the instruction was done first.
            Event::Interrupted(interrupt) if interrupt != 1 => Cause::Interrupt,
            _ => Cause::Instruction(self.at),
        };
        for (breakpoint, it) in self.breakpoints.iter_mut().enumerate() {
            let pause = match it.when {
                When::Run if it.contains(next) => Pause::Reached {
                    breakpoint,
                    address: pc.next_address(),
                },
                When::Run => continue,
                When::Asked { .. } => match request {
                    Some(request) if it.is_for(request) => Pause::Asked {
                        breakpoint,
                        request,
                    },
                    _ => continue,
                },
                when => {
                    let mut touches = self.touches.iter().filter(|(kind, touch)| {
                        // Writing doesn't change what the BIOS has.
                        let changed = pc.peek(touch.address) != touch.from;
                        *kind == when
                            && it.contains(touch.address)
                            && (when != When::Changed || changed)
                    });
                    match touches.next() {
                        Some(&(_, touch)) => Pause::Touched {
                            breakpoint,
                            touch,
                            by,
                        },
                        None => continue,
                    }
                }
            };
            if it.enabled && it.condition.is_none_or(|condition| condition.holds(pc)) {
                it.hits = it.hits.saturating_add(1);
                return Some(pause);
            }
        }
        None
    }
}

/// Where the last thing on the stack is.
#[inline(always)]
fn stack_of(pc: &Pc) -> Address {
    Address::in_segment(&pc.cpu.segments[2], pc.cpu.stack_at(0))
}

/// Which interrupt an instruction calls.
fn called_by(line: &Instruction) -> u8 {
    match (line.mnemonic, line.operands[0]) {
        (Mnemonic::InterruptOne, _) => 1,
        (Mnemonic::InterruptThree, _) => 3,
        (Mnemonic::InterruptOverflow, _) => 4,
        (_, Operand::Number(interrupt, _)) => interrupt as u8,
        _ => 0,
    }
}
