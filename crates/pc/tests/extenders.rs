//! What a DOS extender looks for before it starts a 32-bit program.

mod common;

use common::{at, pc_with};
use emu6502_pc::{Address, Event, Pc, Request, Stop};

/// Run a program up to its `HLT`.
fn run(program: &[u8]) -> Pc {
    let mut pc = pc_with(program, "");
    pc.interrupts.masked = 0xFF;
    for _ in 0..1000 {
        if pc.peek(pc.next_address().linear()) == 0xF4 {
            return pc;
        }
        assert_eq!(pc.stopped, None);
        pc.tick();
    }
    panic!("it goes on for ever at {}", pc.next_address());
}

/// Where an interrupt leads.
fn vector(pc: &Pc, interrupt: u32) -> Address {
    let word = |at| pc.peek_word(interrupt * 4 + at);
    Address::real(word(2), word(0))
}

#[test]
fn a_program_learns_how_much_memory_is_above_1_mb() {
    // MOV AH,88; STC; INT 15; HLT
    let pc = run(&[0xB4, 0x88, 0xF9, 0xCD, 0x15, 0xF4]);
    assert_eq!(pc.cpu.ax(), 15_360);
    assert!(!pc.cpu.flags.carry());
}

/// MOV AX,FFFF; MOV ES,AX; MOV byte ES:[0010],value
fn write_at_1_mb(value: u8) -> [u8; 11] {
    [
        0xB8, 0xFF, 0xFF, 0x8E, 0xC0, 0x26, 0xC6, 0x06, 0x10, 0x00, value,
    ]
}

#[test]
fn with_line_20_off_1_mb_is_the_start_of_memory() {
    let pc = run(&[&write_at_1_mb(0x5A)[..], &[0xF4]].concat());
    assert_eq!([0, 0x10_0000].map(|at| pc.peek(at)), [0x5A, 0x5A]);
    assert_eq!(pc.memory.bytes.get(0x10_0000), Some(0));
}

#[test]
fn port_92_switches_line_20() {
    // IN AL,92; OR AL,2; OUT 92,AL
    let on = [0xE4, 0x92, 0x0C, 0x02, 0xE6, 0x92];
    let first = pc_with(&[0x90], "").peek(0);
    let pc = run(&[&on[..], &write_at_1_mb(0x5A), &[0xE4, 0x92, 0xF4]].concat());
    assert_eq!([0, 0x10_0000].map(|at| pc.peek(at)), [first, 0x5A]);
    assert_eq!(pc.cpu.al() & 2, 2);
    // And off again: AND AL,FD; OUT 92,AL
    let off = [0x24, 0xFD, 0xE6, 0x92];
    let pc = run(&[&on[..], &off, &[0xE4, 0x92, 0xF4]].concat());
    assert!(pc.memory.wraps);
    assert_eq!(pc.cpu.al() & 2, 0);
    assert!(pc.tried_ports.is_empty(), "{:?}", pc.tried_ports);
}

#[test]
fn the_keyboards_chip_switches_line_20_too() {
    // MOV AL,D1; OUT 64,AL; MOV AL,value; OUT 60,AL
    let switch = |value| [0xB0, 0xD1, 0xE6, 0x64, 0xB0, value, 0xE6, 0x60];
    // MOV AL,D0; OUT 64,AL; again: IN AL,64; TEST AL,1; JZ again; IN AL,60; HLT
    let read = [
        0xB0, 0xD0, 0xE6, 0x64, 0xE4, 0x64, 0xA8, 0x01, 0x74, 0xFA, 0xE4, 0x60, 0xF4,
    ];
    let pc = run(&[&switch(0xDF)[..], &read].concat());
    assert!(!pc.memory.wraps);
    assert_eq!(pc.cpu.al() & 3, 3);
    let pc = run(&[&switch(0xDF)[..], &switch(0xDD), &read].concat());
    assert!(pc.memory.wraps);
    assert_eq!(pc.cpu.al() & 3, 1);
    assert!(pc.tried_ports.is_empty(), "{:?}", pc.tried_ports);
    // A number at port 60h alone is for the keyboard, and switches nothing.
    let pc = run(&[0xB0, 0xDF, 0xE6, 0x60, 0xF4]);
    assert!(pc.memory.wraps);
}

#[test]
fn interrupts_that_nothing_uses_lead_to_one_place() {
    let pc = pc_with(&[0x90], "");
    let free = vector(&pc, 0x60);
    for interrupt in (0x60..=0x66).chain(0x78..=0xFF) {
        assert_eq!(vector(&pc, interrupt), free, "{interrupt:02X}");
    }
    for interrupt in [0x08, 0x10, 0x21, 0x2F, 0x33, 0x67] {
        assert_ne!(vector(&pc, interrupt), free, "{interrupt:02X}");
    }
}

#[test]
fn calling_one_of_them_still_stops_by_its_number() {
    for interrupt in [0x60, 0x66, 0x80, 0xFF] {
        // NOP; INT
        let mut pc = pc_with(&[0x90, 0xCD, interrupt], "");
        pc.tick();
        let request = Request {
            interrupt,
            number: 0,
        };
        assert_eq!(pc.next_request(), Some(request));
        pc.tick();
        assert_eq!(pc.arrived(), Some(request));
        let stop = Stop::Unknown {
            request,
            at: at(0x101),
        };
        assert_eq!(pc.tick(), Event::Stopped(stop));
    }
}

#[test]
fn nobody_else_helps_with_memory() {
    // MOV AX,DE00; INT 67; HLT
    let pc = run(&[0xB8, 0x00, 0xDE, 0xCD, 0x67, 0xF4]);
    assert_eq!(pc.cpu.ah(), 0x84);
    // MOV AX,FF88; STC; INT 21; HLT
    let pc = run(&[0xB8, 0x88, 0xFF, 0xF9, 0xCD, 0x21, 0xF4]);
    assert_eq!(pc.cpu.ax(), 0xFF00);
    assert!(pc.cpu.flags.carry());
    for (interrupt, number) in [(0x67, 0xDE), (0x21, 0xFF)] {
        let request = Request { interrupt, number };
        assert!(request.name().unwrap().ends_with('?'), "{request}");
    }
    // Asking for such memory, and not only whether it is there, stops: MOV AH,43; INT 67
    let mut pc = pc_with(&[0xB4, 0x43, 0xCD, 0x67], "");
    pc.run(100);
    let request = Request {
        interrupt: 0x67,
        number: 0x43,
    };
    let stop = Stop::Unknown {
        request,
        at: at(0x102),
    };
    assert_eq!(pc.stopped, Some(stop));
}
