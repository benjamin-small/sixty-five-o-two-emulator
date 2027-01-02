//! Telling that a step is done, on machines with small programs.

use emu6502_lessons::{Attempt, Check, Lesson, Now, Place};
use emu6502_machine::cpu::{BusCycle, Cpu};
use emu6502_machine::{
    Activity, Breakpoint, Debugger, FlatMachine, Goal, History, Machine, Region, When,
};

/// INC $10, NOP, JSR $0610, JMP $0600. At $0610: LDX #$05, RTS.
fn counter() -> FlatMachine {
    let mut machine = FlatMachine::with_program(
        0x0600,
        &[0xE6, 0x10, 0xEA, 0x20, 0x10, 0x06, 0x4C, 0x00, 0x06],
    )
    .unwrap();
    machine.load(0x0610, &[0xA2, 0x05, 0x60]).unwrap();
    machine.cpu_mut().jump_to(0x0600);
    machine
}

/// What the program calls its places.
fn find(name: &str) -> Option<Place> {
    let (first, last) = match name {
        "count" => (0x10, 0x10),
        "beside" => (0x11, 0x11),
        "main" => (0x0600, 0x0608),
        "load" => (0x0610, 0x0612),
        _ => return None,
    };
    let bank = None;
    Some(Place { first, last, bank })
}

/// Someone who has yet to make all of these so.
fn attempt(checks: &[&str]) -> Attempt {
    let checks: Vec<Check> = checks.iter().map(|it| it.parse().unwrap()).collect();
    Attempt::new(&checks)
}

const REAL: u32 = 1_000_000;

/// An app, as far as a lesson goes.
struct App {
    machine: FlatMachine,
    debugger: Debugger,
    history: History<FlatMachine>,
    now: Now,
    attempt: Attempt,
}

impl App {
    /// Paused at the start of the counter, with a step that waits for these.
    fn new(checks: &[&str]) -> Self {
        let mut app = Self {
            machine: counter(),
            debugger: Debugger::default(),
            history: History::default(),
            now: Now {
                running: false,
                speed: REAL,
                real_speed: REAL,
            },
            attempt: attempt(checks),
        };
        app.look();
        app
    }

    fn look(&mut self) -> bool {
        self.attempt
            .look(&self.machine, &self.debugger, self.now, find)
    }

    /// Run some cycles, as an app does while nothing pauses it.
    fn run(&mut self, cycles: u64) -> bool {
        self.now.running = true;
        self.look();
        let (_, pause) = self
            .history
            .run(&mut self.debugger, &mut self.machine, cycles);
        self.now.running = pause == emu6502_machine::Pause::CycleLimit;
        self.look()
    }

    fn pause(&mut self) -> bool {
        self.now.running = false;
        self.look()
    }

    fn step(&mut self) -> bool {
        self.pause();
        self.debugger.goal = Some(Goal::Instruction);
        self.history.run(&mut self.debugger, &mut self.machine, 100);
        self.look()
    }

    fn tick(&mut self) -> bool {
        self.pause();
        self.history.run(&mut self.debugger, &mut self.machine, 1);
        self.look()
    }

    fn back(&mut self) -> bool {
        self.pause();
        self.history.back(&mut self.debugger, &mut self.machine, 1);
        self.look()
    }

    fn poke(&mut self, address: u16, value: u8) -> bool {
        self.machine.poke(address, value);
        self.history.changed();
        self.look()
    }
}

#[test]
fn running_and_paused_are_what_the_app_says() {
    let mut app = App::new(&["running"]);
    assert!(!app.attempt.done);
    assert!(app.run(10));

    let mut app = App::new(&["paused", "count = 2"]);
    assert!(!app.run(40), "it is running");
    assert!(app.pause());
}

#[test]
fn a_step_stays_done() {
    let mut app = App::new(&["running"]);
    assert!(app.run(10));
    assert!(app.pause() && app.attempt.done);
}

#[test]
fn all_of_a_steps_checks_have_to_be_so_at_once() {
    let mut app = App::new(&["running", "speed under 40000"]);
    assert!(!app.run(10));
    app.pause();
    app.now.speed = 20_000;
    assert!(!app.look());
    assert!(app.run(10));
}

#[test]
fn registers_only_count_while_paused() {
    let mut app = App::new(&["x = 5"]);
    assert!(!app.run(30));
    assert_eq!(app.machine.cpu().x, 5);
    assert!(app.pause());
    // Memory does at any time.
    assert!(App::new(&["count > 0"]).run(30));
}

#[test]
fn a_change_by_hand_is_not_the_programs() {
    // The program gets to 3 by itself, whether it runs or someone steps.
    let mut app = App::new(&["by hand count = 3"]);
    while app.machine.peek(0x10) < 3 {
        assert!(!app.run(7));
    }
    assert!(!app.pause());
    let mut app = App::new(&["by hand count = 3"]);
    while app.machine.peek(0x10) < 3 {
        assert!(!app.step());
    }

    // While it is paused
    let mut app = App::new(&["by hand count = 3"]);
    assert!(!app.poke(0x10, 9), "the wrong number");
    assert!(app.poke(0x10, 3));

    // While it runs
    let mut app = App::new(&["by hand count = 80"]);
    assert!(!app.run(30));
    assert!(app.poke(0x10, 0x80));
}

#[test]
fn a_change_by_hand_only_counts_until_the_program_changes_it() {
    // Someone puts 2 there, and the program makes that 3.
    let mut app = App::new(&["by hand count = 3"]);
    assert!(!app.poke(0x10, 2));
    for _ in 0..3 {
        assert!(!app.step());
    }
    assert_eq!(app.machine.peek(0x10), 3);
}

#[test]
fn what_is_so_as_a_step_begins_counts_as_by_hand() {
    let mut app = App::new(&["by hand count = 0"]);
    assert!(app.attempt.done && app.look());
}

#[test]
fn registers_can_change_by_hand_too() {
    let mut app = App::new(&["by hand x = 5"]);
    for _ in 0..5 {
        assert!(!app.step());
    }
    assert_eq!(app.machine.cpu().x, 5);
    app.machine.cpu_mut().x = 4;
    assert!(!app.look());
    app.machine.cpu_mut().x = 5;
    assert!(app.look());
}

#[test]
fn being_paused_at_a_place_is_not_being_in_it() {
    let mut at = App::new(&["paused at load"]);
    let mut inside = App::new(&["paused in load"]);
    for app in [&mut at, &mut inside] {
        assert!(!app.step() && !app.step());
    }
    assert!(at.step() && inside.step());

    let breakpoint = Breakpoint::new(0x0612, When::Run);
    for (check, expected) in [("paused at load", false), ("paused in load", true)] {
        let mut app = App::new(&[check]);
        app.debugger.add(breakpoint);
        assert_eq!(app.run(100), expected, "{check}");
        assert_eq!(app.machine.cpu().next_instruction(), Some(0x0612));
    }
}

#[test]
fn partway_through_its_first_instruction_it_is_no_longer_at_a_place() {
    let mut app = App::new(&["paused at load"]);
    app.attempt.done = false;
    app.debugger.goal = Some(Goal::Address(0x0610));
    app.history.run(&mut app.debugger, &mut app.machine, 100);
    app.history.run(&mut app.debugger, &mut app.machine, 1);
    assert!(!app.look());
}

#[test]
fn pausing_for_a_byte_says_which() {
    let mut app = App::new(&["paused for count"]);
    app.debugger.add(Breakpoint::new(0x0610, When::Run));
    assert!(!app.run(100), "that was for an instruction");
    app.debugger.add(Breakpoint::new(0x10, When::Changed));
    assert!(app.run(100));
}

#[test]
fn pausing_for_one_of_several_bytes_is_not_for_all_of_them() {
    let several = Breakpoint {
        last: 0x1F,
        ..Breakpoint::new(0x10, When::Written)
    };
    for (check, expected) in [("paused for count", true), ("paused for beside", false)] {
        let mut app = App::new(&[check]);
        app.debugger.add(several);
        assert_eq!(app.run(100), expected, "{check}");
        assert_eq!(app.debugger.breakpoints[0].hits, 1);
    }
}

#[test]
fn going_back_is_not_pausing_for_a_byte() {
    let mut app = App::new(&["paused for count", "went back"]);
    app.debugger.add(Breakpoint::new(0x10, When::Written));
    assert!(!app.run(100), "nobody went back");
    assert!(!app.back());
}

#[test]
fn having_paused_for_a_byte_before_is_not_enough() {
    let mut app = App::new(&["paused for count"]);
    app.debugger.add(Breakpoint::new(0x10, When::Changed));
    app.run(100);
    // The next step begins there, and then it pauses for something else.
    app.attempt = attempt(&["paused for count"]);
    assert!(!app.look());
    app.debugger.breakpoints[0].enabled = false;
    assert!(!app.step());
}

#[test]
fn waiting_at_a_place_needs_a_breakpoint_that_is_on() {
    let mut app = App::new(&["waiting at load"]);
    app.debugger.add(Breakpoint::new(0x0612, When::Run));
    assert!(!app.look(), "that is further on");
    app.debugger.add(Breakpoint::new(0x0610, When::Read));
    assert!(!app.look(), "that is for reading");
    let off = Breakpoint {
        enabled: false,
        ..Breakpoint::new(0x0610, When::Run)
    };
    app.debugger.add(off);
    assert!(!app.look(), "that is off");
    app.debugger.breakpoints.last_mut().unwrap().enabled = true;
    assert!(app.look());

    let mut app = App::new(&["not waiting at load", "running"]);
    app.debugger.add(Breakpoint::new(0x0610, When::Run));
    assert!(!app.run(3));
    app.debugger.breakpoints.clear();
    assert!(app.run(3));
}

#[test]
fn steps_and_ticks_are_counted_from_when_the_step_begins() {
    let mut app = App::new(&["stepped 2"]);
    assert!(!app.step());
    assert!(app.step());

    let mut app = App::new(&["ticked 2"]);
    assert!(!app.tick() && !app.step() && !app.step());
    assert!(app.tick());
}

#[test]
fn running_to_a_breakpoint_is_not_a_step() {
    let mut app = App::new(&["stepped 1"]);
    app.debugger.add(Breakpoint::new(0x0610, When::Run));
    assert!(!app.run(100));
    assert!(!app.now.running);
    assert!(app.step());
}

#[test]
fn going_back_is_noticed() {
    let mut app = App::new(&["went back"]);
    assert!(!app.step() && !app.step());
    assert!(app.back());
}

#[test]
fn the_speed_is_what_the_app_says() {
    let mut app = App::new(&["speed real"]);
    assert!(app.attempt.done, "it was all along");
    app.attempt = attempt(&["speed real"]);
    app.now.speed = 999;
    assert!(!app.look());
    app.now.speed = REAL;
    assert!(app.look());
    app.attempt = attempt(&["speed under 40000"]);
    app.now.speed = 40_000;
    assert!(!app.look());
    app.attempt = attempt(&["speed over 3000"]);
    app.now.speed = 3_000;
    assert!(!app.look());
    app.now.speed = 3_001;
    assert!(app.look());
}

#[test]
fn a_name_that_is_nowhere_is_never_so() {
    for check in [
        "nowhere = 0",
        "paused at nowhere",
        "paused in nowhere",
        "waiting at nowhere",
    ] {
        assert!(!App::new(&[check]).step(), "{check}");
    }
}

/// A machine with a switch: what is written to $8000 chooses the bank there.
struct Switcher(FlatMachine);

impl Machine for Switcher {
    fn cpu(&self) -> &Cpu {
        self.0.cpu()
    }
    fn cpu_mut(&mut self) -> &mut Cpu {
        self.0.cpu_mut()
    }
    fn tick(&mut self) -> BusCycle {
        self.0.tick()
    }
    fn reset(&mut self) {
        self.0.reset();
    }
    fn peek(&self, address: u16) -> u8 {
        self.0.peek(address)
    }
    fn poke(&mut self, address: u16, value: u8) {
        self.0.poke(address, value);
    }
    fn bus_read(&mut self, address: u16) -> u8 {
        self.0.bus_read(address)
    }
    fn bus_write(&mut self, address: u16, value: u8) {
        self.0.bus_write(address, value);
    }
    fn bank_at(&self, address: u16) -> Option<u16> {
        (address >= 0x8000).then(|| self.0.peek(0x8000).into())
    }
    fn regions(&self) -> &[Region] {
        self.0.regions()
    }
    fn activity(&self) -> &Activity {
        self.0.activity()
    }
    fn activity_mut(&mut self) -> &mut Activity {
        self.0.activity_mut()
    }
}

#[test]
fn a_bank_can_be_asked_for() {
    let now = Now {
        running: false,
        speed: REAL,
        real_speed: REAL,
    };
    let debugger = Debugger::default();
    let mut machine = Switcher(counter());
    let mut is_three = attempt(&["bank at 9000 = 3"]);
    let mut changed = attempt(&["bank at 9000 changed"]);
    let mut nothing = attempt(&["bank at 0000 changed"]);
    let mut look = |machine: &Switcher| {
        [&mut is_three, &mut changed, &mut nothing].map(|it| it.look(machine, &debugger, now, find))
    };
    assert_eq!(look(&machine), [false; 3]);
    machine.poke(0x8000, 2);
    assert_eq!(look(&machine), [false, true, false]);
    machine.poke(0x8000, 3);
    assert_eq!(look(&machine), [true, true, false]);
}

#[test]
fn a_place_in_another_bank_is_not_what_shows_there() {
    let now = Now {
        running: false,
        speed: REAL,
        real_speed: REAL,
    };
    let in_two = |_: &str| {
        let (first, last, bank) = (0x8000, 0x8004, Some(2));
        Some(Place { first, last, bank })
    };
    let mut debugger = Debugger::default();
    let mut machine = Switcher(counter());
    machine.poke(0x8000, 1);
    machine.cpu_mut().jump_to(0x8000);
    let mut at = attempt(&["paused at there"]);
    let mut byte = attempt(&["there > 0"]);
    let mut waiting = attempt(&["waiting at there"]);
    let elsewhere = Breakpoint {
        bank: Some(1),
        ..Breakpoint::new(0x8000, When::Run)
    };
    debugger.add(elsewhere);
    assert!(!at.look(&machine, &debugger, now, in_two));
    assert!(!byte.look(&machine, &debugger, now, in_two));
    assert!(!waiting.look(&machine, &debugger, now, in_two));
    debugger.add(Breakpoint {
        bank: Some(2),
        ..elsewhere
    });
    assert!(
        waiting.look(&machine, &debugger, now, in_two),
        "it needn't show"
    );
    machine.poke(0x8000, 2);
    assert!(at.look(&machine, &debugger, now, in_two));
    assert!(byte.look(&machine, &debugger, now, in_two));
}

/// An app can have lessons of its own, about a program of its own.
#[test]
fn every_lesson_of_ours_can_be_read() {
    let ours = Lesson::ours();
    assert_eq!(ours[0].id, "stop-a-game");
    for lesson in &ours {
        assert!((1..=8).contains(&lesson.steps.len()), "{}", lesson.id);
    }
}
