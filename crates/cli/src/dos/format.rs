//! How a PC's state looks as text and as JSON. The JSON is documented in `docs/cli.md`.

use emu6502_pc::x86::{Flags, Instruction, Size, REGISTER_NAMES};
use emu6502_pc::{Address, Pc};
use serde_json::{json, Value};

/// The flags, from the highest, with their bits.
const FLAGS: [(char, u32); 9] = [
    ('O', 11),
    ('D', 10),
    ('I', 9),
    ('T', 8),
    ('S', 7),
    ('Z', 6),
    ('A', 4),
    ('P', 2),
    ('C', 0),
];

/// The letters of the flags that are set: `--I--Z-P-`.
pub fn flags(flags: Flags) -> String {
    let bits = flags.to_bits();
    let letters = FLAGS.map(|(letter, bit)| if bits >> bit & 1 == 1 { letter } else { '-' });
    letters.iter().collect()
}

/// The general registers, each with 32 bits only if it needs them.
fn general(pc: &Pc) -> String {
    // As DOS's own DEBUG lists them.
    let order = [0, 3, 1, 2, 4, 5, 6, 7];
    let all = order.map(|register| {
        let name = REGISTER_NAMES[register as usize];
        match pc.cpu.register(register, Size::Dword) {
            value @ 0..=0xFFFF => format!("{name}={value:04X}"),
            value => format!("E{name}={value:08X}"),
        }
    });
    all.join(" ")
}

fn segments(pc: &Pc) -> String {
    let cpu = &pc.cpu;
    let mut text = format!(
        "DS={:04X} ES={:04X} SS={:04X} CS={:04X}",
        cpu.ds(),
        cpu.es(),
        cpu.ss(),
        cpu.cs()
    );
    // Few programs use these two, which came with the 386.
    for (name, segment) in [("FS", 4), ("GS", 5)] {
        let selector = cpu.segments[segment].selector;
        if selector != 0 {
            text += &format!(" {name}={selector:04X}");
        }
    }
    text
}

/// All registers, on two lines. In protected mode it says so, as a segment's number means something
/// else there.
pub fn registers(pc: &Pc) -> String {
    let ip = if pc.next_address().is_wide || pc.cpu.ip > 0xFFFF {
        format!("EIP={:08X}", pc.cpu.ip)
    } else {
        format!("IP={:04X}", pc.cpu.ip)
    };
    let mode = if pc.cpu.is_protected() {
        " protected"
    } else {
        ""
    };
    format!(
        "{}\n{} {ip} {}{mode}",
        general(pc),
        segments(pc),
        flags(pc.cpu.flags)
    )
}

/// The same for a trace, without what the address of the instruction says already.
pub fn registers_on_one_line(pc: &Pc) -> String {
    let cpu = &pc.cpu;
    format!(
        "{} DS={:04X} ES={:04X} SS={:04X} {}",
        general(pc),
        cpu.ds(),
        cpu.es(),
        cpu.ss(),
        flags(cpu.flags)
    )
}

/// An address that isn't in any segment that we know of.
pub fn only_number(linear: u32) -> Address {
    Address {
        segment: 0,
        offset: linear,
        base: 0,
        is_wide: true,
    }
}

/// An address as the commands take it too. No segment has the number 0 in protected mode, so that
/// stands for none.
pub fn address(at: Address) -> String {
    if at == only_number(at.offset) {
        format!("${:08X}", at.offset)
    } else {
        at.to_string()
    }
}

/// `0742:0100  B4 09                MOV AH,09`
pub fn instruction(pc: &Pc, at: Address, line: &Instruction) -> String {
    let bytes: Vec<u8> = bytes(pc, at, line);
    format!("{}  {:<20} {line}", address(at), hex(&bytes))
}

fn bytes(pc: &Pc, at: Address, line: &Instruction) -> Vec<u8> {
    let offsets = 0..u32::from(line.length);
    offsets
        .map(|offset| pc.peek(at.plus(offset).linear()))
        .collect()
}

pub fn hex(bytes: &[u8]) -> String {
    crate::format::hex(bytes)
}

/// Bytes that aren't a whole instruction.
pub fn data(at: Address, bytes: &[u8]) -> String {
    format!("{}  {:<20} {}", address(at), hex(bytes), data_text(bytes))
}

fn data_text(bytes: &[u8]) -> String {
    let values: Vec<String> = bytes.iter().map(|byte| format!("{byte:02X}")).collect();
    format!("DB {}", values.join(","))
}

pub fn address_json(at: Address) -> Value {
    json!({ "segment": at.segment, "offset": at.offset, "linear": at.linear() })
}

pub fn instruction_json(pc: &Pc, at: Address, line: &Instruction) -> Value {
    json!({
        "address": address_json(at),
        "bytes": bytes(pc, at, line),
        "text": line.to_string(),
    })
}

pub fn data_json(at: Address, bytes: &[u8]) -> Value {
    json!({ "address": address_json(at), "bytes": bytes, "text": data_text(bytes) })
}

pub fn registers_json(pc: &Pc) -> Value {
    let cpu = &pc.cpu;
    let is_set = |bit: u32| cpu.flags.to_bits() >> bit & 1 == 1;
    json!({
        "eax": cpu.registers[0],
        "ebx": cpu.registers[3],
        "ecx": cpu.registers[1],
        "edx": cpu.registers[2],
        "esp": cpu.registers[4],
        "ebp": cpu.registers[5],
        "esi": cpu.registers[6],
        "edi": cpu.registers[7],
        "ds": cpu.ds(),
        "es": cpu.es(),
        "ss": cpu.ss(),
        "cs": cpu.cs(),
        "fs": cpu.segments[4].selector,
        "gs": cpu.segments[5].selector,
        "eip": cpu.ip,
        "protected": cpu.is_protected(),
        "flags": {
            "overflow": is_set(11),
            "direction": is_set(10),
            "interrupts": is_set(9),
            "trap": is_set(8),
            "sign": is_set(7),
            "zero": is_set(6),
            "half_carry": is_set(4),
            "parity": is_set(2),
            "carry": is_set(0),
        },
    })
}
