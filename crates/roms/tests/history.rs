//! Going back, in the real programs.

use emu6502_c64::machine::{Call, Debugger, Goal, History};
use emu6502_c64::{Joystick, Key, C64};
use emu6502_roms::{open_roms, Program, KOI_POND, MICROSOFT_BASIC, PELLET_EATER, TURNIP_PATROL};

struct Bench {
    c64: C64,
    debugger: Debugger,
    history: History<C64>,
}

impl Bench {
    fn new(program: &Program) -> Self {
        let mut c64 = C64::new(open_roms());
        c64.load_program(program.file).unwrap();
        Self {
            c64,
            debugger: Debugger::default(),
            history: History::default(),
        }
    }

    fn run(&mut self, cycles: u64) {
        self.history.run(&mut self.debugger, &mut self.c64, cycles);
    }

    fn step(&mut self) {
        self.debugger.goal = Some(Goal::Instruction);
        self.run(256);
        self.debugger.goal = None;
    }

    fn back(&mut self, count: usize) -> usize {
        self.history.back(&mut self.debugger, &mut self.c64, count)
    }

    /// Push something, and have the history remember that.
    fn touch(&mut self, down: bool) {
        self.c64.joystick2 = Joystick {
            left: down,
            fire: down,
            ..Joystick::default()
        };
        if down {
            self.c64.keyboard.press(Key::A);
        } else {
            self.c64.keyboard.release(Key::A);
        }
        self.history.changed();
    }

    fn state(&self) -> (C64, Vec<Call>) {
        let mut c64 = self.c64.clone();
        c64.activity.reads.clear();
        c64.activity.writes.clear();
        c64.activity.fetches.clear();
        (c64, self.debugger.calls.clone())
    }
}

/// Play on for a few frames with keys going down and up, noting the state now
/// and then. Then go back past each of those, and compare.
fn check(program: &Program) {
    const STEPS: usize = 40_000;
    let mut bench = Bench::new(program);
    bench.history.every = 30_000;
    bench.run(3_000_000);
    bench.step(); // To the end of an instruction
    let mut notes = Vec::new();
    for step in 0..STEPS {
        if step % 3_001 == 3_000 {
            // As it was just before a key, and just after.
            notes.push((step, bench.state(), false));
            bench.touch(step % 2 == 0);
            notes.push((step, bench.state(), true));
        } else if step % 499 == 0 {
            notes.push((step, bench.state(), true));
        }
        bench.step();
    }
    let end = bench.state();
    assert_eq!(bench.back(10), 10);
    for _ in 0..10 {
        bench.step();
    }
    assert!(bench.state() == end, "{}: forward again", program.id);

    let mut at = STEPS;
    for (step, state, is_kept) in notes.iter().rev() {
        if !is_kept {
            // Going back to a key press gives what was there after it. To see
            // before it, go one further and step up to it again.
            assert_eq!(bench.back(1), 1);
            bench.step();
        } else {
            assert_eq!(bench.back(at - step), at - step);
        }
        at = *step;
        assert!(bench.state() == *state, "{} at step {step}", program.id);
    }
}

#[test]
fn pellet_eater_goes_back() {
    check(&PELLET_EATER);
}

#[test]
fn turnip_patrol_goes_back() {
    check(&TURNIP_PATROL);
}

#[test]
fn koi_pond_goes_back() {
    check(&KOI_POND);
}

#[test]
fn basic_goes_back() {
    check(&MICROSOFT_BASIC);
}

#[test]
fn copies_stay_small() {
    let mut bench = Bench::new(&PELLET_EATER);
    bench.history.every = 20_000;
    bench.run(200 * 20_000);
    assert_eq!(bench.history.copies.len(), 120);
    let size = |c64: &C64| {
        let roms = [&c64.roms.kernal, &c64.roms.basic, &c64.roms.characters];
        let roms: usize = roms
            .iter()
            .map(|rom| rom.as_ref().map_or(0, Vec::len))
            .sum();
        let activity = &c64.activity;
        let counts = activity.reads.len() + activity.writes.len() + activity.fetches.len();
        let recent = activity.recent.capacity() * size_of_val(&activity.recent[0]);
        size_of::<C64>() + c64.ram.len() + c64.vic.picture.len() + roms + counts * 4 + recent
    };
    let all: usize = bench
        .history
        .copies
        .iter()
        .map(|it| size(&it.machine))
        .sum();
    assert!(all < 25_000_000, "{all}");
}
