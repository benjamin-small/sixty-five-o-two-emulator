//! Watching someone do a step.

use alloc::vec::Vec;

use emu6502_machine::{Breakpoint, Condition, Debugger, Machine, Pause, Subject, When};

use crate::Check;

/// What only the app knows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Now {
    /// Whether the machine runs by itself.
    pub running: bool,
    /// How fast it does or would, in clock cycles a second.
    pub speed: u32,
    /// How fast a real one is.
    pub real_speed: u32,
}

/// Where something with a name is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place {
    /// Its first address.
    pub first: u16,
    /// Its last one. For a routine, that is its last instruction's.
    pub last: u16,
    /// The bank it is in, on a machine that can show others there.
    pub bank: Option<u16>,
}

impl From<u16> for Place {
    fn from(address: u16) -> Self {
        Self {
            first: address,
            last: address,
            bank: None,
        }
    }
}

impl Place {
    /// Whether it is what shows at its address now.
    fn shows<M: Machine + ?Sized>(&self, machine: &M) -> bool {
        self.bank.is_none() || self.bank == machine.bank_at(self.first)
    }

    /// Whether an address is part of it, in the bank that shows there now.
    fn has<M: Machine + ?Sized>(&self, machine: &M, address: u16) -> bool {
        let shows = self.bank.is_none() || self.bank == machine.bank_at(address);
        shows && (self.first..=self.last).contains(&address)
    }

    /// Whether a breakpoint could be for the bank that it is in.
    fn suits(&self, breakpoint: &Breakpoint) -> bool {
        breakpoint.bank.is_none() || self.bank.is_none() || breakpoint.bank == self.bank
    }
}

/// A check, and what there is to remember for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Watched {
    /// What has to be so.
    pub check: Check,
    /// For a comparison: what it looks at had this value last time.
    pub value: Option<u16>,
    /// Whether that value came from outside the program.
    pub by_hand: bool,
    /// For a bank: which one showed as the step began.
    pub bank: Option<u16>,
    /// For a byte to pause for: whether that was the last thing that happened.
    pub paused_for: bool,
}

/// Someone's try at a step.
///
/// Call [`look`](Self::look) as the step begins, and again after everything that the app does to
/// the machine: each time it has run for a while, each step, each change, and as it pauses or goes
/// on. That is how it can tell a person's change from the program's. Only someone outside can
/// change a byte while the clock stands still.
///
/// If the app starts the program again, it needs a new one of these.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attempt {
    /// What the step waits for.
    pub checks: Vec<Watched>,
    /// Whether all of that was so at the same time. From then on it stays done.
    pub done: bool,
    /// How often someone has moved the paused machine on.
    pub steps: u32,
    /// How many of those were a single clock cycle.
    pub ticks: u32,
    /// Whether someone has gone back.
    pub went_back: bool,
    /// The clock, and whether the machine was running, as of last time.
    pub last: Option<(u64, bool)>,
}

impl Attempt {
    /// One that hasn't begun, for a step's [`done`](crate::Step::done).
    pub fn new(done: &[Check]) -> Self {
        let watch = |check: &Check| Watched {
            check: check.clone(),
            value: None,
            by_hand: false,
            bank: None,
            paused_for: false,
        };
        Self {
            checks: done.iter().map(watch).collect(),
            done: false,
            steps: 0,
            ticks: 0,
            went_back: false,
            last: None,
        }
    }

    /// Look at the machine, and say whether the step is done. `find` gives the places of names.
    pub fn look<M: Machine + ?Sized>(
        &mut self,
        machine: &M,
        debugger: &Debugger,
        now: Now,
        find: impl Fn(&str) -> Option<Place>,
    ) -> bool {
        if self.done {
            return true;
        }
        let cycles = machine.cpu().cycles;
        if let Some((before, was_running)) = self.last {
            if cycles < before {
                self.went_back = true;
            } else if cycles > before && !was_running && !now.running {
                self.steps += 1;
                self.ticks += u32::from(cycles == before + 1);
            }
        }
        let clock = match self.last {
            None => Clock::Begins,
            Some((before, _)) if before == cycles => Clock::Still,
            Some(_) => Clock::Moved,
        };
        self.last = Some((cycles, now.running));

        let mut all = true;
        for index in 0..self.checks.len() {
            // Every one, as each has something to remember.
            all &= self.is_so(index, clock, machine, debugger, now, &find);
        }
        self.done = all;
        all
    }

    fn is_so<M: Machine + ?Sized>(
        &mut self,
        index: usize,
        clock: Clock,
        machine: &M,
        debugger: &Debugger,
        now: Now,
        find: &impl Fn(&str) -> Option<Place>,
    ) -> bool {
        let (steps, ticks, went_back) = (self.steps, self.ticks, self.went_back);
        let watched = &mut self.checks[index];
        let paused = !now.running;
        match &watched.check {
            Check::Is { condition, by_hand } => {
                let by_hand = *by_hand;
                let showing = |name: &str| {
                    let place = find(name).filter(|it| it.shows(machine));
                    place.map(|it| it.first)
                };
                let Ok(condition) = Condition::parse(condition, showing) else {
                    return false;
                };
                let value = Some(condition.subject.value(machine));
                match clock {
                    Clock::Begins => watched.by_hand = true,
                    _ if value == watched.value => {}
                    Clock::Still => watched.by_hand = true,
                    Clock::Moved => watched.by_hand = false,
                }
                watched.value = value;
                let counts = paused || matches!(condition.subject, Subject::Byte(_));
                counts && condition.holds(machine) && (watched.by_hand || !by_hand)
            }
            Check::Running => now.running,
            Check::Paused => paused,
            Check::PausedAt(name) => {
                let next = machine.cpu().next_instruction();
                let is_next = |it: Place| it.shows(machine) && next == Some(it.first);
                paused && find(name).is_some_and(is_next)
            }
            Check::PausedIn(name) => {
                let at = machine.current_instruction();
                let has = |it: Place| it.shows(machine) && (it.first..=it.last).contains(&at);
                paused && find(name).is_some_and(has)
            }
            Check::PausedFor(name) => {
                // What it paused for before the step began doesn't count.
                if clock == Clock::Moved {
                    let is_for = |it: Place| match debugger.last_pause {
                        Some(Pause::Touched { touch, .. }) => it.has(machine, touch.address),
                        _ => false,
                    };
                    watched.paused_for = find(name).is_some_and(is_for);
                }
                paused && watched.paused_for
            }
            Check::WaitingAt(name) => is_waiting(debugger, find(name)),
            Check::NotWaitingAt(name) => !is_waiting(debugger, find(name)),
            Check::Stepped(times) => steps >= *times,
            Check::Ticked(times) => ticks >= *times,
            Check::WentBack => went_back,
            Check::SpeedUnder(speed) => now.speed < *speed,
            Check::SpeedOver(speed) => now.speed > *speed,
            Check::SpeedReal => now.speed >= now.real_speed,
            Check::BankIs { address, bank } => machine.bank_at(*address) == Some(*bank),
            Check::BankChanged { address } => {
                let shown = machine.bank_at(*address);
                if clock == Clock::Begins {
                    watched.bank = shown;
                }
                shown != watched.bank
            }
        }
    }
}

/// What the machine's clock has done since last time.
#[derive(Clone, Copy, PartialEq)]
enum Clock {
    /// There was no last time.
    Begins,
    Still,
    Moved,
}

/// Whether a breakpoint is on for the instruction that a place begins with.
fn is_waiting(debugger: &Debugger, place: Option<Place>) -> bool {
    let is_at = |place: Place| {
        debugger.breakpoints.iter().any(|it| {
            it.enabled && it.when == When::Run && it.contains(place.first) && place.suits(it)
        })
    };
    place.is_some_and(is_at)
}
