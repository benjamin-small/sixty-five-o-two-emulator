//! How machine state looks as text and as JSON. The JSON is documented in
//! `docs/cli.md`.

use emu6502_machine::cpu::{BusCycle, Cpu, Flags, Instruction};
use serde_json::{json, Value};

/// `A=05 X=00 Y=00 SP=FF ---Z--`
pub fn registers(cpu: &Cpu) -> String {
    format!(
        "A={:02X} X={:02X} Y={:02X} SP={:02X} {}",
        cpu.a,
        cpu.x,
        cpu.y,
        cpu.sp,
        flags(cpu.flags)
    )
}

/// The letters of the flags that are set, in chip order: `N--IZC`.
pub fn flags(flags: Flags) -> String {
    [
        ('N', flags.negative),
        ('V', flags.overflow),
        ('D', flags.decimal),
        ('I', flags.interrupt_disable),
        ('Z', flags.zero),
        ('C', flags.carry),
    ]
    .map(|(letter, set)| if set { letter } else { '-' })
    .iter()
    .collect()
}

/// `0600  A9 05     LDA #$05`, with undocumented opcodes marked `*`.
pub fn instruction(line: &Instruction) -> String {
    let bytes: Vec<String> = line.bytes().map(|byte| format!("{byte:02X}")).collect();
    let mark = if line.opcode.undocumented { '*' } else { ' ' };
    format!("{:04X}  {:<8} {mark}{line}", line.address, bytes.join(" "))
}

/// `0601  AD 34     .byte $AD, $34`, for bytes that aren't a whole instruction.
pub fn data(address: u16, bytes: &[u8]) -> String {
    let hex: Vec<String> = bytes.iter().map(|byte| format!("{byte:02X}")).collect();
    format!("{address:04X}  {:<8}  {}", hex.join(" "), data_text(bytes))
}

fn data_text(bytes: &[u8]) -> String {
    let values: Vec<String> = bytes.iter().map(|byte| format!("${byte:02X}")).collect();
    format!(".byte {}", values.join(", "))
}

/// `     12  0200 = 05  write  write to memory`
pub fn cycle(cycle: &BusCycle) -> String {
    format!(
        "{:>8}  {:04X} = {:02X}  {:<5}  {}",
        cycle.cycle,
        cycle.address,
        cycle.value,
        if cycle.is_write { "write" } else { "read" },
        cycle.stage.describe()
    )
}

pub fn registers_json(cpu: &Cpu) -> Value {
    json!({
        "a": cpu.a,
        "x": cpu.x,
        "y": cpu.y,
        "sp": cpu.sp,
        "pc": cpu.pc,
        "flags": {
            "negative": cpu.flags.negative,
            "overflow": cpu.flags.overflow,
            "decimal": cpu.flags.decimal,
            "interrupt_disable": cpu.flags.interrupt_disable,
            "zero": cpu.flags.zero,
            "carry": cpu.flags.carry,
        },
    })
}

pub fn instruction_json(line: &Instruction) -> Value {
    json!({
        "address": line.address,
        "bytes": line.bytes().collect::<Vec<u8>>(),
        "text": line.to_string(),
        "undocumented": line.opcode.undocumented,
    })
}

pub fn data_json(address: u16, bytes: &[u8]) -> Value {
    json!({
        "address": address,
        "bytes": bytes,
        "text": data_text(bytes),
        "undocumented": false,
    })
}

pub fn cycle_json(cycle: &BusCycle) -> Value {
    json!({
        "cycle": cycle.cycle,
        "address": cycle.address,
        "value": cycle.value,
        "write": cycle.is_write,
        "stage": cycle.stage.describe(),
    })
}
