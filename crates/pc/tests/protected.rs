//! A PC whose program is in protected mode.

mod common;

use common::{at, gate, pc_with, protected, with_pages, CODE, CODE_16};
use emu6502_pc::x86::{Flags, Size};
use emu6502_pc::{
    Access, Address, Breakpoint, CallKind, Condition, Debugger, Event, Goal, History, Pause, Pc,
    Stop, Subject, When,
};

const PLENTY: u64 = 10_000;

/// MOV EAX,CR0, OR AL,1, MOV CR0,EAX, and then to itself.
const SWITCH: [u8; 10] = [0x0F, 0x20, 0xC0, 0x0C, 1, 0x0F, 0x22, 0xC0, 0xEB, 0xFE];

#[test]
fn a_program_goes_on_after_the_switch() {
    let mut pc = pc_with(&SWITCH, "");
    pc.interrupts.masked = 0xFF;
    assert_eq!(pc.run(100), None);
    assert!(pc.cpu.is_protected());
    // Until it loads CS, that is as it was.
    assert_eq!(pc.next_address(), at(0x108));
}

#[test]
fn places_are_named_by_what_the_segment_is() {
    // MOV EAX,12345678
    let mut pc = protected(&[0xB8, 0x78, 0x56, 0x34, 0x12]);
    let place = pc.next_address();
    assert_eq!(place.to_string(), "0008:00007520");
    assert_eq!(place.linear(), 0x7520);
    assert_eq!(pc.instruction_at(place).to_string(), "MOV EAX,12345678");
    assert_eq!(pc.next_instruction(), pc.instruction_at(place));
    assert_eq!(pc.cpu.code_size(), Size::Dword);
    pc.tick();
    assert_eq!(pc.cpu.registers[0], 0x1234_5678);
}

#[test]
fn what_it_cannot_do_has_a_name() {
    // JMP 0028:00000000, where the table has a task
    let mut pc = protected(&[0xEA, 0, 0, 0, 0, 0x28, 0]);
    pc.poke_all(0x3028, &0x0000_8900_6000_0067_u64.to_le_bytes());
    pc.cpu.segment_table.limit = 0x2F;
    let place = pc.next_address();
    let stop = Stop::Task { at: place };
    assert_eq!(pc.tick(), Event::Stopped(stop));
    assert_eq!(pc.next_address(), place);
    let text = stop.to_string();
    assert!(text.contains("task"), "{text}");
    assert!(text.contains("0008:00007520"), "{text}");

    // IRETD to flags with the one for virtual 8086 mode
    let mut pc = protected(&[0xCF]);
    for (index, value) in [0x100, 0x1000, 1 << 17 | 2].into_iter().enumerate() {
        pc.poke_all(0x9000 + index as u32 * 4, &u32::to_le_bytes(value));
    }
    let stop = Stop::Virtual {
        at: pc.next_address(),
    };
    assert_eq!(pc.tick(), Event::Stopped(stop));
    let text = stop.to_string();
    assert!(text.contains("virtual 8086 mode"), "{text}");
}

#[test]
fn a_chips_interrupt_goes_through_the_programs_table() {
    // STI; JMP to itself. At 7540: MOV AL,20; OUT 20,AL; INC ECX; IRETD
    let mut program = vec![0xFB, 0xEB, 0xFE];
    program.resize(0x20, 0);
    program.extend([0xB0, 0x20, 0xE6, 0x20, 0x41, 0xCF]);
    let mut pc = protected(&program);
    pc.interrupts.masked = 0xFE;
    pc.cpu.registers[1] = 0;
    gate(&mut pc, 8, 0x7540);
    assert_eq!(pc.run(pc.ticks_per_second), None);
    assert!((18..=19).contains(&pc.cpu.registers[1]));
    // The BIOS didn't count them, as the program took their place.
    assert_eq!(pc.cpu.cs(), CODE);
}

#[test]
fn an_offset_in_another_segment_is_no_request() {
    // The BIOS is where it was, and here it is only memory: NOP at F0021
    let mut pc = protected(&[0x90]);
    pc.cpu.segments[1].base = 0xF_0000;
    pc.cpu.ip = 0x21;
    pc.poke(0xF_0021, 0x90);
    assert_eq!(pc.arrived(), None);
    assert_eq!(pc.tick(), Event::Done);
    // And an INT there goes through the program's table, so nobody knows what it asks.
    let mut pc = protected(&[0xCD, 0x21]);
    assert_eq!(pc.next_request(), None);
    gate(&mut pc, 0x21, 0x7540);
    pc.tick();
    assert_eq!(pc.next_address().linear(), 0x7540);
}

#[test]
fn a_page_can_be_somewhere_else() {
    let mut pc = protected(&[0x90]);
    with_pages(&mut pc, 0x25_0000);
    pc.memory.poke(0x25_0123, 0x5A);
    assert_eq!(pc.peek(0x40_0123), 0x5A);
    assert_eq!(pc.physical(0x40_0123), Some(0x25_0123));
    assert_eq!(pc.physical(0x7520), Some(0x7520));
    // There is nothing at 401000.
    assert_eq!(pc.physical(0x40_1000), None);
    assert_eq!(pc.peek(0x40_1000), 0xFF);
    pc.poke(0x40_1000, 1);
    assert_eq!(pc.bus_read(0x40_1000), 0xFF);
    pc.bus_write(0x40_1000, 1);

    pc.poke(0x40_0123, 1);
    assert_eq!(pc.memory.peek(0x25_0123), 1);
    pc.bus_write_word(0x40_0123, 0x0302);
    assert_eq!(pc.memory.peek_word(0x25_0123), 0x0302);
    assert_eq!(pc.bus_read_word(0x40_0123), 0x0302);
    // Words can go over the end of a page, to one that is somewhere else.
    pc.memory.poke(0x40_0000, 0x77);
    pc.poke(0x40_0000, 0x88);
    pc.poke(0x3F_FFFF, 0x99);
    assert_eq!(pc.peek_word(0x3F_FFFF), 0x8899);
    assert_eq!(pc.bus_read_word(0x3F_FFFF), 0x8899);
    // Looking leaves no marks in the tables.
    assert_eq!(pc.memory.peek(0x20_2000), 7);
}

#[test]
fn without_pages_an_address_leads_to_itself() {
    let mut pc = pc_with(&[0x90], "");
    assert_eq!(pc.physical(0x12345), Some(0x12345));
    // Unless line 20 is off.
    assert_eq!(pc.physical(0x10_0010), Some(0x10));
    pc.memory.wraps = false;
    assert_eq!(pc.physical(0x10_0010), Some(0x10_0010));
}

/// MOV byte [400010],value
fn store(value: u8) -> [u8; 7] {
    [0xC6, 0x05, 0x10, 0x00, 0x40, 0x00, value]
}

#[test]
fn a_breakpoint_follows_the_address_and_not_the_page() {
    let program = [
        &store(1)[..],
        // MOV dword [202000],260007; MOV EAX,CR3; MOV CR3,EAX
        &[
            0xC7, 0x05, 0x00, 0x20, 0x20, 0x00, 0x07, 0x00, 0x26, 0x00, 0x0F, 0x20, 0xD8, 0x0F,
            0x22, 0xD8,
        ],
        &store(2),
        &[0xEB, 0xFE],
    ]
    .concat();
    let mut pc = protected(&program);
    with_pages(&mut pc, 0x25_0000);
    let mut debugger = Debugger::default();
    debugger.add(Breakpoint::new(0x40_0010, When::Changed));
    for (value, memory) in [(1, 0x25_0010), (2, 0x26_0010)] {
        let pause = debugger.run(&mut pc, PLENTY).1;
        let Pause::Touched { touch, .. } = pause else {
            panic!("{pause:?}");
        };
        assert_eq!((touch.address, touch.to), (0x40_0010, value));
        assert_eq!(pc.memory.peek(memory), value);
    }
    // What is at 250010 and 260010 by their own addresses is another matter.
    let mut pc = protected(&program);
    with_pages(&mut pc, 0x25_0000);
    let mut debugger = Debugger::default();
    debugger.add(Breakpoint::new(0x25_0010, When::Changed));
    assert_eq!(debugger.run(&mut pc, 100).1, Pause::TickLimit);
}

#[test]
fn looking_ahead_tells_both_addresses() {
    let mut pc = protected(&store(1));
    with_pages(&mut pc, 0x25_0000);
    pc.tick();
    pc.cpu.ip = 0x7520;
    let ahead = pc.look_ahead();
    let [access] = ahead.accesses[..] else {
        panic!("{:X?}", ahead.accesses);
    };
    assert_eq!((access.address, access.physical), (0x40_0010, 0x25_0010));
    assert!(access.is_write);
}

#[test]
fn code_runs_from_wherever_its_page_is() {
    // JMP 00400000
    let mut pc = protected(&[0xE9, 0xDB, 0x8A, 0x3F, 0x00]);
    with_pages(&mut pc, 0x25_0000);
    // MOV AL,1; MOV dword [202000],260007; MOV ECX,CR3; MOV CR3,ECX, and there MOV AL,2
    let first = [
        0xB0, 1, 0xC7, 0x05, 0x00, 0x20, 0x20, 0x00, 0x07, 0x00, 0x26, 0x00, 0x0F, 0x20, 0xD9,
        0x0F, 0x22, 0xD9,
    ];
    pc.memory.poke_all(0x25_0000, &first);
    pc.memory.poke_all(0x26_0000, &[0x90; 18]);
    pc.memory.poke_all(0x26_0012, &[0xB0, 2, 0xEB, 0xEA]);
    pc.tick();
    assert_eq!(pc.next_address().linear(), 0x40_0000);
    pc.tick();
    assert_eq!(pc.cpu.al(), 1);
    for _ in 0..4 {
        pc.tick();
    }
    assert_eq!(pc.cpu.al(), 2);
    // Around again, where there is nothing but NOP now.
    for _ in 0..19 {
        pc.tick();
    }
    assert_eq!((pc.cpu.al(), pc.cpu.ip), (2, 0x40_0012));
}

#[test]
fn a_missing_page_calls_its_routine() {
    // MOV AL,[00800000], and at 7540 POP ECX; JMP to itself
    let mut program = vec![0xA0, 0x00, 0x00, 0x80, 0x00];
    program.resize(0x20, 0);
    program.extend([0x59, 0xEB, 0xFE]);
    let mut pc = protected(&program);
    with_pages(&mut pc, 0x25_0000);
    gate(&mut pc, 14, 0x7540);
    assert_eq!(pc.tick(), Event::Interrupted(14));
    pc.tick();
    assert_eq!((pc.cpu.registers[1], pc.cpu.control[2]), (0, 0x80_0000));
}

#[test]
fn a_program_can_be_rewound_to_before_the_switch() {
    let mut pc = pc_with(&SWITCH, "");
    pc.interrupts.masked = 0xFF;
    let (mut debugger, mut history) = (Debugger::default(), History::default());
    let mut seen = Vec::new();
    for _ in 0..5 {
        seen.push(pc.clone());
        debugger.goal = Some(Goal::Instruction);
        history.run(&mut debugger, &mut pc, 100);
    }
    assert!(pc.cpu.is_protected());
    for before in seen.iter().rev() {
        assert_eq!(history.back(&mut debugger, &mut pc, 1), 1);
        assert!(&pc == before, "{}", pc.next_address());
    }
    assert!(!pc.cpu.is_protected());
    // And it can run on from there.
    history.run(&mut debugger, &mut pc, 100);
    assert!(pc.cpu.is_protected());
}

/// The interrupt after each instruction needs a table, and the program doesn't have one yet.
#[test]
fn a_program_that_is_traced_over_the_switch_ends_as_on_a_real_pc() {
    let mut pc = pc_with(&SWITCH, "");
    pc.interrupts.masked = 0xFF;
    pc.tick();
    pc.tick();
    pc.cpu.flags.set(Flags::TRAP, true);
    assert_eq!(pc.run(100), Some(Event::Stopped(Stop::Shutdown)));
}

#[test]
fn addresses_are_wide_enough_for_all_of_memory() {
    let end = Address {
        offset: 0xFF_FFFF,
        is_wide: true,
        ..Address::default()
    };
    let mut pc: Pc = protected(&[0x90]);
    pc.memory.wraps = false;
    pc.poke(end.linear(), 7);
    assert_eq!(pc.peek(end.linear()), 7);
    // There is nothing past it.
    assert_eq!(pc.peek(end.plus(1).linear()), 0xFF);
}

#[test]
fn an_error_with_a_code_knows_its_way_back() {
    // MOV AL,CS:[7FFFFFFF] in a segment of 64 KB, and at 7540 POP ECX; IRETD
    let mut program = vec![0x90, 0x2E, 0xA0, 0xFF, 0xFF, 0xFF, 0x7F];
    program.resize(0x20, 0);
    program.extend([0x59, 0xCF]);
    for is_wide_gate in [true, false] {
        let mut pc = protected(&program);
        pc.cpu.segments[1].limit = 0xFFFF;
        gate(&mut pc, 13, 0x7540);
        if !is_wide_gate {
            pc.poke(0x3800 + 13 * 8 + 5, 0x86);
        }
        let mut debugger = Debugger::default();
        for _ in 0..2 {
            debugger.goal = Some(Goal::Instruction);
            debugger.run(&mut pc, PLENTY);
        }
        let [call] = debugger.calls[..] else {
            panic!("{:?}", debugger.calls);
        };
        assert_eq!(call.kind, CallKind::Interrupt(13));
        assert_eq!(call.back.to_string(), "0008:00007521");
        assert_eq!(call.to.to_string(), "0008:00007540");
    }
}

/// An extender has stacks of its own, and may leave one without returning from what it called.
#[test]
fn a_call_on_another_stack_is_over_when_its_caller_is() {
    let program = [
        0xE8, 0x01, 0x00, // CALL f
        0xF4, // HLT
        // f: MOV BX,SS; MOV DX,SP; MOV AX,3000; MOV SS,AX; MOV SP,200; CALL g
        0x8C, 0xD3, 0x89, 0xE2, 0xB8, 0x00, 0x30, 0x8E, 0xD0, 0xBC, 0x00, 0x02, 0xE8, 0x00, 0x00,
        // g: MOV SS,BX; MOV SP,DX; RET
        0x8E, 0xD3, 0x89, 0xD4, 0xC3,
    ];
    let mut pc = pc_with(&program, "");
    pc.interrupts.masked = 0xFF;
    let mut debugger = Debugger::default();
    let mut most = 0;
    while pc.cpu.ip != 0x103 {
        debugger.goal = Some(Goal::Instruction);
        debugger.run(&mut pc, PLENTY);
        most = most.max(debugger.calls.len());
    }
    assert_eq!(most, 2);
    assert_eq!(debugger.calls, []);
}

/// DOS/4GW takes the return address off the program's stack, and puts it back at the end.
#[test]
fn a_request_isnt_over_while_its_return_address_is_elsewhere() {
    let mut program = vec![0xCD, 0x21, 0x90];
    program.resize(0x20, 0);
    // At 7540, as 16-bit code of another segment: POP EAX; POP EBX; POP ECX; NOP; and back with
    // PUSH ECX; PUSH EBX; PUSH EAX; IRETD
    program.extend([0x66, 0x58, 0x66, 0x5B, 0x66, 0x59, 0x90]);
    program.extend([0x66, 0x51, 0x66, 0x53, 0x66, 0x50, 0x66, 0xCF]);
    let mut pc = protected(&program);
    gate(&mut pc, 0x21, 0x120);
    pc.poke(0x3800 + 0x21 * 8 + 2, CODE_16 as u8);
    let mut debugger = Debugger::default();
    let mut counts = Vec::new();
    while pc.cpu.ip != 0x7523 {
        debugger.goal = Some(Goal::Instruction);
        debugger.run(&mut pc, PLENTY);
        counts.push(debugger.calls.len());
    }
    assert_eq!(counts, [1, 1, 1, 1, 1, 1, 1, 1, 0, 0]);
}

#[test]
fn a_segment_is_what_its_number_means_now() {
    let mut pc = pc_with(&[0x90], "");
    let real = pc.segment(0x1234).unwrap();
    assert_eq!((real.base, real.limit), (0x12340, 0xFFFF));
    pc = protected(&[0x90]);
    let code = pc.segment(CODE).unwrap();
    assert!(code.rights.is_wide() && code.rights.is_code());
    assert!(!pc.segment(CODE_16).unwrap().rights.is_wide());
    assert_eq!(pc.segment(0xFFF8), None);
    assert_eq!(pc.segment(0), None);
    // What a program has in a register stays as it was when it loaded that.
    pc.cpu.segments[4] = code;
    pc.cpu.segments[4].selector = 0x1234;
    assert_eq!(pc.segment(0x1234).unwrap().base, code.base);
}

#[test]
fn registers_change_by_name_in_protected_mode_too() {
    let mut pc = protected(&[0x90]);
    let set = |pc: &mut Pc, name: &str, value| Subject::named(name).unwrap().set(pc, value);
    let was = pc.cpu.segments[1];
    set(&mut pc, "eip", 0x12_3456);
    assert_eq!((pc.cpu.ip, pc.cpu.segments[1]), (0x12_3456, was));
    assert_eq!(Subject::named("EIP").unwrap().value(&pc), 0x12_3456);
    assert_eq!(Subject::named("ip").unwrap().value(&pc), 0x3456);
    set(&mut pc, "es", CODE_16 as u32);
    assert_eq!(Some(pc.cpu.segments[0]), pc.segment(CODE_16));
    // One that no table has changes nothing.
    set(&mut pc, "es", 0xFFF8);
    assert_eq!(pc.cpu.es(), CODE_16);

    pc.cpu.halted = true;
    let to = Address::in_segment(&pc.segment(CODE_16).unwrap(), 0x7530);
    assert!(pc.jump_to(to));
    assert_eq!((pc.next_address(), pc.cpu.halted), (to, false));

    let condition = Condition::parse("eip = 188B48", |_| None).unwrap();
    assert_eq!(condition.to_string(), "EIP = 00188B48");
    assert!(Condition::parse("ip = 188B48", |_| None).is_err());
}

/// The PC keeps instructions that it took apart. A segment can end inside one, whatever it was before.
#[test]
fn an_instruction_past_the_end_of_its_segment_isnt_run() {
    // MOV EAX,12345678
    let program = [0xB8, 0x78, 0x56, 0x34, 0x12];
    let mut pc = protected(&[0x90]);
    pc.poke_all(0, &program);
    gate(&mut pc, 13, 0x7540);
    for limit in 0..=8 {
        for _ in 0..2 {
            // Once with room, so that it is remembered.
            pc.cpu.segments[1] = pc.segment(CODE).unwrap();
            pc.cpu.segments[1].limit = 0xFFFF;
            pc.cpu.ip = 0;
            assert_eq!(pc.tick(), Event::Done);
            pc.cpu.segments[1].limit = limit;
            pc.cpu.ip = 0;
            let expected = match limit {
                0..=3 => Event::Interrupted(13),
                _ => Event::Done,
            };
            assert_eq!(pc.tick(), expected, "{limit}");
        }
    }
}

#[test]
fn the_end_of_a_segment_is_noticed_before_a_missing_page() {
    let mut pc = protected(&[0x90]);
    with_pages(&mut pc, 0x25_0000);
    gate(&mut pc, 13, 0x7540);
    gate(&mut pc, 14, 0x7540);
    pc.cpu.segments[1].limit = 0xFFFF;
    pc.cpu.ip = 0x80_0000;
    assert_eq!(pc.tick(), Event::Interrupted(13));
}

/// The code of an error can be the same number as where it happened.
#[test]
fn an_error_with_a_code_that_looks_like_an_address_knows_its_way_back() {
    // At 0: MOV AL,[00800000], where there is no page
    for is_wide_gate in [true, false] {
        let mut pc = protected(&[0x90]);
        with_pages(&mut pc, 0x25_0000);
        pc.memory.poke_all(0, &[0xA0, 0x00, 0x00, 0x80, 0x00]);
        gate(&mut pc, 14, 0x7540);
        if !is_wide_gate {
            pc.poke(0x3800 + 14 * 8 + 5, 0x86);
        }
        pc.cpu.ip = 0;
        let mut debugger = Debugger::default();
        debugger.goal = Some(Goal::Instruction);
        debugger.run(&mut pc, PLENTY);
        let [call] = debugger.calls[..] else {
            panic!("{:?}", debugger.calls);
        };
        assert_eq!(call.kind, CallKind::Interrupt(14));
        assert_eq!(call.back.to_string(), "0008:00000000");
    }
}

/// A chip's interrupt can have the number of an error, as in DOS, and has no code.
#[test]
fn a_chips_interrupt_with_an_errors_number_knows_its_way_back() {
    let mut pc = protected(&[0x90, 0x90, 0xEB, 0xFD]);
    gate(&mut pc, 8, 0x7540);
    pc.interrupts.masked = 0xFE;
    pc.cpu.flags.set(Flags::INTERRUPTS, true);
    let mut debugger = Debugger::default();
    while debugger.calls.is_empty() {
        debugger.goal = Some(Goal::Instruction);
        debugger.run(&mut pc, PLENTY * 100);
    }
    let call = &debugger.calls[0];
    assert_eq!(call.kind, CallKind::Interrupt(8));
    assert_eq!(call.back, call.from);
}

/// When the processor looks up a page, it reads and marks the tables by where they really are.
#[test]
fn looking_up_a_page_touches_no_address_of_the_program() {
    let mut pc = protected(&store(1));
    with_pages(&mut pc, 0x25_0000);
    // 201000 to 202FFF is now somewhere else for the program, and so is 200000.
    for page in 0x200..=0x202 {
        let entry = (0x26_0000 + (page << 12)) | 7_u32;
        pc.memory
            .poke_all(0x20_1000 + page * 4, &entry.to_le_bytes());
    }
    let ahead = pc.look_ahead();
    let (pages, program): (Vec<&Access>, Vec<&Access>) =
        ahead.accesses.iter().partition(|it| it.for_pages);
    assert!(pages
        .iter()
        .any(|it| it.physical == 0x20_2000 && it.is_write));
    assert!(program.iter().all(|it| it.address == 0x40_0010));
    assert_eq!(program.len(), 1);

    let mut debugger = Debugger::default();
    for address in [0x20_0004, 0x20_2000] {
        debugger.add(Breakpoint::new(address, When::Changed));
        debugger.add(Breakpoint::new(address, When::Read));
    }
    assert_eq!(debugger.run(&mut pc, 1).1, Pause::TickLimit);
    assert_eq!(pc.memory.peek(0x25_0010), 1);
}

/// What a segment's code is by default says nothing about how long the segment is.
#[test]
fn code_far_into_a_16_bit_segment_is_listed() {
    let mut pc = protected(&[0x90]);
    pc.cpu.segments[1] = pc.segment(CODE_16).unwrap();
    pc.cpu.segments[1].limit = 0x3F_FFFF;
    let base = pc.cpu.segments[1].base;
    // MOV AX,1234; INC AX, across 64 KB and after it
    for offset in [0xFFFE, 0x1_0020] {
        pc.poke_all(base + offset, &[0xB8, 0x34, 0x12, 0x40]);
        pc.cpu.ip = offset;
        let place = pc.next_address();
        assert_eq!(place.offset, offset);
        let line = pc.instruction_at(place);
        assert_eq!(line.to_string(), "MOV AX,1234");
        assert_eq!(line, pc.next_instruction());
    }
    let place = pc.next_address();
    assert_eq!(pc.instruction_at(place.plus(3)).to_string(), "INC AX");
    // In real mode, offsets start again after 64 KB.
    assert_eq!(at(0xFFFF).plus(2), at(1));
}

#[test]
fn a_jump_to_what_is_no_segment_says_so() {
    let mut pc = protected(&[0x90]);
    let before = pc.clone();
    let to = Address {
        offset: 0x20_0000,
        ..Address::default()
    };
    assert!(!pc.jump_to(to));
    assert!(pc == before);
    // Nor past the end of one.
    let code = Address::in_segment(&pc.segment(CODE_16).unwrap(), 0x1_0000);
    assert!(!pc.jump_to(code));
    assert!(pc == before);
    assert!(pc.jump_to(Address::in_segment(&pc.segment(CODE).unwrap(), 0x20_0000)));
}
