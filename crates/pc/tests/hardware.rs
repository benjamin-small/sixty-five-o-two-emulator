//! The timer, the keyboard, and the chip that passes their interrupts on.

mod common;

use common::{ask, at, get, name, pc_with};
use emu6502_pc::{Event, Key, Pc, Request, Stop};

/// A slow PC, so that a second is quickly over.
const RATE: u64 = 1_000_000;

fn slow_pc(program: &[u8]) -> Pc {
    let mut pc = Pc::default();
    pc.ticks_per_second = RATE;
    pc.keyboard.is_live = true;
    pc.load(name("TEST.COM"), program, "").unwrap();
    pc
}

/// How many timer interrupts the BIOS has counted.
fn time(pc: &Pc) -> u32 {
    pc.peek_word(0x46C) as u32 | (pc.peek_word(0x46E) as u32) << 16
}

/// A program that has put its own routine at 0200 in place of an interrupt's, and runs on.
/// The routine starts by counting at 0300, and `more` is the rest of it.
fn with_routine(interrupt: u8, setup: &[u8], more: &[u8]) -> Pc {
    // MOV AX,25nn; MOV DX,0200; INT 21
    let mut program = vec![0xB8, interrupt, 0x25, 0xBA, 0x00, 0x02, 0xCD, 0x21];
    program.extend(setup);
    program.extend([0xEB, 0xFE]); // JMP to itself
    program.resize(0x100, 0x90);
    // INC word CS:[0300]
    program.extend([0x2E, 0xFF, 0x06, 0x00, 0x03]);
    program.extend(more);
    program.resize(0x300, 0);
    let mut pc = slow_pc(&program);
    pc.run(20);
    pc
}

/// PUSH AX; MOV AL,20; OUT 20,AL; POP AX; IRET
const FINISH: [u8; 7] = [0x50, 0xB0, 0x20, 0xE6, 0x20, 0x58, 0xCF];

fn count(pc: &Pc) -> u16 {
    pc.peek_word(at(0x300).linear())
}

#[test]
fn the_timer_counts_18_times_a_second() {
    // JMP to itself
    let mut pc = slow_pc(&[0xEB, 0xFE]);
    let before = time(&pc);
    // It starts at noon, unless an app says otherwise.
    assert_eq!(before as u64, 12 * 3600 * 1_193_182 / 65536);
    assert_eq!(pc.run(10 * RATE), None);
    assert_eq!(time(&pc) - before, 182);
}

#[test]
fn a_program_makes_it_faster() {
    // MOV AL,36; OUT 43,AL; MOV AX,2E9B; OUT 40,AL; MOV AL,AH; OUT 40,AL
    let setup = [
        0xB0, 0x36, 0xE6, 0x43, 0xB8, 0x9B, 0x2E, 0xE6, 0x40, 0x88, 0xE0, 0xE6, 0x40,
    ];
    let mut pc = with_routine(8, &setup, &FINISH);
    pc.run(RATE);
    assert!((99..=101).contains(&count(&pc)), "{}", count(&pc));
    // Long after, it is still right.
    pc.run(9 * RATE);
    assert!((998..=1001).contains(&count(&pc)), "{}", count(&pc));
}

#[test]
fn the_timer_can_be_read() {
    // Hold channel 0 and read it: MOV AL,0; OUT 43,AL; IN AL,40; MOV BL,AL; IN AL,40; MOV BH,AL
    let read = [
        0xB0, 0x00, 0xE6, 0x43, 0xE4, 0x40, 0x88, 0xC3, 0xE4, 0x40, 0x88, 0xC7,
    ];
    let mut pc = slow_pc(&[&read[..], &read, &[0xEB, 0xFE]].concat());
    pc.run(6);
    let first = pc.cpu.bx();
    pc.run(6);
    let second = pc.cpu.bx();
    // Six ticks of a millionth of a second, at two for each count.
    assert!((13..=16).contains(&(first - second)), "{first} {second}");
}

#[test]
fn an_interrupt_waits_while_they_are_off() {
    // CLI, then NOPs in a loop.
    let mut pc = with_routine(8, &[0xFA], &FINISH);
    pc.run(RATE / 2);
    assert_eq!(count(&pc), 0);
    pc.cpu.flags.set(emu6502_pc::x86::Flags::INTERRUPTS, true);
    assert_eq!(pc.tick(), Event::Interrupted(8));
    pc.run(20);
    // It missed eight, and hears of one.
    assert_eq!(count(&pc), 1);
}

#[test]
fn a_masked_interrupt_waits() {
    // IN AL,21; OR AL,1; OUT 21,AL
    let mask = [0xE4, 0x21, 0x0C, 0x01, 0xE6, 0x21];
    let mut pc = with_routine(8, &mask, &FINISH);
    pc.run(RATE / 2);
    assert_eq!(count(&pc), 0);
    pc.output(0x21, 0);
    pc.run(20);
    assert_eq!(count(&pc), 1);
}

#[test]
fn an_unfinished_routine_holds_off_the_next() {
    // STI; and never say that it has finished: JMP to itself
    let mut pc = with_routine(8, &[], &[0xFB, 0xEB, 0xFE]);
    pc.run(RATE / 10);
    pc.press(Key::A);
    pc.run(RATE);
    assert_eq!(count(&pc), 1);
    assert_eq!(pc.interrupts.busy, 1);
    // The keyboard matters less than the timer, so it waits too.
    assert_eq!(pc.interrupts.asked, 0b11);
    pc.output(0x20, 0x20);
    assert_eq!(pc.tick(), Event::Interrupted(8));
}

#[test]
fn halting_waits_for_the_timer() {
    // HLT; INC BX; JMP to HLT
    let mut pc = slow_pc(&[0xF4, 0x43, 0xEB, 0xFC]);
    pc.cpu.set_bx(0);
    let (before, steps) = (time(&pc), pc.steps);
    pc.run(RATE);
    assert_eq!((time(&pc) - before, pc.cpu.bx()), (18, 18));
    // The time passed, and hardly anything ran.
    assert_eq!(pc.cpu.ticks, RATE);
    assert!(pc.steps - steps < 500);
}

#[test]
fn nothing_can_wake_it() {
    // CLI; HLT
    let mut pc = slow_pc(&[0xFA, 0xF4]);
    assert_eq!(pc.run(RATE), Some(Event::Stopped(Stop::Halted)));
    // MOV AL,FF; OUT 21,AL; HLT
    let mut pc = slow_pc(&[0xB0, 0xFF, 0xE6, 0x21, 0xF4]);
    assert_eq!(pc.run(RATE), Some(Event::Stopped(Stop::Halted)));
}

#[test]
fn time_passes_while_a_program_waits_for_a_key() {
    // XOR AX,AX; INT 16; JMP to itself
    let mut pc = slow_pc(&[0x31, 0xC0, 0xCD, 0x16, 0xEB, 0xFE]);
    let before = time(&pc);
    assert_eq!(pc.run(RATE), None);
    assert_eq!((pc.cpu.ticks, time(&pc) - before), (RATE, 18));
    pc.press(Key::Left);
    pc.run(RATE / 100);
    assert_eq!(pc.cpu.ax(), 0x4B00);

    // Without anybody at the keyboard, the app hears of it.
    let mut pc = pc_with(&[0x31, 0xC0, 0xCD, 0x16, 0xEB, 0xFE], "");
    let request = Request {
        interrupt: 0x16,
        number: 0,
    };
    assert_eq!(pc.run(RATE), Some(Event::Waiting(request)));
    pc.type_text(b"k");
    pc.run(10);
    assert_eq!(pc.cpu.ax(), 0x256B);
}

/// A keyboard routine of the program's own, which notes each number from 0400 on.
fn game() -> Pc {
    let routine = [
        0x50, 0x53, // PUSH AX; PUSH BX
        0xE4, 0x60, // IN AL,60
        0x2E, 0x8B, 0x1E, 0x00, 0x03, // MOV BX,CS:[0300]
        0x2E, 0x88, 0x87, 0xFF, 0x03, // MOV CS:[BX+03FF],AL
        0xB0, 0x20, 0xE6, 0x20, // MOV AL,20; OUT 20,AL
        0x5B, 0x58, 0xCF, // POP BX; POP AX; IRET
    ];
    with_routine(9, &[], &routine)
}

#[test]
fn two_keys_are_held_at_once() {
    let mut pc = game();
    pc.press(Key::Left);
    pc.press(Key::Space);
    pc.run(RATE / 10);
    assert_eq!(pc.keyboard.held, [Key::Left, Key::Space]);
    assert_eq!(get(&pc, 0x400, count(&pc)), [0xE0, 0x4B, 0x39]);
    pc.release(Key::Left);
    pc.release(Key::Space);
    pc.release(Key::Up); // which wasn't down
    pc.run(RATE / 10);
    assert_eq!(
        get(&pc, 0x400, count(&pc)),
        [0xE0, 0x4B, 0x39, 0xE0, 0xCB, 0xB9]
    );
    // The BIOS never heard of them.
    assert_eq!(pc.peek_word(0x41A), pc.peek_word(0x41C));
}

#[test]
fn a_routine_in_front_calls_the_old_one() {
    // JMP far F000:0009, after counting.
    let mut pc = with_routine(9, &[], &[0xEA, 0x09, 0x00, 0x00, 0xF0]);
    pc.press(Key::Q);
    pc.release(Key::Q);
    pc.run(RATE / 10);
    assert_eq!(count(&pc), 2);
    assert_eq!(pc.peek_word(0x41E), 0x1071);
    // The same with the timer.
    let mut pc = with_routine(8, &[], &[0xEA, 0x08, 0x00, 0x00, 0xF0]);
    let before = time(&pc);
    pc.run(RATE);
    assert_eq!((count(&pc), time(&pc) - before), (18, 18));
    // And one that the BIOS calls after its own work.
    let mut pc = with_routine(0x1C, &[], &[0xCF]);
    pc.run(RATE);
    assert_eq!(count(&pc), 18);
}

fn hold(pc: &mut Pc, keys: &[Key]) {
    for key in keys {
        pc.press(*key);
    }
    for key in keys.iter().rev() {
        pc.release(*key);
    }
    pc.run(RATE / 10);
}

/// The characters and numbers that wait in the BIOS's notes.
fn waiting(pc: &Pc) -> Vec<u16> {
    let (mut at, end) = (pc.peek_word(0x41A), pc.peek_word(0x41C));
    let mut all = Vec::new();
    while at != end {
        all.push(pc.peek_word(0x400 + at as u32));
        at = if at + 2 == 0x3E { 0x1E } else { at + 2 };
    }
    all
}

#[test]
fn keys_type_characters() {
    use Key::*;
    let idle = [0xEB, 0xFE];
    let cases: &[(&[Key], &[u16])] = &[
        (&[A], &[0x1E61]),
        (&[LeftShift, A], &[0x1E41]),
        (&[RightShift, Digit1], &[0x0221]),
        (&[LeftControl, C], &[0x2E03]),
        (&[RightControl, LeftBracket], &[0x1A1B]),
        (&[LeftAlt, X], &[0x2D00]),
        (&[RightAlt, Digit0], &[0x8100]),
        (&[Enter], &[0x1C0D]),
        (&[LeftShift, Tab], &[0x0F00]),
        (&[Escape], &[0x011B]),
        (&[F1], &[0x3B00]),
        (&[LeftShift, F10], &[0x5D00]),
        (&[LeftAlt, F1], &[0x6800]),
        (&[F12], &[0x8600]),
        (&[Up], &[0x48E0]),
        (&[LeftControl, Left], &[0x73E0]),
        (&[Keypad8], &[0x4800]),
        (&[LeftShift, Keypad8], &[0x4838]),
        (&[KeypadEnter], &[0xE00D]),
        (&[KeypadPlus], &[0x4E2B]),
        (&[Slash], &[0x352F]),
        (&[Backslash], &[0x2B5C]),
        (&[LeftShift], &[]),
    ];
    for (keys, expected) in cases {
        let mut pc = slow_pc(&idle);
        hold(&mut pc, keys);
        assert_eq!(waiting(&pc), *expected, "{keys:?}");
        assert_eq!(pc.peek(0x417), 0, "{keys:?}");
    }
    // Two that stay on until they are pressed again.
    let mut pc = slow_pc(&idle);
    for (key, bit) in [(CapsLock, 0x40), (NumLock, 0x20)] {
        hold(&mut pc, &[key]);
        assert_eq!(pc.peek(0x417) & bit, bit);
    }
    hold(&mut pc, &[A]);
    hold(&mut pc, &[LeftShift, A]);
    hold(&mut pc, &[Digit1]);
    hold(&mut pc, &[Keypad8]);
    assert_eq!(waiting(&pc), [0x1E41, 0x1E61, 0x0231, 0x4838]);
}

#[test]
fn there_is_room_for_15_keys() {
    let mut pc = slow_pc(&[0xEB, 0xFE]);
    for key in Key::ALL.iter().skip(1).take(17) {
        hold(&mut pc, &[*key]);
    }
    let kept = waiting(&pc);
    assert_eq!(kept.len(), 15);
    assert_eq!((kept[0], kept[14]), (0x0231, 0x1071));
}

#[test]
fn dos_reads_what_is_typed() {
    // MOV AH,8; INT 21; JMP to itself
    let mut pc = slow_pc(&[0xB4, 0x08, 0xCD, 0x21, 0xEB, 0xFE]);
    pc.run(RATE / 10);
    hold(&mut pc, &[Key::LeftShift, Key::A]);
    assert_eq!(pc.cpu.al(), b'A');

    // A key without a character gives 0, and then its number.
    let mut pc = slow_pc(&[0xB4, 0x08, 0xCD, 0x21, 0xEB, 0xFA]);
    pc.press(Key::Up);
    let mut seen = Vec::new();
    while seen.len() < 2 {
        if let Event::Answered(
            Request {
                interrupt: 0x21, ..
            },
            _,
        ) = pc.tick()
        {
            seen.push(pc.cpu.al());
        }
    }
    assert_eq!(seen, [0, 0x48]);

    // A line, with a correction, as it is typed.
    // MOV AH,0A; MOV DX,0200; INT 21; JMP to itself
    let mut pc = slow_pc(&[0xB4, 0x0A, 0xBA, 0x00, 0x02, 0xCD, 0x21, 0xEB, 0xFE]);
    pc.poke(at(0x200).linear(), 10);
    hold(&mut pc, &[Key::H]);
    hold(&mut pc, &[Key::O]);
    assert_eq!(pc.video.text().unwrap()[0].trim_end(), "ho");
    for key in [Key::Left, Key::Backspace, Key::I, Key::Enter] {
        hold(&mut pc, &[key]);
    }
    assert_eq!(get(&pc, 0x201, 4), b"\x02hi\r");
    assert_eq!(pc.video.text().unwrap()[0].trim_end(), "hi");

    // Keys from before don't count here: MOV AX,0C08; INT 21; JMP to itself
    let mut pc = slow_pc(&[0xB8, 0x08, 0x0C, 0xCD, 0x21, 0xEB, 0xFE]);
    pc.poke_all(0x41A, &[0x1E, 0, 0x20, 0]);
    pc.poke_word(0x41E, 0x1E61);
    pc.run(RATE / 10);
    hold(&mut pc, &[Key::B]);
    assert_eq!(pc.cpu.ax(), 0x0C62);
}

#[test]
fn the_same_keys_at_the_same_ticks_give_the_same() {
    let play = |pieces: &[u64]| {
        let mut pc = game();
        for key in [Key::Left, Key::Space, Key::Escape] {
            pc.press(key);
            for &ticks in pieces {
                pc.run(ticks);
            }
            pc.release(key);
            pc.run(40_000);
        }
        pc
    };
    let once = play(&[60_000]);
    assert!(once == play(&[60_000]));
    // However an app divides the time.
    assert!(once == play(&[1, 59_000, 999]));
}

#[test]
fn ports_without_anything_are_noted() {
    let mut pc = slow_pc(&[0xEB, 0xFE]);
    pc.output(0x388, 4);
    assert_eq!(pc.input(0x388), 0xFF);
    assert_eq!(pc.input(0x201), 0xFF);
    pc.input(0x60);
    assert!(pc.tried_ports.iter().eq(&[0x201, 0x388]));
}

#[test]
fn waiting_for_a_while() {
    // MOV AH,86; MOV CX,1; MOV DX,86A0 (100,000 millionths of a second); INT 15; JMP to itself
    let mut pc = slow_pc(&[
        0xB4, 0x86, 0xB9, 0x01, 0x00, 0xBA, 0xA0, 0x86, 0xCD, 0x15, 0xEB, 0xFE,
    ]);
    while pc.next_address() != at(0x10A) {
        pc.tick();
    }
    let ticks = pc.cpu.ticks;
    assert!((100_000..100_100).contains(&ticks), "{ticks}");
}

#[test]
fn a_timer_routine_does_not_disturb_a_delay() {
    // Its own delay of 1,000 millionths of a second is refused, as one is going on:
    // PUSHA; MOV AX,8600; XOR CX,CX; MOV DX,03E8; INT 15; MOV CS:[0302],AX; POPA; IRET
    let routine = [
        0x60, 0xB8, 0x00, 0x86, 0x31, 0xC9, 0xBA, 0xE8, 0x03, 0xCD, 0x15, 0x2E, 0xA3, 0x02, 0x03,
        0x61, 0xCF,
    ];
    // MOV AX,8600; MOV CX,3; MOV DX,0D40 (200,000); INT 15; INC word CS:[0304]
    let setup = [
        0xB8, 0x00, 0x86, 0xB9, 0x03, 0x00, 0xBA, 0x40, 0x0D, 0xCD, 0x15, 0x2E, 0xFF, 0x06, 0x04,
        0x03,
    ];
    let mut pc = with_routine(0x1C, &setup, &routine);
    pc.run(190_000);
    assert_eq!(pc.peek_word(at(0x304).linear()), 0);
    assert_eq!((count(&pc), pc.peek_word(at(0x302).linear())), (3, 0x8300));
    pc.run(12_000);
    assert_eq!(pc.peek_word(at(0x304).linear()), 1);
    // By itself, the routine's delay is fine.
    pc.run(RATE / 10);
    assert_eq!(pc.peek_word(at(0x302).linear()), 0x8600);
}

#[test]
fn keys_can_be_read_without_interrupts() {
    // CLI; again: IN AL,64; TEST AL,1; JZ again; IN AL,60; MOV [BX+0300],AL; INC BX; JMP again
    let mut pc = slow_pc(&[
        0xFA, 0xE4, 0x64, 0xA8, 0x01, 0x74, 0xFA, 0xE4, 0x60, 0x88, 0x87, 0x00, 0x03, 0x43, 0xEB,
        0xF1,
    ]);
    pc.cpu.set_bx(0);
    pc.run(20);
    pc.press(Key::Left);
    pc.release(Key::Left);
    pc.run(RATE / 10);
    assert_eq!(get(&pc, 0x300, 5), [0xE0, 0x4B, 0xE0, 0xCB, 0]);
}

#[test]
fn a_program_asks_for_the_time() {
    // INT 1A; JMP to itself
    let mut pc = slow_pc(&[0xCD, 0x1A, 0xEB, 0xFE]);
    pc.cpu.set_ax(0x0200);
    pc.run(3);
    assert_eq!((pc.cpu.cx(), pc.cpu.dx()), (0x1200, 0));
    pc.poke_word(0x46C, 0xAF);
    pc.poke_word(0x46E, 0x18);
    // At midnight the count starts again, and the next one to ask is told.
    pc.run(RATE / 10);
    assert!(time(&pc) < 2);
    pc.cpu.jump_to(0x742, 0x100);
    pc.cpu.set_ax(0);
    pc.run(3);
    assert_eq!((pc.cpu.al(), pc.cpu.cx()), (1, 0));
    pc.cpu.jump_to(0x742, 0x100);
    pc.cpu.set_ax(0);
    pc.run(3);
    assert_eq!(pc.cpu.al(), 0);
}

#[test]
fn there_is_no_mouse() {
    // XOR AX,AX; INT 33; JMP to itself
    let mut pc = slow_pc(&[0x31, 0xC0, 0xCD, 0x33, 0xEB, 0xFE]);
    pc.run(10);
    assert_eq!((pc.cpu.ax(), pc.stopped), (0, None));
}

#[test]
fn a_key_has_a_name() {
    for &key in Key::ALL {
        assert_eq!(Key::named(&key.name().to_uppercase()), Some(key));
    }
    assert_eq!(Key::named("any"), None);
    let mut codes: Vec<_> = Key::ALL.iter().map(|key| key.code()).collect();
    codes.sort();
    codes.dedup();
    assert_eq!(codes.len(), Key::ALL.len());
}

#[test]
fn asking_dos_still_works_beside_a_timer() {
    let mut pc = common::asking();
    pc.cpu.set_dl(b'x');
    ask(&mut pc, 0x0200).unwrap();
    assert_eq!(pc.video.text().unwrap()[0].trim_end(), "x");
}

#[test]
fn a_change_of_speed_keeps_the_time() {
    // JMP to itself
    let mut pc = slow_pc(&[0xEB, 0xFE]);
    let before = time(&pc);
    pc.press(Key::A);
    pc.run(3 * RATE);
    let now = pc.now();
    pc.set_speed(RATE / 4);
    assert_eq!(pc.now(), now);
    assert_eq!(pc.ticks_per_second, RATE / 4);
    pc.run(3 * RATE / 4);
    pc.set_speed(20 * RATE);
    pc.run(4 * 20 * RATE);
    // Ten seconds in all.
    assert_eq!(time(&pc) - before, 182);
    let passed = |from: emu6502_pc::DateTime| from.minute as u64 * 60 + from.second as u64;
    assert_eq!(passed(pc.now()) - passed(now), 7);
    assert_eq!(waiting(&pc), [0x1E61]);
}

#[test]
fn a_change_of_speed_keeps_a_delay() {
    // Wait for a second: MOV AH,86; MOV CX,F; MOV DX,4240; INT 15; JMP to itself
    let wait = [
        0xB4, 0x86, 0xB9, 0x0F, 0x00, 0xBA, 0x40, 0x42, 0xCD, 0x15, 0xEB, 0xFE,
    ];
    let mut pc = slow_pc(&wait);
    pc.run(RATE / 2);
    pc.set_speed(RATE * 2);
    pc.run(RATE * 9 / 10);
    assert!(pc.arrived().is_some());
    pc.run(RATE / 5);
    assert_eq!(pc.next_address(), at(0x10A));
    // No speed at all would divide by zero.
    pc.set_speed(0);
    assert_eq!(pc.ticks_per_second, 1);
}

#[test]
fn a_character_finds_its_key() {
    // JMP to itself
    let mut pc = slow_pc(&[0xEB, 0xFE]);
    for character in ('\x20'..='\x7E').chain(['\r', '\t', '\x08', '\x1B']) {
        let (key, needs_shift) = Key::for_char(character).unwrap();
        let keys = [Key::LeftShift, key];
        hold(&mut pc, if needs_shift { &keys } else { &keys[1..] });
        let typed = waiting(&pc).pop().unwrap() as u8 as char;
        assert_eq!(typed, character, "{key:?}");
        // Forget what waits, so that there is room.
        let first = pc.peek_word(0x41A);
        pc.poke_word(0x41C, first);
    }
    assert_eq!(Key::for_char('\n'), Some((Key::Enter, false)));
    assert_eq!(Key::for_char('é'), None);
}

#[test]
fn hardware_that_isnt_there_has_a_name() {
    let mut pc = slow_pc(&[0xEB, 0xFE]);
    assert!(pc.missing_hardware().is_empty());
    pc.output(0x388, 1);
    pc.input(0x389);
    pc.input(0x201);
    pc.input(0x5A0);
    assert_eq!(
        pc.missing_hardware(),
        [
            "joystick (port 201)",
            "AdLib sound card (ports 388, 389)",
            "something unknown (port 5A0)",
        ]
    );
    // A program that tries everything doesn't get an endless list.
    for port in 0x600..0x700 {
        pc.input(port);
    }
    let last = pc.missing_hardware().pop().unwrap();
    assert_eq!(
        last,
        "something unknown (ports 5A0, 600, 601, 602 and 253 more)"
    );
}

#[test]
fn a_timer_that_an_app_sets_to_count_from_0_doesnt_crash() {
    // A program can't do this, as 0 stands for 65,536 there.
    let mut pc = slow_pc(&[0xEB, 0xFE]);
    for channel in &mut pc.timer.channels {
        channel.from = 0;
    }
    pc.run(1000);
    pc.input(0x40);
    pc.input(0x61);
}
