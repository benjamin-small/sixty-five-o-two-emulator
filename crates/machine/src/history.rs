//! Going back to earlier moments.

use alloc::collections::VecDeque;
use core::mem::{swap, take};

use emu6502_cpu::{Interrupt, Stage};

use crate::debugger::Trail;
use crate::{Call, Debugger, Machine, Pause};

/// How far before now to keep an extra copy after going back, in cycles, so
/// that going back again is quick.
const NEARBY: u64 = 2_000;

/// Copies of a machine as it ran, for going back.
///
/// The same start always gives the same result. So to go back, this takes the
/// last copy from before that moment, and runs it forward again to there.
///
/// Run the machine with [`run`](Self::run), and call
/// [`changed`](Self::changed) whenever you change it yourself, such as by
/// pressing a key: that isn't something it would do again. Everything else
/// here can be changed at any time.
///
/// Going back and then running on starts a new future. The old one, with any
/// keys pressed in it, is forgotten.
#[derive(Debug, Clone)]
pub struct History<M> {
    /// The copies, oldest first.
    pub copies: VecDeque<Moment<M>>,
    /// The most copies to keep. When there are more, the oldest go. With 0 it
    /// keeps none, and can't go back.
    pub limit: usize,
    /// How many cycles to run from one copy to the next. Going back takes as
    /// long as running that many.
    pub every: u64,
    /// The machine isn't as the last run left it.
    is_changed: bool,
    /// A copy from shortly before now, on the way there from the last one in
    /// `copies`.
    nearby: Option<Moment<M>>,
}

/// A copy of a machine, and what a debugger knew about it.
#[derive(Debug, Clone)]
pub struct Moment<M> {
    /// The machine as it was. Its [`Activity`](crate::Activity) has no counts,
    /// which would take up more room than all the rest. Its
    /// [`Sound`](crate::Sound) is off and has no samples, so nothing is heard
    /// when it runs again.
    pub machine: M,
    trail: Trail,
    /// The cycle count up to which running this copy gives what happened.
    until: u64,
}

impl<M: Machine> Moment<M> {
    /// The calls and interrupts that hadn't returned, latest last.
    pub fn calls(&self) -> &[Call] {
        &self.trail.calls
    }

    fn cycles(&self) -> u64 {
        self.machine.cpu().cycles
    }

    /// Whether an instruction begins at this very moment. Between two of them
    /// it doesn't if the processor is already being held up there.
    fn is_start(&self) -> bool {
        let cpu = self.machine.cpu();
        let activity = self.machine.activity();
        let last = activity.recent.back().filter(|_| activity.enabled);
        // If someone made it jump or reset, it was held up somewhere else.
        let is_waiting = last.is_some_and(|last| {
            last.stalled && last.stage == Stage::FetchOpcode && last.address == cpu.pc
        });
        let resets = cpu.current.servicing == Some(Interrupt::Reset);
        cpu.is_between_instructions() && (resets || !is_waiting)
    }
}

impl<M: Machine + Clone> Moment<M> {
    fn new(machine: &mut M, trail: Trail) -> Self {
        let counts = |machine: &mut M| {
            let activity = machine.activity_mut();
            [
                take(&mut activity.reads),
                take(&mut activity.writes),
                take(&mut activity.fetches),
            ]
        };
        let kept = counts(machine);
        let heard = machine.sound_mut().map(|sound| {
            (
                take(&mut sound.enabled),
                take(&mut sound.samples),
                take(&mut sound.recent),
            )
        });
        let copy = machine.clone();
        let activity = machine.activity_mut();
        [activity.reads, activity.writes, activity.fetches] = kept;
        if let (Some(sound), Some(heard)) = (machine.sound_mut(), heard) {
            (sound.enabled, sound.samples, sound.recent) = heard;
        }
        Self {
            until: copy.cpu().cycles,
            machine: copy,
            trail,
        }
    }

    /// Run on to a later moment.
    fn go_to(&mut self, cycles: u64) {
        let mut debugger = Debugger::default();
        debugger.follow(self.trail.clone());
        while self.cycles() < cycles {
            let left = cycles - self.cycles();
            debugger.run(&mut self.machine, left);
        }
        self.trail = debugger.trail();
    }

    /// When each of the last `count` instructions began, oldest first.
    fn starts(&self, count: usize) -> VecDeque<u64> {
        let mut starts = VecDeque::new();
        let mut machine = self.machine.clone();
        let mut is_start = self.is_start();
        while machine.cpu().cycles < self.until && !machine.cpu().is_jammed() {
            if is_start {
                starts.push_back(machine.cpu().cycles);
                if starts.len() > count {
                    starts.pop_front();
                }
            }
            let done = machine.tick();
            is_start = machine.cpu().is_between_instructions() && !done.stalled;
        }
        starts
    }

    /// Whether any instruction began in the time this covers.
    fn has_start(&self) -> bool {
        if self.cycles() >= self.until {
            return false;
        }
        if self.is_start() {
            return true;
        }
        let mut machine = self.machine.clone();
        while machine.cpu().cycles < self.until && !machine.cpu().is_jammed() {
            let done = machine.tick();
            if machine.cpu().is_between_instructions() && !done.stalled {
                return machine.cpu().cycles < self.until;
            }
        }
        false
    }
}

impl<M> Default for History<M> {
    /// Up to 120 copies, one for each second of a European C64.
    fn default() -> Self {
        Self {
            copies: VecDeque::new(),
            limit: 120,
            every: 985_248,
            is_changed: false,
            nearby: None,
        }
    }
}

impl<M: Machine + Clone> History<M> {
    /// Do what [`Debugger::run`] does, and keep copies on the way.
    pub fn run(
        &mut self,
        debugger: &mut Debugger,
        machine: &mut M,
        max_cycles: u64,
    ) -> (u64, Pause) {
        self.nearby = None;
        if self.limit == 0 {
            self.copies.clear();
            return debugger.run(machine, max_cycles);
        }
        let mut ran = 0;
        loop {
            if self.is_changed || self.until_next(machine) == 0 {
                self.keep(debugger, machine);
            }
            while self.copies.len() > self.limit {
                self.copies.pop_front();
            }
            let most = (max_cycles - ran).min(self.until_next(machine));
            let (more, pause) = debugger.run(machine, most);
            ran += more;
            if let Some(last) = self.copies.back_mut() {
                last.until = machine.cpu().cycles;
            }
            if pause != Pause::CycleLimit || ran >= max_cycles {
                return (ran, pause);
            }
        }
    }

    /// Say that you have changed the machine. It keeps a copy of that before it
    /// runs on.
    pub fn changed(&mut self) {
        self.is_changed = true;
    }

    /// Forget everything, such as when the machine starts something new.
    pub fn clear(&mut self) {
        self.copies.clear();
        self.nearby = None;
        self.is_changed = false;
    }

    /// Go back to where the last instruction began, or the one before, and so
    /// on for `count` of them. Partway through an instruction, its own start is
    /// the first. Starting to handle an interrupt counts as one too.
    ///
    /// Returns how many it went back, which is fewer if the copies don't reach
    /// that far. With 0, nothing has changed.
    ///
    /// The machine and the debugger's record of calls are as they were then.
    /// The machine's counts of what it touched stay as they are now, as do its
    /// sound and the breakpoints. A step that isn't finished is given up.
    pub fn back(&mut self, debugger: &mut Debugger, machine: &mut M, count: usize) -> usize {
        let Some((mut there, went)) = self.find(count) else {
            return 0;
        };
        self.is_changed = false;
        debugger.follow(there.trail);
        let (then, now) = (there.machine.activity_mut(), machine.activity_mut());
        swap(&mut then.reads, &mut now.reads);
        swap(&mut then.writes, &mut now.writes);
        swap(&mut then.fetches, &mut now.fetches);
        then.enabled = now.enabled;
        then.recent_limit = now.recent_limit;
        if let (Some(then), Some(now)) = (there.machine.sound_mut(), machine.sound_mut()) {
            swap(then, now);
        }
        *machine = there.machine;
        went
    }

    /// Whether there is anything to go back to.
    pub fn can_go_back(&self) -> bool {
        self.copies.iter().any(Moment::has_start)
    }

    /// How many cycles to run before the next copy.
    fn until_next(&self, machine: &M) -> u64 {
        self.copies.back().map_or(0, |last| {
            let next = last.cycles().saturating_add(self.every.max(1));
            next.saturating_sub(machine.cpu().cycles)
        })
    }

    fn keep(&mut self, debugger: &Debugger, machine: &mut M) {
        // Nothing ran since the last one if they are from the same moment.
        if self
            .copies
            .back()
            .is_some_and(|last| last.until == last.cycles())
        {
            self.copies.pop_back();
        }
        self.copies
            .push_back(Moment::new(machine, debugger.trail()));
        self.is_changed = false;
    }

    /// The moment to go back to, and how many instructions ago it is. Forgets
    /// what came after it.
    fn find(&mut self, count: usize) -> Option<(Moment<M>, usize)> {
        if count == 0 {
            return None;
        }
        if let Some(nearby) = &mut self.nearby {
            let starts = nearby.starts(count);
            if starts.len() == count {
                let mut there = nearby.clone();
                there.go_to(starts[0]);
                nearby.until = starts[0];
                self.copies.back_mut()?.until = starts[0];
                return Some((there, count));
            }
        }
        let mut went = 0;
        let mut found = None;
        for (index, moment) in self.copies.iter().enumerate().rev() {
            let starts = moment.starts(count - went);
            if let Some(&start) = starts.front() {
                went += starts.len();
                found = Some((index, start));
            }
            if went == count {
                break;
            }
        }
        let (index, start) = found?;
        self.copies.truncate(index + 1);
        let last = self.copies.back_mut()?;
        last.until = start;
        let mut there = last.clone();
        there.go_to(start.saturating_sub(NEARBY).max(there.cycles()));
        there.until = start;
        self.nearby = Some(there.clone());
        there.go_to(start);
        Some((there, went))
    }
}
