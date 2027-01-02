//! Small programs, and asking DOS for one thing at a time.
#![allow(dead_code)] // Each test file uses some of it.

use emu6502_pc::x86::{Rights, Segment, Table};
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
    Address::real(0x0742, offset)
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

/// Selectors in the table that [`protected`] makes: 32-bit code and data that start at 0 and
/// have no end, and 16-bit ones that start where the program does.
pub const CODE: u16 = 0x08;
pub const DATA: u16 = 0x10;
pub const CODE_16: u16 = 0x18;
pub const DATA_16: u16 = 0x20;

/// A PC in protected mode, about to run 32-bit code at 7520h. Its table of segments is at 3000h,
/// and its table of interrupts at 3800h, still empty.
pub fn protected(program: &[u8]) -> Pc {
    let mut pc = pc_with(program, "");
    pc.interrupts.masked = 0xFF;
    let table = [
        0,
        0x00CF_9A00_0000_FFFF,
        0x00CF_9200_0000_FFFF,
        0x0000_9A00_7420_FFFF,
        0x0000_9200_7420_FFFF_u64,
    ];
    for (place, entry) in (0..).zip(table) {
        pc.poke_all(0x3000 + place * 8, &entry.to_le_bytes());
    }
    let cpu = &mut pc.cpu;
    cpu.segment_table = Table {
        base: 0x3000,
        limit: 0x27,
    };
    cpu.interrupt_table = Table {
        base: 0x3800,
        limit: 0x7FF,
    };
    cpu.control[0] |= 1;
    for segment in &mut cpu.segments {
        *segment = Segment {
            selector: DATA,
            base: 0,
            limit: 0xFFFF_FFFF,
            rights: Rights(0xC93),
        };
    }
    cpu.segments[1].selector = CODE;
    cpu.segments[1].rights = Rights(0xC9B);
    cpu.ip = 0x7520;
    cpu.registers[4] = 0x9000;
    pc
}

/// Have an interrupt lead to an offset in the 32-bit code of a [`protected`] PC.
pub fn gate(pc: &mut Pc, interrupt: u32, offset: u32) {
    let low = (CODE as u32) << 16 | offset & 0xFFFF;
    let high = offset & 0xFFFF_0000 | 0x8E00;
    pc.poke_all(0x3800 + interrupt * 8, &low.to_le_bytes());
    pc.poke_all(0x3804 + interrupt * 8, &high.to_le_bytes());
}

/// Switch pages on. The first 4 MB stay where they are, and the page at 400000h leads to
/// `to`. The tables are at 200000h.
pub fn with_pages(pc: &mut Pc, to: u32) {
    pc.memory.wraps = false;
    let mut entry = |at: u32, value: u32| pc.memory.poke_all(at, &value.to_le_bytes());
    entry(0x20_0000, 0x20_1007);
    entry(0x20_0004, 0x20_2007);
    for page in 0..1024 {
        entry(0x20_1000 + page * 4, page << 12 | 7);
    }
    entry(0x20_2000, to | 7);
    pc.cpu.control[3] = 0x20_0000;
    pc.cpu.control[0] |= 1 << 31;
}
