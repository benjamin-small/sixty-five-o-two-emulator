//! What is so in a processor at this moment.

use alloc::format;
use alloc::string::String;

use emu6502_cpu::Cpu;

/// What there is to say about a flag or a register right now, by the
/// [`id`](crate::Entry::id) of the entry about it. `None` for any other entry.
///
/// ```
/// use emu6502_facts::{cpu::Cpu, now};
///
/// let mut cpu = Cpu::new();
/// cpu.flags.zero = true;
/// assert_eq!(now("flag/z", &cpu).unwrap(), "Z is 1, so BEQ would jump");
/// assert_eq!(now("lda", &cpu), None);
/// ```
pub fn now(id: &str, cpu: &Cpu) -> Option<String> {
    let flags = cpu.flags;
    let flag = |letter: char, is: bool, branches: Option<[&str; 2]>| {
        let jumps = branches.map(|names| format!(", so {} would jump", names[is as usize]));
        format!("{letter} is {}{}", is as u8, jumps.unwrap_or_default())
    };
    Some(match id {
        "flag/n" => flag('N', flags.negative, Some(["BPL", "BMI"])),
        "flag/v" => flag('V', flags.overflow, Some(["BVC", "BVS"])),
        "flag/z" => flag('Z', flags.zero, Some(["BNE", "BEQ"])),
        "flag/c" => flag('C', flags.carry, Some(["BCC", "BCS"])),
        "flag/d" => flag('D', flags.decimal, None),
        "flag/i" => flag('I', flags.interrupt_disable, None),
        "register/a" => holds('A', cpu.a),
        "register/x" => holds('X', cpu.x),
        "register/y" => holds('Y', cpu.y),
        "register/pc" => format!("PC is {:04X}", cpu.pc),
        "register/p" => {
            let byte = flags.to_byte_with_break();
            format!("PHP would put {byte:02X} on the stack")
        }
        // How many bytes are there isn't known. A reset moves SP without pushing any.
        "register/sp" | "memory/stack" => {
            format!("SP is {0:02X}, so the next push goes to 01{0:02X}", cpu.sp)
        }
        _ => return None,
    })
}

fn holds(name: char, value: u8) -> String {
    let decimal = if value > 9 {
        format!(", which is {value} in decimal")
    } else {
        String::new()
    };
    format!("{name} holds {value:02X}{decimal}")
}
