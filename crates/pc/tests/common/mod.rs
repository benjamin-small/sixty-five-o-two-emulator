//! Small programs, and asking DOS for one thing at a time.
#![allow(dead_code)] // Each test file uses some of it.

use emu6502_pc::{Address, DosError, Event, Name, Pc, Request};

pub const COM: &str = "TEST.COM";

pub fn name(text: &str) -> Name {
    Name::parse(text).unwrap()
}

/// A PC with a `.COM` program in it, at `0742:0100`.
pub fn pc_with(program: &[u8], arguments: &str) -> Pc {
    let mut pc = Pc::default();
    pc.load(name(COM), program, arguments).unwrap();
    pc
}

/// A PC whose program asks DOS for something again and again. A test sets the registers.
pub fn asking() -> Pc {
    // again: INT 21, JMP again
    let mut pc = pc_with(&[0xCD, 0x21, 0xEB, 0xFC], "");
    // So that the timer never comes in between.
    pc.interrupts.masked = 1;
    pc
}

/// A place in the program's segment.
pub fn at(offset: u16) -> Address {
    Address {
        segment: 0x0742,
        offset,
    }
}

/// Put bytes in the program's segment, and DX on them.
pub fn put(pc: &mut Pc, offset: u16, bytes: &[u8]) {
    pc.memory.poke_all(at(offset).linear(), bytes);
    pc.cpu.set_dx(offset);
}

/// Bytes from the program's segment.
pub fn get(pc: &Pc, offset: u16, len: u16) -> Vec<u8> {
    let bytes = (0..len).map(|index| pc.memory.peek(at(offset + index).linear()));
    bytes.collect()
}

/// Ask DOS for something with AH and AL, and let it answer. The next question can follow.
pub fn ask(pc: &mut Pc, ax: u16) -> Result<(), DosError> {
    pc.cpu.set_ax(ax);
    assert_eq!(pc.tick(), Event::Done);
    let how = match pc.tick() {
        Event::Answered(request, how) => {
            let number = (ax >> 8) as u8;
            assert_eq!(
                request,
                Request {
                    interrupt: 0x21,
                    number
                }
            );
            how
        }
        event => panic!("{ax:04X}: {event:?}"),
    };
    assert_eq!(pc.cpu.flags.carry(), how.is_err(), "{ax:04X}: {how:?}");
    assert_eq!(pc.tick(), Event::Done);
    how
}
