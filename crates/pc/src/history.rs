//! Going back to earlier moments.

use alloc::collections::VecDeque;
use alloc::vec::Vec;

use crate::{Asked, Call, Debugger, Pause, Pc, Ran};

/// Copies of a PC as it ran, for going back.
///
/// The same start always gives the same result. So to go back, this takes the last copy from
/// before that moment, and runs it forward again to there. That brings back memory, the files and
/// what was printed too.
///
/// Run the PC with [`run`](Self::run), and call [`changed`](Self::changed) whenever you change it
/// yourself, such as by pressing a key: that isn't something it would do again. Everything else
/// here can be changed at any time.
///
/// Going back and then running on starts a new future. The old one, with any keys pressed in it,
/// is forgotten.
#[derive(Debug, Clone)]
pub struct History {
    /// The copies, oldest first.
    pub copies: VecDeque<Moment>,
    /// The most copies to keep. When there are more, the oldest go. With 0 it keeps none, and
    /// can't go back.
    pub limit: usize,
    /// How many ticks to run from one copy to the next. Going back takes as long as running that
    /// many.
    pub every: u64,
    /// The PC isn't as the last run left it.
    is_changed: bool,
}

/// A copy of a PC, and what a debugger knew about it.
#[derive(Debug, Clone)]
pub struct Moment {
    /// The PC as it was. It shares all memory that hasn't changed since.
    pub pc: Pc,
    /// The calls and interrupts that hadn't returned, latest last.
    pub calls: Vec<Call>,
    /// What the program had asked for lately.
    pub asked: VecDeque<Asked>,
    /// The instructions that had just run.
    pub ran: Ran,
}

impl Moment {
    /// The first step that running on from here comes to the start of. Partway through an
    /// instruction that repeats, its own start is over, so that is the next one.
    fn first_step(&self) -> u64 {
        self.pc.steps + self.pc.repeats as u64
    }
}

impl Default for History {
    /// Up to 120 copies, four for each second of a PC that runs 20 million instructions in one.
    fn default() -> Self {
        Self {
            copies: VecDeque::new(),
            limit: 120,
            every: 5_000_000,
            is_changed: false,
        }
    }
}

impl History {
    /// Do what [`Debugger::run`] does, and keep copies on the way.
    pub fn run(&mut self, debugger: &mut Debugger, pc: &mut Pc, max_ticks: u64) -> (u64, Pause) {
        if self.limit == 0 {
            self.copies.clear();
            return debugger.run(pc, max_ticks);
        }
        let mut ran = 0;
        loop {
            if self.is_changed || self.until_next(pc) == 0 {
                self.keep(debugger, pc);
            }
            while self.copies.len() > self.limit {
                self.copies.pop_front();
            }
            let most = (max_ticks - ran).min(self.until_next(pc));
            let (more, pause) = debugger.run(pc, most);
            ran += more;
            if pause != Pause::TickLimit || ran >= max_ticks {
                return (ran, pause);
            }
        }
    }

    /// Say that you have changed the PC. It keeps a copy of that before it runs on.
    pub fn changed(&mut self) {
        self.is_changed = true;
    }

    /// Forget everything, such as when the PC starts another program.
    pub fn clear(&mut self) {
        self.copies.clear();
        self.is_changed = false;
    }

    /// Whether there is anything to go back to.
    pub fn can_go_back(&self, pc: &Pc) -> bool {
        self.reaches(pc) > 0
    }

    /// Go back this many steps. A step is an instruction, with all rounds of one that repeats, or
    /// one answer from DOS. Partway through an instruction that repeats, its own start is the
    /// first.
    ///
    /// Returns how many it went back, which is fewer if the copies don't reach that far. With 0,
    /// nothing has changed.
    ///
    /// The PC and the debugger's record of calls are as they were then. The breakpoints stay. A
    /// step that isn't finished is given up.
    pub fn back(&mut self, debugger: &mut Debugger, pc: &mut Pc, count: u64) -> u64 {
        let count = count.min(self.reaches(pc));
        if count == 0 {
            return 0;
        }
        let target = pc.steps + pc.repeats as u64 - count;
        let mut copies = self.copies.iter();
        let Some(index) = copies.rposition(|it| it.first_step() <= target) else {
            return 0;
        };
        self.copies.truncate(index + 1);
        self.is_changed = false;
        let mut there = self.copies[index].clone();
        let mut runner = Debugger::default();
        runner.most_asked = debugger.most_asked;
        runner.follow(there.calls, there.asked, there.ran, &there.pc);
        runner.run_to_step(&mut there.pc, target);
        debugger.follow(runner.calls, runner.asked, runner.ran, &there.pc);
        *pc = there.pc;
        count
    }

    /// How many steps back the copies reach.
    fn reaches(&self, pc: &Pc) -> u64 {
        self.copies.front().map_or(0, |first| {
            (pc.steps + pc.repeats as u64).saturating_sub(first.first_step())
        })
    }

    /// How many ticks to run before the next copy.
    fn until_next(&self, pc: &Pc) -> u64 {
        self.copies.back().map_or(0, |last| {
            let next = last.pc.cpu.ticks.saturating_add(self.every.max(1));
            next.saturating_sub(pc.cpu.ticks)
        })
    }

    fn keep(&mut self, debugger: &Debugger, pc: &Pc) {
        // Nothing ran since the last one if they are from the same moment.
        let mut last = self.copies.back().into_iter();
        if last.any(|last| last.pc.cpu.ticks == pc.cpu.ticks) {
            self.copies.pop_back();
        }
        let mut copy = pc.clone();
        copy.memory.notes = None;
        self.copies.push_back(Moment {
            pc: copy,
            calls: debugger.calls.clone(),
            asked: debugger.asked.clone(),
            ran: debugger.ran.clone(),
        });
        self.is_changed = false;
    }
}
