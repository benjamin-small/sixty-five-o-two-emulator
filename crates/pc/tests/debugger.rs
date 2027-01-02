//! Pausing, stepping, looking ahead and going back.

mod common;

use common::{at, get, name, pc_with, put};
use emu6502_pc::x86::Flags;
use emu6502_pc::{
    Address, Asked, Breakpoint, CallKind, Cause, Condition, Debugger, Event, Goal, History, Key,
    Pause, Pc, Request, Stop, Subject, Touch, When,
};

const PLENTY: u64 = 10_000;

fn linear(offset: u16) -> u32 {
    at(offset).linear()
}

fn condition(text: &str) -> Condition {
    let find = |place: &str| {
        let (segment, offset) = place.split_once(':')?;
        let number = |text| u16::from_str_radix(text, 16).ok();
        let (segment, offset) = (number(segment)?, number(offset)?);
        Some(Address { segment, offset }.linear())
    };
    Condition::parse(text, find).unwrap()
}

/// A near routine, a far one, one that removes its own arguments, and DOS.
#[rustfmt::skip]
const ROUTINES: &[u8] = &[
    0xE8, 0x1D, 0x00,             // 100: CALL 120
    0x9A, 0x30, 0x01, 0x42, 0x07, // 103: CALL 0742:0130
    0x50,                         // 108: PUSH AX
    0xE8, 0x34, 0x00,             // 109: CALL 140
    0xB4, 0x02,                   // 10C: MOV AH,2
    0xB2, 0x41,                   // 10E: MOV DL,41
    0xCD, 0x21,                   // 110: INT 21
    0xCD, 0x20,                   // 112: INT 20
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0x40, 0xE8, 0x2C, 0x00, 0xC3, // 120: INC AX; CALL 150; RET
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0x41, 0xCB,                   // 130: INC CX; RETF
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0xC2, 0x02, 0x00,             // 140: RET 2
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0x42, 0xC3,                   // 150: INC DX; RET
];

#[test]
fn it_pauses_before_an_instruction() {
    let mut pc = pc_with(ROUTINES, "");
    let mut debugger = Debugger::default();
    debugger.add(Breakpoint::new(linear(0x120), When::Run));
    let (ran, pause) = debugger.run(&mut pc, PLENTY);
    assert_eq!(ran, 1);
    assert_eq!(
        pause,
        Pause::Reached {
            breakpoint: 0,
            address: at(0x120)
        }
    );
    assert_eq!(debugger.breakpoints[0].hits, 1);
    // Running again moves on.
    let end = Pause::Stopped(Stop::Finished { code: 0 });
    assert_eq!(debugger.run(&mut pc, PLENTY).1, end);
    debugger.breakpoints[0].enabled = false;
    let mut pc = pc_with(ROUTINES, "");
    assert_eq!(debugger.run(&mut pc, PLENTY).1, end);
}

#[test]
fn a_place_has_many_names() {
    // JMP 0752:0000, and there NOP
    let mut pc = pc_with(&[0xEA, 0x08, 0x00, 0x52, 0x07, 0, 0, 0, 0x90], "");
    let mut debugger = Debugger::default();
    debugger.add(Breakpoint::new(linear(0x108), When::Run));
    let address = Address {
        segment: 0x0752,
        offset: 8,
    };
    let pause = debugger.run(&mut pc, PLENTY).1;
    assert_eq!(
        pause,
        Pause::Reached {
            breakpoint: 0,
            address
        }
    );
}

#[test]
fn a_condition_must_hold() {
    // again: INC AX; JMP again
    let mut pc = pc_with(&[0x40, 0xEB, 0xFD], "");
    let mut debugger = Debugger::default();
    debugger.add(Breakpoint {
        condition: Some(condition("ax = 12")),
        ..Breakpoint::new(linear(0x101), When::Run)
    });
    debugger.run(&mut pc, PLENTY);
    assert_eq!(pc.cpu.ax(), 0x12);
}

#[test]
fn conditions_are_read_and_checked() {
    let mut pc = pc_with(&[0x90], "");
    pc.cpu.registers[0] = 0x1234_5678;
    pc.cpu.flags.set_zero(true);
    put(&mut pc, 0x200, &[0x34, 0x12]);
    for text in [
        "ax = 5678",
        "AH = 56",
        "al<79",
        "eax > 12345677",
        "zf = 1",
        "cf <> 1",
        "cs = 742",
        "ip = 100",
        "0742:0200 = 34",
        "word 0742:0200 = 1234",
        "sp != 0",
    ] {
        assert!(condition(text).holds(&pc), "{text}");
    }
    for (text, shown) in [
        ("ax=5", "AX = 0005"),
        ("eax>5", "EAX > 00000005"),
        ("ah != 1", "AH <> 01"),
        ("zf=1", "ZF = 1"),
        ("0742:0200=5", "$07620 = 05"),
        ("word 0742:0200=5", "word $07620 = 0005"),
    ] {
        assert_eq!(condition(text).to_string(), shown);
    }
    for (text, message) in [
        ("ax", "comparison"),
        ("ax =< 5", "not a hexadecimal"),
        ("al = 100", "from 00 to FF"),
        ("zf = 2", "0 or 1"),
        ("bogus = 1", "not a register"),
    ] {
        let error = Condition::parse(text, |_| None).unwrap_err().to_string();
        assert!(error.contains(message), "{text}: {error}");
    }
}

#[test]
fn a_word_counts_for_each_of_its_bytes() {
    // MOV AX,1234; MOV [200],AX; MOV AX,[200]
    let program = [
        0xB8, 0x34, 0x12, 0xA3, 0x00, 0x02, 0xA1, 0x00, 0x02, 0xCD, 0x20,
    ];
    let mut pc = pc_with(&program, "");
    let mut debugger = Debugger::default();
    for when in [When::Changed, When::Read] {
        debugger.add(Breakpoint::new(linear(0x201), when));
    }
    let touch = Touch {
        address: linear(0x201),
        from: 0,
        to: 0x12,
    };
    let by = Cause::Instruction(at(0x103));
    let pause = Pause::Touched {
        breakpoint: 0,
        touch,
        by,
    };
    assert_eq!(debugger.run(&mut pc, PLENTY).1, pause);
    let touch = Touch {
        from: 0x12,
        ..touch
    };
    let by = Cause::Instruction(at(0x106));
    let pause = Pause::Touched {
        breakpoint: 1,
        touch,
        by,
    };
    assert_eq!(debugger.run(&mut pc, PLENTY).1, pause);
}

#[test]
fn writing_the_same_value_isnt_a_change() {
    // MOV byte [200],0; MOV byte [200],0
    let program = [0xC6, 0x06, 0x00, 0x02, 0x00, 0xCD, 0x20];
    let run = |when, address| {
        let mut pc = pc_with(&program, "");
        let mut debugger = Debugger::default();
        debugger.add(Breakpoint::new(address, when));
        debugger.run(&mut pc, PLENTY).1
    };
    assert!(matches!(
        run(When::Written, linear(0x200)),
        Pause::Touched { .. }
    ));
    assert!(matches!(
        run(When::Changed, linear(0x200)),
        Pause::Stopped(_)
    ));
}

#[test]
fn a_repeated_instruction_is_one_step() {
    // MOV CX,100; MOV DI,200; MOV AL,55; REP STOSB; INT 20
    let program = [0xB9, 0, 1, 0xBF, 0, 2, 0xB0, 0x55, 0xF3, 0xAA, 0xCD, 0x20];
    let mut pc = pc_with(&program, "");
    let mut debugger = Debugger::default();
    for _ in 0..4 {
        debugger.goal = Some(Goal::Instruction);
        assert_eq!(debugger.run(&mut pc, PLENTY).1, Pause::Arrived);
    }
    assert_eq!(pc.next_address(), at(0x10A));
    assert_eq!(pc.steps, 4);
    // Changing one of those bytes pauses once it is done.
    let mut pc = pc_with(&program, "");
    debugger.add(Breakpoint::new(linear(0x280), When::Changed));
    let pause = debugger.run(&mut pc, PLENTY).1;
    let by = Cause::Instruction(at(0x108));
    assert!(matches!(pause, Pause::Touched { by: it, .. } if it == by));
    assert_eq!(pc.next_address(), at(0x10A));
}

#[test]
fn it_pauses_before_a_request() {
    let mut pc = pc_with(ROUTINES, "");
    let mut debugger = Debugger::default();
    debugger.add(Breakpoint::for_dos(None));
    let request = Request {
        interrupt: 0x21,
        number: 2,
    };
    let pause = debugger.run(&mut pc, PLENTY).1;
    assert_eq!(
        pause,
        Pause::Asked {
            breakpoint: 0,
            request
        }
    );
    assert_eq!(pc.next_address(), at(0x110));
    assert_eq!(pc.printed.len(), 0);
    // Not a second time on the way there. INT 20 isn't one of INT 21's.
    let pause = debugger.run(&mut pc, PLENTY).1;
    assert_eq!(pause, Pause::Stopped(Stop::Finished { code: 0 }));

    // One by its number, and one of any interrupt.
    let mut pc = pc_with(ROUTINES, "");
    let any = When::Asked {
        interrupt: None,
        number: None,
    };
    debugger.breakpoints = vec![Breakpoint::for_dos(Some(0x3D)), Breakpoint::new(0, any)];
    let pauses: Vec<u8> = (0..2)
        .map(|_| match debugger.run(&mut pc, PLENTY).1 {
            Pause::Asked {
                breakpoint: 1,
                request,
            } => request.interrupt,
            pause => panic!("{pause:?}"),
        })
        .collect();
    assert_eq!(pauses, [0x21, 0x20]);
}

#[test]
fn a_request_by_way_of_the_programs_own_routine() {
    // PUSHF; CALL F000:0021
    let mut pc = pc_with(&[0x9C, 0x9A, 0x21, 0x00, 0x00, 0xF0, 0xCD, 0x20], "");
    pc.cpu.set_ax(0x0200);
    let mut debugger = Debugger::default();
    debugger.add(Breakpoint::for_dos(Some(2)));
    assert!(matches!(
        debugger.run(&mut pc, PLENTY).1,
        Pause::Asked { .. }
    ));
    assert_eq!(pc.next_address().segment, 0xF000);
}

#[test]
fn dos_can_be_the_cause() {
    // MOV AH,47; MOV SI,200; MOV DL,0; INT 21; INT 20: which folder is this?
    let mut pc = pc_with(
        &[0xB4, 0x47, 0xBE, 0, 2, 0xB2, 0, 0xCD, 0x21, 0xCD, 0x20],
        "",
    );
    put(&mut pc, 0x200, b"x");
    let mut debugger = Debugger::default();
    debugger.add(Breakpoint::new(linear(0x200), When::Changed));
    let request = Request {
        interrupt: 0x21,
        number: 0x47,
    };
    let pause = debugger.run(&mut pc, PLENTY).1;
    assert!(matches!(pause, Pause::Touched { by: Cause::Request(it), .. } if it == request));
}

#[test]
fn calls_are_kept_and_stepped_over() {
    let mut pc = pc_with(ROUTINES, "");
    let mut debugger = Debugger::default();
    let mut places = Vec::new();
    while debugger.step_over(&mut pc, PLENTY).1 == Pause::Arrived {
        places.push(pc.next_address().offset);
        assert_eq!(debugger.calls, []);
    }
    assert_eq!(places, [0x103, 0x108, 0x109, 0x10C, 0x10E, 0x110, 0x112]);

    let mut pc = pc_with(ROUTINES, "");
    debugger.run_to(&mut pc, linear(0x150), PLENTY);
    let calls: Vec<_> = debugger
        .calls
        .iter()
        .map(|it| (it.from, it.to, it.back))
        .collect();
    let expected = [
        (at(0x100), at(0x120), at(0x103)),
        (at(0x121), at(0x150), at(0x124)),
    ];
    assert_eq!(calls, expected);
    assert!(matches!(
        debugger.step_out(&mut pc, PLENTY),
        Some((_, Pause::Arrived))
    ));
    assert_eq!(pc.next_address(), at(0x124));
    assert!(matches!(
        debugger.step_out(&mut pc, PLENTY),
        Some((_, Pause::Arrived))
    ));
    assert_eq!(pc.next_address(), at(0x103));
    assert_eq!(debugger.step_out(&mut pc, PLENTY), None);

    debugger.run_to(&mut pc, linear(0x130), PLENTY);
    assert_eq!(debugger.calls[0].kind, CallKind::Far);
    debugger.step_out(&mut pc, PLENTY);
    debugger.run_to(&mut pc, linear(0x110), PLENTY);
    debugger.goal = Some(Goal::Instruction);
    debugger.run(&mut pc, PLENTY);
    assert_eq!(debugger.calls[0].kind, CallKind::Asked(0x21));
    debugger.step_out(&mut pc, PLENTY);
    assert_eq!(pc.next_address(), at(0x112));
}

#[test]
fn a_step_can_pause_on_the_way_and_wait_for_keys() {
    // MOV AH,1; INT 21; INT 20
    let mut pc = pc_with(&[0xB4, 0x01, 0xCD, 0x21, 0xCD, 0x20], "");
    let mut debugger = Debugger::default();
    debugger.step_over(&mut pc, PLENTY);
    let request = Request {
        interrupt: 0x21,
        number: 1,
    };
    assert_eq!(
        debugger.step_over(&mut pc, PLENTY).1,
        Pause::Waiting(request)
    );
    pc.type_text(b"k");
    assert_eq!(debugger.run(&mut pc, PLENTY).1, Pause::Arrived);
    assert_eq!((pc.next_address(), pc.cpu.al()), (at(0x104), b'k'));
}

#[test]
fn looking_ahead_changes_nothing() {
    let mut pc = pc_with(&[0xA3, 0x00, 0x02, 0x74, 0x10, 0xF3, 0xAA], "");
    pc.cpu.set_ax(0x1234);
    let before = pc.clone();
    let ahead = pc.look_ahead();
    let bytes: Vec<_> = ahead
        .accesses
        .iter()
        .map(|it| (it.address, it.to))
        .collect();
    assert_eq!(bytes, [(linear(0x200), 0x34), (linear(0x201), 0x12)]);
    assert_eq!((ahead.event, ahead.takes_branch()), (Event::Done, None));
    assert!(pc == before);
    pc.tick();
    assert_eq!(pc.look_ahead().takes_branch(), Some(false));
    pc.cpu.flags.set_zero(true);
    assert_eq!(pc.look_ahead().takes_branch(), Some(true));
}

/// Writes ABC to a file a letter at a time, copies 256 bytes in between, and calls a routine.
#[rustfmt::skip]
const WRITER: &[u8] = &[
    0xB4, 0x3C, 0x31, 0xC9,       // 100: MOV AH,3C; XOR CX,CX
    0xBA, 0x40, 0x01,             // 104: MOV DX,140
    0xCD, 0x21, 0x89, 0xC3,       // 107: INT 21; MOV BX,AX
    0xE8, 0x07, 0x00,             // 10B: CALL 115
    0xFE, 0x06, 0x48, 0x01,       // 10E: INC byte [148]
    0xEB, 0xF7,                   // 112: JMP 10B
    0x90,
    0xB9, 0x01, 0x00,             // 115: MOV CX,1
    0xBA, 0x48, 0x01,             // 118: MOV DX,148
    0xB4, 0x40, 0xCD, 0x21,       // 11B: MOV AH,40; INT 21
    0xBE, 0x00, 0x01,             // 11F: MOV SI,100
    0xBF, 0x00, 0x04,             // 122: MOV DI,400
    0xB9, 0x80, 0x00, 0xFC,       // 125: MOV CX,80; CLD
    0xF3, 0xA5, 0xC3,             // 129: REP MOVSW; RET
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    b'O', b'U', b'T', b'.', b'T', b'X', b'T', 0, b'A',
];

#[test]
fn going_back_restores_everything() {
    let mut pc = pc_with(WRITER, "");
    let mut debugger = Debugger::default();
    let mut history = History::default();
    history.every = 500;
    // Every moment on the way, to compare with.
    let mut moments: Vec<(Pc, Debugger)> = Vec::new();
    while pc.steps < 200 {
        moments.push((pc.clone(), debugger.clone()));
        debugger.goal = Some(Goal::Instruction);
        history.run(&mut debugger, &mut pc, PLENTY);
    }
    assert!(history.copies.len() > 3);
    assert!(pc.drive.file(name("OUT.TXT")).unwrap().contents.len() > 5);
    for back in [1, 2, 7, 30, 1, 90] {
        assert_eq!(history.back(&mut debugger, &mut pc, back), back);
        let (then, debugger_then) = &moments[pc.steps as usize];
        assert!(pc == *then, "{back} back to {}", pc.steps);
        assert_eq!(debugger.calls, debugger_then.calls);
    }
    // Further than there is.
    let steps = pc.steps;
    assert_eq!(history.back(&mut debugger, &mut pc, 1_000), steps);
    assert!(pc == moments[0].0);
    assert!(pc.drive.files.is_empty());
    assert!(!history.can_go_back(&pc));
}

#[test]
fn going_back_from_partway_through_a_copy() {
    let mut pc = pc_with(WRITER, "");
    let (mut debugger, mut history) = (Debugger::default(), History::default());
    debugger.goal = Some(Goal::Address(linear(0x129)));
    history.run(&mut debugger, &mut pc, PLENTY);
    let before = pc.clone();
    assert_eq!(
        history.run(&mut debugger, &mut pc, 50),
        (50, Pause::TickLimit)
    );
    assert!(pc.repeats);
    assert_eq!(history.back(&mut debugger, &mut pc, 1), 1);
    assert!(pc == before);
}

#[test]
fn going_back_keeps_a_key_from_partway_through_a_copy() {
    // again: MOV CX,1000; MOV DI,0200; REP STOSB; JMP again
    let program = [0xB9, 0, 0x10, 0xBF, 0, 2, 0xF3, 0xAA, 0xEB, 0xF6];
    let mut pc = pc_with(&program, "");
    let (mut debugger, mut history) = (Debugger::default(), History::default());
    history.run(&mut debugger, &mut pc, 1_000);
    assert!(pc.repeats);
    let before = pc.steps;
    pc.press(Key::A);
    history.changed();
    // The key's routine, and more of the program.
    let mut moments = Vec::new();
    for _ in 0..40 {
        debugger.goal = Some(Goal::Instruction);
        history.run(&mut debugger, &mut pc, PLENTY);
        moments.push(pc.clone());
    }
    for then in moments.iter().rev().skip(1) {
        assert_eq!(history.back(&mut debugger, &mut pc, 1), 1);
        assert!(pc == *then, "at step {}", then.steps);
    }
    // Then to the start of the copy, when nobody had pressed it yet.
    assert_eq!(history.back(&mut debugger, &mut pc, 1), 1);
    assert_eq!((pc.steps, pc.repeats), (before, false));
    assert!(pc.keyboard.held.is_empty());
}

#[test]
fn going_back_reaches_no_further_than_the_end_of_a_copy_that_it_has_half_of() {
    let program = [0xB9, 0, 0x10, 0xBF, 0, 2, 0xF3, 0xAA, 0xEB, 0xF6];
    let mut pc = pc_with(&program, "");
    let (mut debugger, mut history) = (Debugger::default(), History::default());
    Debugger::default().run(&mut pc, 1_000);
    assert!(pc.repeats);
    // The first that the history sees of it is this half.
    for _ in 0..3 {
        debugger.goal = Some(Goal::Instruction);
        history.run(&mut debugger, &mut pc, PLENTY);
    }
    assert_eq!(history.back(&mut debugger, &mut pc, 100), 2);
    assert_eq!(pc.next_address(), at(0x108));
    assert!(!history.can_go_back(&pc));
}

#[test]
fn going_back_keeps_what_was_typed() {
    // again: MOV AH,1; INT 21; JMP again
    let mut pc = pc_with(&[0xB4, 0x01, 0xCD, 0x21, 0xEB, 0xFA], "");
    let (mut debugger, mut history) = (Debugger::default(), History::default());
    for key in b"abc" {
        assert!(matches!(
            history.run(&mut debugger, &mut pc, PLENTY).1,
            Pause::Waiting(_)
        ));
        pc.type_text(&[*key]);
        history.changed();
    }
    history.run(&mut debugger, &mut pc, PLENTY);
    assert_eq!(pc.printed.to_vec(), b"abc");
    // The answer, JMP, MOV and INT.
    history.back(&mut debugger, &mut pc, 4);
    assert_eq!(pc.printed.to_vec(), b"ab");
    // And on again, with the key that was pressed then.
    history.run(&mut debugger, &mut pc, 1);
    assert_eq!(pc.printed.to_vec(), b"abc");
    assert_eq!(get(&pc, 0x100, 1), [0xB4]);
}

#[test]
fn going_back_from_the_end() {
    let mut pc = pc_with(ROUTINES, "");
    let (mut debugger, mut history) = (Debugger::default(), History::default());
    history.run(&mut debugger, &mut pc, PLENTY);
    assert!(pc.stopped.is_some());
    history.back(&mut debugger, &mut pc, 1);
    assert_eq!((pc.stopped, pc.next_address()), (None, at(0x112)));
}

/// Prints "Hi", looks for a key five times, opens a file that isn't there and ends.
#[rustfmt::skip]
const ASKER: &[u8] = &[
    0xB4, 0x09, 0xBA, 0x20, 0x01, 0xCD, 0x21, // 100: MOV AH,9; MOV DX,120; INT 21
    0xB9, 0x05, 0x00,                         // 107: MOV CX,5
    0xB4, 0x0B, 0xCD, 0x21, 0xE2, 0xFA,       // 10A: MOV AH,B; INT 21; LOOP 10A
    0xB8, 0x00, 0x3D, 0xBA, 0x23, 0x01,       // 110: MOV AX,3D00; MOV DX,123
    0xCD, 0x21, 0xCD, 0x20,                   // 116: INT 21; INT 20
    0, 0, 0, 0, 0, 0,
    b'H', b'i', b'$',                         // 120
    b'L', b'E', b'V', b'E', b'L', b'1', 0,    // 123
];

fn in_words(asked: &Asked) -> String {
    let result = asked.result.as_deref().unwrap_or("?");
    format!(
        "{} {}x{}: {} -> {result}",
        asked.from, asked.request, asked.times, asked.description
    )
}

#[test]
fn it_keeps_what_the_program_asked_for() {
    let mut pc = pc_with(ASKER, "");
    let mut debugger = Debugger::default();
    debugger.run(&mut pc, PLENTY);
    let asked: Vec<_> = debugger.asked.iter().map(in_words).collect();
    assert_eq!(
        asked,
        [
            "0742:0105 DOS 09x1: print text: \"Hi\" -> done",
            // One that it asks again and again is there once.
            "0742:010C DOS 0Bx5: is there a key? -> done",
            "0742:0116 DOS 3Dx1: open a file: LEVEL1, to read -> failed: there is no such file",
            "0742:0118 INT 20x1: end the program -> the program ended with code 0",
        ]
    );

    let mut pc = pc_with(ASKER, "");
    debugger = Debugger::default();
    debugger.most_asked = 2;
    debugger.run(&mut pc, PLENTY);
    let numbers: Vec<_> = debugger.asked.iter().map(|it| it.request.number).collect();
    assert_eq!(numbers, [0x3D, 0]);
}

#[test]
fn what_it_waits_for_is_there_once() {
    // MOV AH,7; INT 21
    let mut pc = pc_with(&[0xB4, 0x07, 0xCD, 0x21, 0x90], "");
    pc.keyboard.is_live = true;
    let mut debugger = Debugger::default();
    for _ in 0..10 {
        debugger.run(&mut pc, 1_000_000);
    }
    let asked: Vec<_> = debugger.asked.iter().map(in_words).collect();
    assert_eq!(asked, ["0742:0102 DOS 07x1: wait for a key -> ?"]);
    pc.press(emu6502_pc::Key::A);
    debugger.run_to(&mut pc, linear(0x104), 1_000_000);
    assert_eq!(debugger.asked[0].result.as_deref(), Some("\"a\""));
}

#[test]
fn going_back_forgets_what_it_asked_since() {
    let mut pc = pc_with(ASKER, "");
    let (mut debugger, mut history) = (Debugger::default(), History::default());
    history.every = 7;
    let mut moments = Vec::new();
    while pc.stopped.is_none() {
        moments.push((pc.steps, debugger.asked.clone()));
        debugger.goal = Some(Goal::Instruction);
        history.run(&mut debugger, &mut pc, PLENTY);
    }
    for (steps, asked) in moments.iter().rev() {
        let back = pc.steps - steps;
        if back == 0 {
            continue; // Ending isn't a step.
        }
        history.back(&mut debugger, &mut pc, back);
        assert_eq!(&debugger.asked, asked, "at step {steps}");
    }
}

#[test]
fn registers_and_flags_change_by_name() {
    let mut pc = pc_with(ROUTINES, "");
    let set = |pc: &mut Pc, name: &str, value| Subject::named(name).unwrap().set(pc, value);
    let of = |pc: &Pc, name: &str| Subject::named(name).unwrap().value(pc);
    set(&mut pc, "eax", 0x1234_5678);
    set(&mut pc, "ah", 0x9A);
    assert_eq!(of(&pc, "eax"), 0x1234_9A78);
    set(&mut pc, "ax", 0xBCDE);
    assert_eq!(of(&pc, "eax"), 0x1234_BCDE);
    set(&mut pc, "es", 0xB800);
    assert_eq!(pc.cpu.segments[0].base, 0xB_8000);
    set(&mut pc, "ip", 0x0120);
    assert_eq!(pc.next_address(), at(0x120));
    for flag in ["cf", "pf", "af", "zf", "sf", "tf", "if", "df", "of"] {
        let others = pc.cpu.flags.to_bits();
        let before = of(&pc, flag);
        set(&mut pc, flag, 1 - before);
        assert_eq!(of(&pc, flag), 1 - before, "{flag}");
        let changed = pc.cpu.flags.to_bits() ^ others;
        assert_eq!(changed.count_ones(), 1, "{flag}");
    }
    Subject::Byte(0x8000).set(&mut pc, 0x1FF);
    Subject::Word(0x8001).set(&mut pc, 0x1234);
    assert_eq!(get(&pc, 0xBE0, 3), [0xFF, 0x34, 0x12]);
}

/// The offsets of the latest instructions that ran, last one last.
fn just_ran(debugger: &Debugger, count: usize) -> Vec<u16> {
    let latest = debugger.ran.latest(count);
    latest.iter().map(|it| it.offset).collect()
}

#[test]
fn it_knows_which_instructions_just_ran() {
    let mut pc = pc_with(ROUTINES, "");
    let mut debugger = Debugger::default();
    assert_eq!(just_ran(&debugger, 10), []);
    debugger.run_to(&mut pc, linear(0x124), PLENTY);
    assert_eq!(just_ran(&debugger, 10), [0x100, 0x120, 0x121, 0x150, 0x151]);
    assert_eq!(just_ran(&debugger, 2), [0x150, 0x151]);
    assert_eq!(debugger.ran.latest(1)[0], at(0x151));
}

#[test]
fn a_repeated_instruction_ran_once_and_dos_isnt_one() {
    // MOV CX,3; REP STOSB; MOV AH,2; INT 21; NOP
    let code = [0xB9, 3, 0, 0xF3, 0xAA, 0xB4, 2, 0xCD, 0x21, 0x90];
    let mut pc = pc_with(&code, "");
    pc.cpu.set_di(0x400);
    let mut debugger = Debugger::default();
    debugger.run_to(&mut pc, linear(0x109), PLENTY);
    assert_eq!(just_ran(&debugger, 10), [0x100, 0x103, 0x105, 0x107]);
}

#[test]
fn it_forgets_the_oldest_that_ran() {
    // NOP; JMP back
    let mut pc = pc_with(&[0x90, 0xEB, 0xFD], "");
    let mut debugger = Debugger::default();
    debugger.run(&mut pc, 1001);
    let ran = just_ran(&debugger, usize::MAX);
    assert_eq!(ran.len(), emu6502_pc::MOST_RAN);
    assert_eq!(ran[ran.len() - 3..], [0x100, 0x101, 0x100]);
}

#[test]
fn going_back_restores_what_just_ran() {
    let mut pc = pc_with(ROUTINES, "");
    let (mut debugger, mut history) = (Debugger::default(), History::default());
    // A copy every three instructions, so that some of what ran is from before the last.
    history.every = 3;
    let mut seen = vec![just_ran(&debugger, 10)];
    for _ in 0..8 {
        debugger.goal = Some(Goal::Instruction);
        history.run(&mut debugger, &mut pc, PLENTY);
        seen.push(just_ran(&debugger, 10));
    }
    for expected in seen.iter().rev().skip(1) {
        assert_eq!(history.back(&mut debugger, &mut pc, 1), 1);
        assert_eq!(&just_ran(&debugger, 10), expected);
    }
}

#[test]
fn a_call_says_where_its_return_address_is() {
    // What calls, SP before it, and SP after it.
    let cases: [(&[u8], u16, u16); 6] = [
        (&[0xE8, 0, 0], 0x1000, 0x0FFE),
        (&[0x66, 0xE8, 0, 0, 0, 0], 0xFFFE, 0xFFFA),
        (&[0x9A, 0x40, 0x01, 0x42, 0x07], 0x1000, 0x0FFC),
        (&[0x66, 0x9A, 0x40, 0x01, 0, 0, 0x42, 0x07], 0x1000, 0x0FF8),
        (&[0xCD, 0x21], 0x1000, 0x0FFA),
        // Past the bottom of the segment, it goes on at the top.
        (&[0xE8, 0, 0], 0x0000, 0xFFFE),
    ];
    for (program, before, after) in cases {
        let mut pc = pc_with(program, "");
        pc.cpu.registers[4] = before.into();
        let mut debugger = Debugger::default();
        debugger.goal = Some(Goal::Instruction);
        debugger.run(&mut pc, PLENTY);
        let [call] = debugger.calls[..] else {
            panic!("{program:X?} made {} calls", debugger.calls.len());
        };
        assert_eq!(call.stack.offset, before, "{program:X?}");
        assert_eq!(call.frame.offset, after, "{program:X?}");
        assert_eq!(call.frame.segment, pc.cpu.ss());
        assert_eq!(pc.peek_word(call.frame.linear()), call.back.offset);
    }
}

/// MOV EAX,CR0, OR AL,1, MOV CR0,EAX, and then to itself.
const SWITCH: [u8; 10] = [0x0F, 0x20, 0xC0, 0x0C, 1, 0x0F, 0x22, 0xC0, 0xEB, 0xFE];

#[test]
fn a_program_can_be_rewound_to_right_before_the_switch_to_protected_mode() {
    let mut pc = pc_with(&SWITCH, "");
    let (mut debugger, mut history) = (Debugger::default(), History::default());
    history.run(&mut debugger, &mut pc, 100);
    assert_eq!(pc.stopped, Some(Stop::ProtectedMode { at: at(0x105) }));
    assert_eq!(pc.cpu.ip, 0x108);
    assert_eq!(history.back(&mut debugger, &mut pc, 1), 1);
    assert_eq!((pc.cpu.ip, pc.stopped), (0x105, None));
    assert!(!pc.cpu.is_protected());
}

/// The interrupt after each instruction would need a table that the program doesn't have yet.
#[test]
fn a_program_that_is_traced_stops_at_the_switch_too() {
    let mut pc = pc_with(&SWITCH, "");
    pc.tick();
    pc.tick();
    let stack = pc.cpu.sp();
    pc.cpu.flags.set(Flags::TRAP, true);
    let stop = Stop::ProtectedMode { at: at(0x105) };
    assert_eq!(pc.tick(), Event::Stopped(stop));
    assert_eq!((pc.cpu.ip, pc.cpu.sp()), (0x108, stack));
}

#[test]
fn what_an_instruction_is_follows_from_its_segment() {
    // INC AX, and back to it
    let mut pc = pc_with(&[0x40, 0xEB, 0xFD], "");
    pc.tick();
    pc.tick();
    pc.cpu.registers[0] = 0xFFFF;
    pc.cpu.segments[1].rights.0 |= 1 << 10; // 32-bit code, where it is INC EAX
    pc.tick();
    assert_eq!(pc.cpu.registers[0], 0x1_0000);
}
