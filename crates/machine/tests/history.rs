//! Going back.

use emu6502_machine::{Breakpoint, Debugger, FlatMachine, Goal, History, Machine, Pause, When};

/// Counts X up for ever, and calls a routine that pushes and pulls it.
const PROGRAM: [u8; 14] = [
    0xE8, // $0600 INX
    0x20, 0x07, 0x06, // $0601 JSR $0607
    0x4C, 0x00, 0x06, // $0604 JMP $0600
    0x8A, // $0607 TXA
    0x48, // $0608 PHA
    0x9D, 0x00, 0x02, // $0609 STA $0200,X
    0x68, // $060C PLA
    0x60, // $060D RTS
];

struct Bench {
    machine: FlatMachine,
    debugger: Debugger,
    history: History<FlatMachine>,
}

impl Bench {
    fn new() -> Self {
        Self {
            machine: FlatMachine::with_program(0x0600, &PROGRAM).unwrap(),
            debugger: Debugger::default(),
            history: History::default(),
        }
    }

    fn run(&mut self, cycles: u64) -> Pause {
        self.history
            .run(&mut self.debugger, &mut self.machine, cycles)
            .1
    }

    fn step(&mut self) {
        self.debugger.goal = Some(Goal::Instruction);
        assert_eq!(self.run(256), Pause::Arrived);
    }

    fn back(&mut self, count: usize) -> usize {
        self.history
            .back(&mut self.debugger, &mut self.machine, count)
    }

    /// Everything but the counts, which going back leaves alone.
    fn state(&self) -> (FlatMachine, Vec<emu6502_machine::Call>) {
        let mut machine = self.machine.clone();
        for counts in [
            &mut machine.activity.reads,
            &mut machine.activity.writes,
            &mut machine.activity.fetches,
        ] {
            counts.clear();
        }
        (machine, self.debugger.calls.clone())
    }
}

#[test]
fn goes_back_through_every_instruction() {
    let mut bench = Bench::new();
    bench.history.every = 100;
    let mut states = vec![bench.state()];
    for _ in 0..300 {
        bench.step();
        states.push(bench.state());
    }
    for state in states.iter().rev().skip(1) {
        assert!(bench.history.can_go_back());
        assert_eq!(bench.back(1), 1);
        assert_eq!(&bench.state(), state);
    }
    assert!(!bench.history.can_go_back());
    assert_eq!(bench.back(1), 0);
    assert_eq!(bench.state(), states[0]);
}

#[test]
fn goes_back_several_at_once_and_forward_again() {
    let mut bench = Bench::new();
    bench.history.every = 100;
    let mut states = vec![bench.state()];
    for _ in 0..300 {
        bench.step();
        states.push(bench.state());
    }
    for count in [1, 10, 150] {
        assert_eq!(bench.back(count), count);
        assert_eq!(bench.state(), states[300 - count]);
        for state in &states[301 - count..] {
            bench.step();
            assert_eq!(&bench.state(), state);
        }
    }
    // Further than there is: as far as it can.
    assert_eq!(bench.back(1_000), 300);
    assert_eq!(bench.state(), states[0]);
}

#[test]
fn partway_through_an_instruction_goes_to_where_it_began() {
    let mut bench = Bench::new();
    bench.step();
    let before_call = bench.state();
    bench.run(3);
    assert_eq!(bench.machine.cpu.next_instruction(), None);
    assert_eq!(bench.back(1), 1);
    assert_eq!(bench.state(), before_call);
}

#[test]
fn remembers_what_someone_changed() {
    let mut bench = Bench::new();
    for _ in 0..5 {
        bench.step();
    }
    let before = bench.state();
    bench.step();
    bench.machine.cpu.x = 0x80;
    bench.machine.poke(0x0300, 0xAA);
    bench.history.changed();
    let after = bench.state();
    bench.run(3); // Stop partway through, and change something there too.
    bench.machine.cpu.y = 0x44;
    bench.history.changed();
    for _ in 0..4 {
        bench.step();
    }
    assert_eq!(bench.machine.cpu.y, 0x44);

    assert_eq!(bench.back(3), 3);
    assert_eq!(bench.machine.cpu.y, 0x44);
    assert_eq!(bench.back(1), 1);
    assert_eq!(bench.state(), after);
    assert_eq!(bench.back(1), 1);
    assert_eq!(bench.state(), before);
}

#[test]
fn going_on_from_the_past_makes_a_new_future() {
    let mut bench = Bench::new();
    for _ in 0..10 {
        bench.step();
    }
    bench.back(6);
    bench.machine.cpu.x = 0x70;
    bench.history.changed();
    let changed = bench.state();
    for _ in 0..8 {
        bench.step();
    }
    let new = bench.state();
    assert_ne!(new.0.cpu.x, 2);
    bench.back(3);
    for _ in 0..3 {
        bench.step();
    }
    assert_eq!(bench.state(), new);
    bench.back(8);
    assert_eq!(bench.state(), changed);
}

#[test]
fn a_change_of_the_cycle_count_does_no_harm() {
    for cycles in [0, 1_000_000_000_000_000] {
        let mut bench = Bench::new();
        for _ in 0..10 {
            bench.step();
        }
        let before = bench.state();
        bench.step();
        bench.machine.cpu.cycles = cycles;
        bench.history.changed();
        let after = bench.state();
        bench.step();
        assert_eq!(bench.back(1), 1);
        assert_eq!(bench.state(), after);
        assert_eq!(bench.back(1), 1);
        assert_eq!(bench.state(), before);
    }
}

#[test]
fn forgets_the_oldest_and_then_says_so() {
    let mut bench = Bench::new();
    bench.history.every = 100;
    bench.history.limit = 3;
    bench.run(10_000);
    assert_eq!(bench.history.copies.len(), 3);
    let oldest = bench.history.copies[0].machine.cpu.cycles;
    let went = bench.back(10_000);
    assert!(went > 50, "{went}");
    assert!((oldest..oldest + 8).contains(&bench.machine.cpu.cycles));
    let state = bench.state();
    assert!(!bench.history.can_go_back());
    assert_eq!(bench.back(1), 0);
    assert_eq!(bench.state(), state);
}

#[test]
fn keeps_none_if_asked() {
    let mut bench = Bench::new();
    bench.run(1_000);
    assert!(bench.history.can_go_back());
    bench.history.limit = 0;
    assert_eq!(bench.run(1_000), Pause::CycleLimit);
    assert!(bench.history.copies.is_empty());
    let state = bench.state();
    assert!(!bench.history.can_go_back());
    assert_eq!(bench.back(1), 0);
    assert_eq!(bench.state(), state);
}

#[test]
fn a_lower_limit_counts_at_once() {
    let mut bench = Bench::new();
    bench.history.every = 100;
    bench.run(1_000);
    bench.history.limit = 2;
    bench.run(1);
    assert_eq!(bench.history.copies.len(), 2);
}

#[test]
fn leaves_breakpoints_counts_and_settings_alone() {
    let mut bench = Bench::new();
    bench.debugger.add(Breakpoint::new(0x0607, When::Run));
    for _ in 0..5 {
        assert!(matches!(bench.run(1_000), Pause::Reached { .. }));
    }
    let fetches = bench.machine.activity.fetches.clone();
    bench.machine.activity.recent_limit = 40;
    bench.machine.activity.enabled = false;
    bench.debugger.goal = Some(Goal::Address(0x1234));
    assert_eq!(bench.back(12), 12);
    assert_eq!(bench.debugger.breakpoints[0].hits, 5);
    assert_eq!(bench.debugger.goal, None);
    assert_eq!(bench.machine.activity.fetches, fetches);
    assert_eq!(bench.machine.activity.recent_limit, 40);
    assert!(!bench.machine.activity.enabled);
    // And it still pauses there.
    assert!(matches!(bench.run(1_000), Pause::Reached { .. }));
}

#[test]
fn copies_leave_out_the_counts() {
    let mut bench = Bench::new();
    bench.run(10);
    let activity = &bench.history.copies[0].machine.activity;
    assert!(activity.reads.is_empty() && activity.writes.is_empty() && activity.fetches.is_empty());
    assert_eq!(bench.machine.activity.reads.len(), 0x10000);
}

#[test]
fn goes_back_from_a_lock_up() {
    let mut bench = Bench::new();
    bench.machine.poke(0x0604, 0x02); // JAM
    bench.step();
    assert_eq!(bench.run(1_000), Pause::Jammed);
    for _ in 0..500 {
        assert_eq!(bench.run(1), Pause::Jammed);
    }
    assert_eq!(bench.back(1), 1);
    assert_eq!(bench.machine.cpu.next_instruction(), Some(0x0604));
    assert_eq!(bench.back(1), 1);
    assert_eq!(bench.machine.cpu.next_instruction(), Some(0x060D));
}

#[test]
fn a_paused_processor_has_no_extra_places_to_stop() {
    let mut bench = Bench::new();
    bench.step();
    let start = bench.state();
    bench.machine.cpu.rdy = false;
    bench.history.changed();
    bench.run(10);
    bench.machine.cpu.rdy = true;
    bench.history.changed();
    bench.step();
    assert_eq!(bench.back(1), 1);
    // Back to where it began to wait, with what someone changed there.
    assert_eq!(bench.machine.cpu.cycles, start.0.cpu.cycles);
    assert!(!bench.machine.cpu.rdy);
    assert_eq!(bench.back(1), 1);
    assert_eq!(bench.machine.cpu.next_instruction(), Some(0x0600));
}

#[test]
fn a_jump_out_of_a_held_up_instruction_is_a_place_to_go_back_to() {
    for reset in [false, true] {
        for cycles in [0, 3] {
            let mut bench = Bench::new();
            bench.step();
            bench.run(cycles); // Partway through the JSR, or before it
            bench.machine.cpu.rdy = false;
            bench.history.changed();
            bench.run(2);
            if reset {
                bench.machine.reset();
            } else {
                bench.machine.cpu.jump_to(0x0607);
            }
            bench.machine.cpu.rdy = true;
            bench.history.changed();
            let jumped = bench.state();
            bench.step();
            assert_eq!(bench.back(1), 1);
            assert_eq!(bench.state(), jumped, "{reset} after {cycles}");
        }
    }
}
