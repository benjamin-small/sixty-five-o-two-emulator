//! Running a machine until something worth looking at happens.

use alloc::vec;
use alloc::vec::Vec;

use emu6502_cpu::{Interrupt, Mnemonic, Stage};

use crate::{CodeMap, Condition, Machine};

/// What has to happen at an address for a breakpoint to pause the machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum When {
    /// An instruction there is about to run.
    Run,
    /// An instruction has read it. Fetching the program itself doesn't count,
    /// and nor do the reads whose value the processor ignores.
    Read,
    /// An instruction has written to it, even the value it already had.
    Written,
    /// What is there has changed, whether an instruction or a chip did it.
    Changed,
}

impl When {
    fn bit(self) -> u8 {
        1 << self as u8
    }
}

/// A reason to pause.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Breakpoint {
    /// The first address it is about.
    pub first: u16,
    /// The last one. The same as `first` for a single address.
    pub last: u16,
    /// What has to happen there.
    pub when: When,
    /// The bank that has to be showing there, for machines that can switch
    /// others in. `None` for any.
    pub bank: Option<u16>,
    /// What else has to be true at that moment, if anything.
    pub condition: Option<Condition>,
    /// While false, it does nothing.
    pub enabled: bool,
    /// How often it has paused the machine.
    pub hits: u32,
}

impl Breakpoint {
    /// A breakpoint for one address, without a condition.
    pub fn new(address: u16, when: When) -> Self {
        Self {
            first: address,
            last: address,
            when,
            bank: None,
            condition: None,
            enabled: true,
            hits: 0,
        }
    }

    /// Whether an address is one of its own.
    pub fn contains(&self, address: u16) -> bool {
        (self.first..=self.last).contains(&address)
    }

    /// Whether another is for the same thing at the same place.
    fn is_same_place(&self, other: &Self) -> bool {
        (self.first, self.last, self.when, self.bank)
            == (other.first, other.last, other.when, other.bank)
    }
}

/// What put an entry in the record of calls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallKind {
    /// A `JSR` instruction.
    Subroutine,
    /// A `BRK` instruction.
    Brk,
    /// The maskable interrupt line.
    Irq,
    /// The non-maskable interrupt line.
    Nmi,
}

/// A call or an interrupt that hasn't returned yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Call {
    /// The `JSR` or `BRK` that made it. For an interrupt, the instruction that
    /// would have run instead, which is where it goes back to.
    pub from: u16,
    /// Where it went.
    pub to: u16,
    /// The stack pointer before it. The call is over once the stack pointer is
    /// back there.
    pub sp: u8,
    /// What made it.
    pub kind: CallKind,
}

/// Where a step ends. [`Debugger::run`] pauses there and forgets it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Goal {
    /// The end of the current instruction. Servicing an interrupt counts.
    Instruction,
    /// The end of the picture being drawn, which has this number.
    Frame(u64),
    /// The instruction at an address, whenever it is about to run.
    Address(u16),
    /// The next instruction of the same routine, or of its caller.
    Over {
        /// How many calls there were when it began.
        depth: usize,
        /// For a call, the address after it.
        back: Option<u16>,
        /// Whether that call is over.
        returned: bool,
    },
    /// The instruction after the call that led here.
    Out {
        /// How many calls there were when it began.
        depth: usize,
        /// The address after the call.
        back: u16,
        /// Whether the call is over.
        returned: bool,
    },
}

/// What happened to a byte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Touch {
    /// Which byte.
    pub address: u16,
    /// Its value before.
    pub from: u8,
    /// Its value after. For a write, the value that was sent to it, which a
    /// chip may not keep.
    pub to: u8,
}

/// Who did something to a byte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cause {
    /// The instruction at this address.
    Instruction(u16),
    /// The processor, starting to handle an interrupt.
    Interrupt,
    /// A chip, not the processor.
    Hardware,
}

/// Why [`Debugger::run`] came back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pause {
    /// It ran for as many cycles as you asked.
    CycleLimit,
    /// The processor hit a JAM opcode and locked up.
    Jammed,
    /// It got to the debugger's goal.
    Arrived,
    /// An instruction with a breakpoint is about to run.
    Reached {
        /// Which of the debugger's breakpoints it was.
        breakpoint: usize,
        /// The instruction's address.
        address: u16,
    },
    /// The last instruction did something a breakpoint waits for.
    Touched {
        /// Which of the debugger's breakpoints it was.
        breakpoint: usize,
        /// What happened.
        touch: Touch,
        /// What did it.
        by: Cause,
    },
}

/// The stack has room for this many return addresses. When a program makes more
/// calls than that, it has written over the oldest ones.
const MOST_CALLS: usize = 128;

/// Runs a machine, pausing for breakpoints and at the end of steps, and keeps
/// a record of the calls that led to where it is.
///
/// Everything here can be changed whenever the machine isn't running. The
/// record of calls only knows what ran through this debugger.
#[derive(Debug, Clone, Default)]
pub struct Debugger {
    /// The reasons to pause.
    pub breakpoints: Vec<Breakpoint>,
    /// The calls and interrupts that haven't returned, latest last. Only as
    /// many as the stack has room for.
    pub calls: Vec<Call>,
    /// Where a step in progress ends. Set it to `None` to give up on one.
    pub goal: Option<Goal>,
    /// Which bytes are instructions. It notes what runs, and
    /// [`CodeMap::find`] works out the rest.
    pub code: CodeMap,
    /// Why [`run`](Self::run) last came back, for whoever looks later. Going
    /// back forgets it.
    pub last_pause: Option<Pause>,

    /// For each address, a bit for each [`When`] some breakpoint has there.
    flags: Vec<u8>,
    /// The breakpoints that `flags` was made from.
    flagged: Vec<Breakpoint>,
    /// Watched bytes that can change by themselves, and their last values.
    seen: Vec<(u16, u8)>,
    doing: Doing,
    /// The cycle count and stack pointer when it last stopped running.
    left_at: (u64, u8),
    /// Whether it stopped between two instructions.
    left_between: bool,
    /// What the instruction in progress has done to flagged bytes.
    touches: Vec<(When, Touch, bool)>,
}

/// What a debugger knows about how the machine got to where it is. It takes
/// this from what ran, so going back has to bring it along.
#[derive(Debug, Clone)]
pub(crate) struct Trail {
    pub(crate) calls: Vec<Call>,
    doing: Doing,
    left_at: (u64, u8),
}

/// The instruction in progress, from when it began.
#[derive(Debug, Clone, Copy, Default)]
struct Doing {
    at: u16,
    sp: u8,
    servicing: Option<Interrupt>,
}

impl Doing {
    fn now<M: Machine + ?Sized>(machine: &M) -> Self {
        let cpu = machine.cpu();
        Self {
            at: machine.current_instruction(),
            sp: cpu.sp,
            servicing: cpu.current.servicing,
        }
    }
}

impl Debugger {
    /// Add a breakpoint. It replaces one for the same thing at the same place.
    pub fn add(&mut self, breakpoint: Breakpoint) {
        match self
            .breakpoints
            .iter_mut()
            .find(|other| other.is_same_place(&breakpoint))
        {
            Some(other) => *other = breakpoint,
            None => self.breakpoints.push(breakpoint),
        }
    }

    /// Run until a breakpoint, the [`goal`](Self::goal) if there is one, or
    /// for this many cycles. Returns how many cycles it ran.
    ///
    /// At least one cycle runs, so calling this again moves on from a
    /// breakpoint. After a [`Pause::CycleLimit`] the goal is still there, and
    /// the next call goes on towards it.
    pub fn run<M: Machine + ?Sized>(&mut self, machine: &mut M, max_cycles: u64) -> (u64, Pause) {
        self.prepare(machine);
        let result = self.run_prepared(machine, max_cycles);
        let cpu = machine.cpu();
        self.left_at = (cpu.cycles, cpu.sp);
        self.left_between = cpu.is_between_instructions();
        self.last_pause = Some(result.1);
        result
    }

    fn run_prepared<M: Machine + ?Sized>(
        &mut self,
        machine: &mut M,
        max_cycles: u64,
    ) -> (u64, Pause) {
        for ran in 1..=max_cycles {
            let before = self.value_before_a_write(machine);
            let done = machine.tick();
            if !self.flagged.is_empty() && !done.stalled {
                self.note_touches(machine, &done, before);
            }

            let cpu = machine.cpu();
            if cpu.is_jammed() {
                self.goal = None;
                return (ran, Pause::Jammed);
            }
            let ended = cpu.is_between_instructions() && !done.stalled;
            let next = cpu.next_instruction();
            let mut arrived = false;
            if ended {
                if self.doing.servicing.is_none() {
                    self.code.ran[self.doing.at as usize] = Some(cpu.current.opcode.byte);
                }
                self.note_changes(machine, false, None);
                let returned = self.note_calls(machine);
                arrived = self.has_arrived(next, returned);
            }
            if let Some(Goal::Frame(frame)) = self.goal {
                arrived = machine.screen().is_none_or(|screen| screen.frame != frame);
            }

            let mut pause = arrived.then_some(Pause::Arrived);
            if ended {
                // Being at a breakpoint says more than having finished a step.
                pause = self.breakpoint_due(machine, next).or(pause);
                self.touches.clear();
                self.doing = Doing::now(machine);
            }
            if let Some(pause) = pause {
                if !ended {
                    self.note_changes(machine, false, None);
                }
                self.goal = None;
                return (ran, pause);
            }
        }
        // What changes from here on until the next call isn't the machine's
        // doing, so look now.
        self.note_changes(machine, false, None);
        (max_cycles, Pause::CycleLimit)
    }

    /// Run one instruction, or a whole routine if it is a call.
    ///
    /// If that takes more than `max_cycles`, call [`run`](Self::run) to go on.
    pub fn step_over<M: Machine + ?Sized>(
        &mut self,
        machine: &mut M,
        max_cycles: u64,
    ) -> (u64, Pause) {
        self.goal = Some(self.over(machine));
        self.run(machine, max_cycles)
    }

    /// Run to the end of the current routine, and pause after the call that
    /// led here. Returns `None`, and runs nothing, if there was no call.
    ///
    /// If that takes more than `max_cycles`, call [`run`](Self::run) to go on.
    pub fn step_out<M: Machine + ?Sized>(
        &mut self,
        machine: &mut M,
        max_cycles: u64,
    ) -> Option<(u64, Pause)> {
        self.goal = Some(self.out()?);
        Some(self.run(machine, max_cycles))
    }

    /// Run until the instruction at an address is about to. If it already is,
    /// that is the next time it is, such as once around a loop.
    ///
    /// If that takes more than `max_cycles`, call [`run`](Self::run) to go on.
    pub fn run_to<M: Machine + ?Sized>(
        &mut self,
        machine: &mut M,
        address: u16,
        max_cycles: u64,
    ) -> (u64, Pause) {
        self.goal = Some(Goal::Address(address));
        self.run(machine, max_cycles)
    }

    /// The goal for [`step_over`](Self::step_over), if it began now.
    pub fn over<M: Machine + ?Sized>(&self, machine: &M) -> Goal {
        let next = machine.cpu().next_instruction();
        let line = next.map(|address| machine.disassemble(address));
        Goal::Over {
            depth: self.calls.len(),
            back: line
                .filter(|line| line.opcode.mnemonic == Mnemonic::JSR)
                .map(|line| line.next_address()),
            returned: false,
        }
    }

    /// The goal for [`step_out`](Self::step_out), if it began now.
    pub fn out(&self) -> Option<Goal> {
        self.calls.last().map(|call| Goal::Out {
            depth: self.calls.len(),
            back: call.returns_to(),
            returned: false,
        })
    }

    pub(crate) fn trail(&self) -> Trail {
        Trail {
            calls: self.calls.clone(),
            doing: self.doing,
            left_at: self.left_at,
        }
    }

    /// Carry on from another moment, giving up on any step.
    pub(crate) fn follow(&mut self, trail: Trail) {
        self.last_pause = None;
        self.calls = trail.calls;
        self.doing = trail.doing;
        self.left_at = trail.left_at;
        self.touches.clear();
        self.goal = None;
    }

    /// Get ready to run a machine that may have been changed since last time.
    fn prepare<M: Machine + ?Sized>(&mut self, machine: &M) {
        let wanted = self
            .breakpoints
            .iter()
            .filter(|breakpoint| breakpoint.enabled);
        let same = wanted.clone().count() == self.flagged.len()
            && wanted
                .clone()
                .zip(&self.flagged)
                .all(|(one, other)| one.is_same_place(other));
        if !same {
            self.flagged = wanted.copied().collect();
            self.flags = vec![0; 0x10000];
            for breakpoint in &self.flagged {
                for address in breakpoint.first..=breakpoint.last {
                    self.flags[address as usize] |= breakpoint.when.bit();
                }
            }
            self.seen = (0..=0xFFFF)
                .filter(|&address| self.has(address, When::Changed))
                .filter(|&address| machine.can_change_by_itself(address))
                .map(|address| (address, 0))
                .collect();
        }
        for (address, value) in &mut self.seen {
            *value = machine.peek(*address);
        }
        let cpu = machine.cpu();
        let (left_at, left_sp) = self.left_at;
        if left_sp != cpu.sp {
            // Moved by hand, so all we can say is which calls it is now past.
            self.drop_calls_below(cpu.sp);
        }
        // Partway through one, it is the one we know, unless someone else has
        // run the machine since.
        if cpu.is_between_instructions() {
            // While the processor is held up there, chips can still have done
            // something that nobody has heard of yet.
            if !self.left_between || left_at != cpu.cycles {
                self.touches.clear();
            }
            self.doing = Doing::now(machine);
        } else if left_at != cpu.cycles {
            self.doing = Doing::now(machine);
        }
    }

    fn has(&self, address: u16, when: When) -> bool {
        self.flags[address as usize] & when.bit() != 0
    }

    /// If the next cycle writes to a byte somebody is watching, what is there.
    /// Also finds what has changed by itself so far, so that the write isn't
    /// blamed for it.
    fn value_before_a_write<M: Machine + ?Sized>(&mut self, machine: &M) -> u8 {
        if self.flagged.is_empty() {
            return 0;
        }
        let next = machine.cpu().next_access();
        if next.write.is_some() || self.is_changed_by_reading(machine, next.address) {
            self.note_changes(machine, false, None);
        }
        let watched =
            self.has(next.address, When::Written) || self.has(next.address, When::Changed);
        if next.write.is_some() && watched {
            machine.peek(next.address)
        } else {
            0
        }
    }

    /// Note what one cycle did to the bytes somebody is watching.
    fn note_touches<M: Machine + ?Sized>(
        &mut self,
        machine: &M,
        done: &emu6502_cpu::BusCycle,
        before: u8,
    ) {
        let address = done.address;
        if done.is_write {
            // One instruction can write twice: first the old value, then the
            // new one.
            if self.has(address, When::Written) {
                let to = done.value;
                let earlier = self
                    .touches
                    .iter_mut()
                    .find(|(when, touch, _)| *when == When::Written && touch.address == address);
                match earlier {
                    Some((_, touch, _)) => touch.to = to,
                    None => self.note(When::Written, address, before, to, true),
                }
            }
            self.note_changes(machine, true, None);
            if self.has(address, When::Changed) && !machine.can_change_by_itself(address) {
                let to = machine.peek(address);
                if to != before {
                    self.note(When::Changed, address, before, to, true);
                }
            }
        } else {
            if self.is_changed_by_reading(machine, address) {
                self.note_changes(machine, false, Some(address));
            }
            if is_used(done.stage) && self.has(address, When::Read) {
                self.note(When::Read, address, done.value, done.value, true);
            }
        }
    }

    /// Whether the processor reading an address can change a byte somebody is
    /// watching.
    fn is_changed_by_reading<M: Machine + ?Sized>(&self, machine: &M, read: u16) -> bool {
        self.seen
            .iter()
            .any(|&(address, _)| machine.read_changes(read, address))
    }

    /// Note which of the bytes that can change by themselves have. `written` is
    /// whether the processor has just written something, there or elsewhere, and
    /// `read` is what it has just read, if that can change things.
    fn note_changes<M: Machine + ?Sized>(&mut self, machine: &M, written: bool, read: Option<u16>) {
        for (address, value) in &mut self.seen {
            let (address, from, to) = (*address, *value, machine.peek(*address));
            if from != to {
                *value = to;
                let touch = Touch { address, from, to };
                let by_processor = written && machine.shows_writes(address)
                    || read.is_some_and(|read| machine.read_changes(read, address));
                self.touches.push((When::Changed, touch, by_processor));
            }
        }
    }

    fn note(&mut self, when: When, address: u16, from: u8, to: u8, by_processor: bool) {
        let touch = Touch { address, from, to };
        self.touches.push((when, touch, by_processor));
    }

    /// Bring the record of calls up to date with the instruction that just
    /// ended. Returns whether it was one that ended a call.
    fn note_calls<M: Machine + ?Sized>(&mut self, machine: &M) -> bool {
        let cpu = machine.cpu();
        let Doing {
            at, sp, servicing, ..
        } = self.doing;
        let calls = self.calls.len();
        match cpu.current.opcode.mnemonic {
            _ if servicing.is_some() => {}
            Mnemonic::PLA | Mnemonic::PLP | Mnemonic::RTS | Mnemonic::RTI => {
                // Which calls it went past, counting up from where it was, as
                // the stack can wrap around.
                let up = cpu.sp.wrapping_sub(sp);
                while self
                    .calls
                    .last()
                    .is_some_and(|call| call.sp.wrapping_sub(sp) <= up)
                {
                    self.calls.pop();
                }
            }
            Mnemonic::TXS | Mnemonic::TAS | Mnemonic::LAS => self.drop_calls_below(cpu.sp),
            _ => {}
        }
        let kind = match (servicing, cpu.current.opcode.mnemonic) {
            (Some(Interrupt::Reset), _) => {
                self.calls.clear();
                return false;
            }
            (Some(Interrupt::Irq), _) => CallKind::Irq,
            (Some(Interrupt::Nmi), _) => CallKind::Nmi,
            (None, Mnemonic::JSR) => CallKind::Subroutine,
            (None, Mnemonic::BRK) => CallKind::Brk,
            (None, Mnemonic::RTS | Mnemonic::RTI) => return self.calls.len() < calls,
            _ => return false,
        };
        if self.calls.len() >= MOST_CALLS {
            self.calls.remove(0);
            if let Some(Goal::Over { depth, .. } | Goal::Out { depth, .. }) = &mut self.goal {
                *depth = depth.saturating_sub(1);
            }
        }
        self.calls.push(Call {
            from: at,
            to: cpu.pc,
            sp,
            kind,
        });
        false
    }

    /// Forget the calls whose return addresses are below the stack pointer.
    fn drop_calls_below(&mut self, sp: u8) {
        while self.calls.last().is_some_and(|call| sp >= call.sp) {
            self.calls.pop();
        }
    }

    /// Whether the goal has been reached, now that an instruction has ended.
    fn has_arrived(&mut self, next: Option<u16>, returned_now: bool) -> bool {
        let now = self.calls.len();
        match &mut self.goal {
            None | Some(Goal::Frame(_)) => false,
            Some(Goal::Instruction) => true,
            Some(Goal::Address(address)) => next == Some(*address),
            // Interrupts add a call of their own, so they don't end it early.
            Some(Goal::Over {
                depth, back: None, ..
            }) => next.is_some() && now <= *depth,
            Some(Goal::Over {
                depth,
                back,
                returned,
            }) => {
                *returned |= now <= *depth;
                *returned && next.is_some() && next == *back
            }
            Some(Goal::Out {
                depth,
                back,
                returned,
            }) => {
                let ended = !*returned && now < *depth;
                *returned |= ended;
                // It may not come back to where it was called from, if it
                // drops its return address. Then its caller's end will do.
                (ended && returned_now) || (*returned && next == Some(*back)) || now + 1 < *depth
            }
        }
    }

    /// Which breakpoint to pause for, now that an instruction has ended.
    fn breakpoint_due<M: Machine + ?Sized>(
        &mut self,
        machine: &M,
        next: Option<u16>,
    ) -> Option<Pause> {
        if self.flagged.is_empty() {
            return None;
        }
        let next = next.filter(|&address| self.has(address, When::Run));
        if next.is_none() && self.touches.is_empty() {
            return None;
        }
        for (breakpoint, it) in self.breakpoints.iter_mut().enumerate() {
            let in_bank = |address| {
                it.bank
                    .is_none_or(|bank| machine.bank_at(address) == Some(bank))
            };
            let touched = self.touches.iter().find(|(when, touch, _)| {
                *when == it.when && it.contains(touch.address) && in_bank(touch.address)
            });
            let pause = match (touched, next) {
                (Some(&(_, touch, by_processor)), _) => Pause::Touched {
                    breakpoint,
                    touch,
                    by: match self.doing.servicing {
                        _ if !by_processor => Cause::Hardware,
                        Some(_) => Cause::Interrupt,
                        None => Cause::Instruction(self.doing.at),
                    },
                },
                (None, Some(address))
                    if it.when == When::Run && it.contains(address) && in_bank(address) =>
                {
                    Pause::Reached {
                        breakpoint,
                        address,
                    }
                }
                _ => continue,
            };
            if it.enabled
                && it
                    .condition
                    .is_none_or(|condition| condition.holds(machine))
            {
                it.hits = it.hits.saturating_add(1);
                return Some(pause);
            }
        }
        None
    }
}

impl Call {
    /// Where the program carries on once this is over.
    pub fn returns_to(&self) -> u16 {
        match self.kind {
            CallKind::Subroutine => self.from.wrapping_add(3),
            // BRK skips the byte after it.
            CallKind::Brk => self.from.wrapping_add(2),
            CallKind::Irq | CallKind::Nmi => self.from,
        }
    }
}

/// Whether a read in this stage gets a value the instruction uses, other than
/// the instruction itself.
fn is_used(stage: Stage) -> bool {
    matches!(
        stage,
        Stage::Read
            | Stage::PointerLow
            | Stage::PointerHigh
            | Stage::Pull
            | Stage::PullStatus
            | Stage::PullPcLow
            | Stage::PullPcHigh
            | Stage::VectorLow
            | Stage::VectorHigh
    )
}
