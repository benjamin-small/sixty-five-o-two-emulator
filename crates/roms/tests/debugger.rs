//! The debugger, on real programs.

use emu6502_c64::machine::{Breakpoint, CallKind, Cause, Debugger, Goal, Pause, Touch, When};
use emu6502_c64::{Key, Machine, C64};
use emu6502_roms::{open_roms, Program, KOI_POND, MICROSOFT_BASIC, PELLET_EATER, TURNIP_PATROL};

/// Longer than any routine here takes, other than those that never return.
const PLENTY: u64 = 1_000_000;

/// A program that is busy, with a debugger that saw it get there.
fn busy(program: &Program) -> (C64, Debugger) {
    let mut c64 = C64::new(open_roms());
    let mut debugger = Debugger::default();
    c64.load_program(program.file).unwrap();
    debugger.run(&mut c64, 2_000_000);
    if program.id == "basic" {
        for key in [Key::R, Key::U, Key::N, Key::Return] {
            c64.keyboard.press(key);
            debugger.run(&mut c64, 80_000);
            c64.keyboard.release(key);
            debugger.run(&mut c64, 80_000);
        }
    }
    (c64, debugger)
}

struct Score {
    calls: usize,
    over: usize,
    out: usize,
}

/// Step over and out of many calls, on copies, and count how many end just
/// after the call.
fn score(program: &Program) -> Score {
    let (mut c64, mut debugger) = busy(program);
    c64.activity.enabled = false;
    let mut score = Score {
        calls: 0,
        over: 0,
        out: 0,
    };
    let mut passed = 0;
    while score.calls < 400 {
        debugger.goal = Some(Goal::Instruction);
        debugger.run(&mut c64, 256);
        for call in &debugger.calls {
            let is_call = c64.peek(call.from) == 0x20;
            assert!(is_call || call.kind != CallKind::Subroutine, "{call:?}");
        }
        let Some(at) = c64.cpu.next_instruction() else {
            continue;
        };
        if c64.peek(at) != 0x20 {
            continue;
        }
        // A number that has nothing to do with how often the programs loop.
        passed += 1;
        if passed % 137 != 0 {
            continue;
        }
        score.calls += 1;
        let after = Some(at + 3);

        let (mut copy, mut stepping) = (c64.clone(), debugger.clone());
        let (_, pause) = stepping.step_over(&mut copy, PLENTY);
        score.over += usize::from(pause == Pause::Arrived && copy.cpu.next_instruction() == after);

        let (mut copy, mut stepping) = (c64.clone(), debugger.clone());
        stepping.run_to(&mut copy, c64.disassemble(at).operand, PLENTY);
        let (_, pause) = stepping.step_out(&mut copy, PLENTY).unwrap();
        score.out += usize::from(pause == Pause::Arrived && copy.cpu.next_instruction() == after);
    }
    score
}

#[test]
fn steps_over_and_out_in_the_games() {
    for program in [&PELLET_EATER, &TURNIP_PATROL, &KOI_POND] {
        let Score { calls, over, out } = score(program);
        assert_eq!((over, out), (calls, calls), "{}", program.id);
    }
}

#[test]
fn steps_over_and_out_in_basic() {
    let Score { calls, over, out } = score(&MICROSOFT_BASIC);
    assert_eq!(over, calls);
    // A few of its routines drop their return address and go elsewhere.
    assert!(out * 100 >= calls * 97, "{out} of {calls}");
}

#[test]
fn a_debugger_changes_nothing_about_a_game() {
    let (mut watched, mut debugger) = busy(&TURNIP_PATROL);
    let mut plain = watched.clone();
    // Every sprite and character on the screen, and all the chips.
    debugger.add(Breakpoint {
        last: 0xD02E,
        ..Breakpoint::new(0xD000, When::Changed)
    });
    let end = plain.cpu.cycles + 100_000;
    while watched.cpu.cycles < end {
        let left = end - watched.cpu.cycles;
        debugger.run(&mut watched, left);
    }
    plain.run_cycles(100_000);
    assert_eq!(plain, watched);
}

#[test]
fn says_what_pulled_up_a_turnip() {
    let (mut c64, mut debugger) = busy(&TURNIP_PATROL);
    let at = |name: &str| TURNIP_PATROL.address_of(name).unwrap();
    debugger.add(Breakpoint::new(at("take_turnip"), When::Run));
    let (_, pause) = debugger.run(&mut c64, 60_000_000);
    assert!(matches!(pause, Pause::Reached { .. }));
    let callers: Vec<u16> = debugger.calls.iter().map(|call| call.to).collect();
    let expected = ["run_mode", "move_raiders", "move_raider", "take_turnip"].map(at);
    assert_eq!(callers, expected);
}

#[test]
fn notices_the_video_chip_changing_its_own_line() {
    let (mut c64, mut debugger) = busy(&PELLET_EATER);
    debugger.add(Breakpoint::new(0xD012, When::Changed));
    let line = c64.peek(0xD012);
    let (_, pause) = debugger.run(&mut c64, 1_000);
    let touch = Touch {
        address: 0xD012,
        from: line,
        to: line.wrapping_add(1),
    };
    let expected = Pause::Touched {
        breakpoint: 0,
        touch,
        by: Cause::Hardware,
    };
    assert_eq!(pause, expected);
}

#[test]
fn a_write_is_not_blamed_for_what_a_chip_does() {
    // Which line is being drawn, and what a timer has counted down to. Both
    // keep what is written to them somewhere else.
    for address in [0xD012u16, 0xDC05] {
        let mut c64 = C64::new(open_roms());
        let [low, high] = address.to_le_bytes();
        // SEI, then forever: STA to it; NOP; NOP; JMP to the STA.
        let program = [0x78, 0x8D, low, high, 0xEA, 0xEA, 0x4C, 0x01, 0xC0];
        c64.load(0xC000, &program).unwrap();
        let timer = &mut c64.cia1.timer_a;
        (timer.control, timer.feeding) = (0x01, true);
        c64.cpu.a = 2; // Four times around in every count of the high byte.
        c64.cpu.jump_to(0xC000);
        let mut debugger = Debugger::default();
        debugger.add(Breakpoint::new(address, When::Changed));
        for stop in 0..300 {
            let (_, pause) = debugger.run(&mut c64, 10_000);
            let Pause::Touched { by, .. } = pause else {
                panic!("stop {stop} for {address:04X}: {pause:?}");
            };
            assert_eq!(by, Cause::Hardware, "stop {stop} for {address:04X}");
        }
    }
}

#[test]
fn a_read_that_clears_the_interrupt_register_is_named() {
    // Reading it anywhere clears it, and it shows in several places.
    for (read, watched) in [(0xDC0Du16, 0xDC0Du16), (0xDC0D, 0xDC1D), (0xDC3D, 0xDC0D)] {
        let mut c64 = C64::new(open_roms());
        let [low, high] = read.to_le_bytes();
        // SEI, then forever: LDA from it; NOP; NOP; JMP to the LDA.
        let program = [0x78, 0xAD, low, high, 0xEA, 0xEA, 0x4C, 0x01, 0xC0];
        c64.load(0xC000, &program).unwrap();
        c64.cpu.jump_to(0xC000);
        let timer = &mut c64.cia1.timer_a;
        (timer.latch, timer.control, timer.feeding) = (1000, 0x01, true);
        let mut debugger = Debugger::default();
        debugger.add(Breakpoint::new(watched, When::Changed));
        for stop in 0..20 {
            let (_, pause) = debugger.run(&mut c64, 100_000);
            let Pause::Touched { by, touch, .. } = pause else {
                panic!("stop {stop} for {watched:04X}: {pause:?}");
            };
            let expected = if touch.to == 0 {
                Cause::Instruction(0xC001)
            } else {
                Cause::Hardware
            };
            assert_eq!(by, expected, "stop {stop} for {watched:04X}: {touch:?}");
        }
    }
}

#[test]
fn a_read_that_clears_what_sprites_have_touched_is_named() {
    // It shows in several places, like the rest of the video chip. The other of
    // the two records isn't cleared.
    for (read, watched) in [(0xD01Eu16, 0xD01Eu16), (0xD05E, 0xD01E), (0xD01E, 0xD3DE)] {
        let mut c64 = C64::new(open_roms());
        let [low, high] = read.to_le_bytes();
        let program = [0x78, 0xAD, low, high, 0xEA, 0xEA, 0x4C, 0x01, 0xC0];
        c64.load(0xC000, &program).unwrap();
        c64.cpu.jump_to(0xC000);
        c64.bus_write(0xD018, 0x14); // The screen is at $0400
        for sprite in 0..2 {
            c64.ram[0x07F8 + sprite] = 0xF0; // The shape is at $3C00
            c64.bus_write(0xD000 + sprite as u16 * 2, 100);
            c64.bus_write(0xD001 + sprite as u16 * 2, 100);
        }
        c64.ram[0x3C00..0x3C40].fill(0xFF);
        c64.bus_write(0xD015, 3);
        let mut debugger = Debugger::default();
        debugger.add(Breakpoint::new(watched, When::Changed));
        for stop in 0..10 {
            let (_, pause) = debugger.run(&mut c64, 100_000);
            let Pause::Touched { by, touch, .. } = pause else {
                panic!("stop {stop} for {watched:04X}: {pause:?}");
            };
            let expected = match touch.to {
                0 => Cause::Instruction(0xC001),
                _ => Cause::Hardware,
            };
            assert_eq!(by, expected, "stop {stop} for {watched:04X}: {touch:?}");
        }
        assert!(!c64.read_changes(read, read ^ 1));
        // Writing there does nothing, so what shows isn't what was written.
        assert!(!c64.shows_writes(watched));
        assert!(c64.shows_writes(0xD015));
    }
}

/// A timer that goes off while the video chip holds the processor up, before an
/// instruction can begin. Nothing clears its sign, so there is one chance to
/// see it change.
#[test]
fn a_chip_is_noticed_however_a_run_is_split() {
    let mut ready = C64::new(open_roms());
    ready.wait_for_prompt();
    let waiting = |timer: u8, phase: u8| {
        let mut c64 = ready.clone();
        c64.cpu.flags.interrupt_disable = true;
        c64.load(0xC000, &[0xEA, 0xEA, 0x4C, 0x00, 0xC0]).unwrap();
        while c64.vic.line != 98 || c64.vic.cycle != 20 + phase {
            c64.tick();
        }
        c64.cpu.jump_to(0xC000);
        c64.bus_write(0xDC0D, 0x7F);
        c64.bus_read(0xDC0D);
        c64.bus_write(0xDC04, timer);
        c64.bus_write(0xDC05, 0);
        c64.bus_write(0xDC0E, 0x19); // Once
        let mut debugger = Debugger::default();
        debugger.add(Breakpoint::new(0xDC0D, When::Changed));
        (c64, debugger)
    };
    // Each phase has the processor stop at another point in the loop.
    for (phase, timer) in (0..7).flat_map(|phase| [70, 80, 90].map(|timer| (phase, timer))) {
        let (mut c64, mut debugger) = waiting(timer, phase);
        let whole = debugger.run(&mut c64, 1_000);
        assert!(matches!(whole.1, Pause::Touched { .. }));
        for size in [1, 2, 7] {
            let (mut c64, mut debugger) = waiting(timer, phase);
            let mut ran = 0;
            let pause = loop {
                let (more, pause) = debugger.run(&mut c64, size);
                ran += more;
                if pause != Pause::CycleLimit || ran > 1_000 {
                    break pause;
                }
            };
            let what = format!("timer {timer}, phase {phase}, {size} at a time");
            assert_eq!((ran, pause), whole, "{what}");
        }
    }
}
