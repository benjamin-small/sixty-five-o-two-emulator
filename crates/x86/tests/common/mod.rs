//! Reads the 386 suite of SingleStepTests, and checks our processor against it. Each case
//! is one instruction, with what a real chip had in its registers and memory before
//! and after.
//!
//! The files are in the MOO format: <https://github.com/dbalsom/moo>. They are made of
//! chunks, each with a name of four letters, a length, and what is in it.

use emu6502_x86::{Bus, Cpu, Flags, Instruction, Size, Tick};

/// Some registers, in the order the suite has them, with `None` for one that isn't given.
type Registers = [Option<u32>; 20];

const NAMES: [&str; 20] = [
    "cr0", "cr3", "eax", "ebx", "ecx", "edx", "esi", "edi", "ebp", "esp", "cs", "ds", "es", "fs",
    "gs", "ss", "eip", "eflags", "dr6", "dr7",
];
/// Where the suite's registers are in ours: EAX, EBX, ECX, EDX, ESI, EDI, EBP, ESP.
const GENERAL: [usize; 8] = [0, 3, 1, 2, 6, 7, 5, 4];
/// The same for CS, DS, ES, FS, GS, SS.
const SEGMENTS: [usize; 6] = [1, 3, 0, 4, 5, 2];
const EIP: usize = 16;
const EFLAGS: usize = 17;

/// The chunks in some bytes, as their names and what they hold.
pub fn chunks(mut bytes: &[u8]) -> impl Iterator<Item = (&[u8], &[u8])> {
    core::iter::from_fn(move || {
        let (name, rest) = bytes.split_at_checked(4)?;
        let (length, rest) = rest.split_at_checked(4)?;
        let (inside, rest) = rest.split_at(number(length) as usize);
        bytes = rest;
        Some((name, inside))
    })
}

fn number(bytes: &[u8]) -> u32 {
    u32::from_le_bytes(bytes[..4].try_into().unwrap())
}

fn registers(bytes: &[u8]) -> Registers {
    let given = number(bytes);
    let mut values = bytes[4..].chunks_exact(4).map(number);
    core::array::from_fn(|index| (given >> index & 1 != 0).then(|| values.next().unwrap()))
}

fn memory(bytes: &[u8]) -> Vec<(u32, u8)> {
    let entries = bytes[4..].chunks_exact(5);
    entries.map(|entry| (number(entry), entry[4])).collect()
}

/// The bits of the registers that Intel defines, for all of a file's cases.
pub struct Defined(Registers);

impl Defined {
    /// Every bit.
    pub fn all() -> Self {
        Self([None; 20])
    }

    /// Every bit but some of the flags.
    pub fn flags(mask: u32) -> Self {
        let mut defined = Self::all();
        defined.0[EFLAGS] = Some(mask | 0xFFFF_0000);
        defined
    }

    /// As an `RM32` chunk, for the flags alone.
    pub fn chunk(&self) -> Vec<u8> {
        let flags = self.0[EFLAGS].unwrap_or(!0);
        [1 << EFLAGS, flags]
            .iter()
            .flat_map(|n: &u32| n.to_le_bytes())
            .collect()
    }

    /// Read them from an `RM32` chunk.
    pub fn read(chunk: &[u8]) -> Self {
        Self(registers(chunk))
    }
}

/// One instruction, before and after.
pub struct Case {
    /// Its number in its file.
    pub index: u32,
    name: String,
    bytes: Vec<u8>,
    before: Registers,
    after: Registers,
    memory_before: Vec<(u32, u8)>,
    memory_after: Vec<(u32, u8)>,
    /// The interrupt it ended in, and where the flags are that it pushed.
    pub exception: Option<(u8, u32)>,
}

impl Case {
    /// Read one from a `TEST` chunk.
    pub fn read(chunk: &[u8]) -> Self {
        let mut case = Case {
            index: number(chunk),
            name: String::new(),
            bytes: Vec::new(),
            before: [None; 20],
            after: [None; 20],
            memory_before: Vec::new(),
            memory_after: Vec::new(),
            exception: None,
        };
        for (name, inside) in chunks(&chunk[4..]) {
            match name {
                b"NAME" => case.name = String::from_utf8_lossy(&inside[4..]).into(),
                b"BYTS" => case.bytes = inside[4..].to_vec(),
                b"EXCP" => case.exception = Some((inside[0], number(&inside[1..]))),
                b"INIT" => (case.before, case.memory_before) = state(inside),
                b"FINA" => (case.after, case.memory_after) = state(inside),
                _ => {}
            }
        }
        case
    }

    /// The instruction's length. Each case ends with a `HLT`, which isn't part of it.
    pub fn length(&self) -> usize {
        self.bytes.len() - 1
    }

    /// Run it in `memory`, which must be as wide as [`Memory::new`] makes it.
    pub fn check(&self, defined: &Defined, memory: &mut Memory) -> Result<(), String> {
        let before = |index: usize| self.before[index].unwrap();
        memory.clear();
        for &(address, value) in &self.memory_before {
            memory.write(address, value);
        }
        let mut cpu = Cpu::new();
        for (index, register) in GENERAL.into_iter().enumerate() {
            cpu.registers[register] = before(2 + index);
        }
        for (index, segment) in SEGMENTS.into_iter().enumerate() {
            cpu.set_segment(segment, before(10 + index) as u16);
        }
        cpu.ip = before(EIP);
        cpu.flags = Flags::from_bits(before(EFLAGS));

        let start = cpu.ip;
        let line = Instruction::read(start, Size::Word, |offset| {
            memory.bytes[cpu.segments[1].base.wrapping_add(offset) as usize]
        });
        if line.length as usize != self.length() && !line.is_invalid() {
            let (ours, theirs) = (line.length, self.length());
            return Err(format!("{}: {ours} bytes, not {theirs}: {line}", self.name));
        }

        // Every case ends at a HLT, wherever the instruction leads. Some lead back to the same
        // instruction first.
        let mut interrupted = None;
        for _ in 0..1000 {
            match cpu.tick(memory) {
                Tick::Halted => break,
                Tick::Interrupted(vector) => interrupted = interrupted.or(Some(vector)),
                _ => {}
            }
        }

        let mut wrong = Vec::new();
        if interrupted != self.exception.map(|(vector, _)| vector)
            && !matches!(line.mnemonic.name(), "INT" | "INT3" | "INTO" | "INT1")
        {
            wrong.push(format!(
                "ended in {interrupted:?}, not {:?}",
                self.exception
            ));
        }
        let mut compare = |index: usize, ours: u32| {
            let theirs = self.after[index].unwrap_or(before(index));
            let mask = defined.0[index].unwrap_or(!0);
            let mask = if index == EFLAGS {
                mask & 0x3_FFFF
            } else {
                mask
            };
            if (ours ^ theirs) & mask != 0 {
                wrong.push(format!("{} {ours:X}, not {theirs:X}", NAMES[index]));
            }
        };
        for (index, register) in GENERAL.into_iter().enumerate() {
            compare(2 + index, cpu.registers[register]);
        }
        for (index, segment) in SEGMENTS.into_iter().enumerate() {
            compare(10 + index, cpu.segments[segment].selector as u32);
        }
        compare(EIP, cpu.ip);
        compare(EFLAGS, cpu.flags.to_bits());

        let flags_at = self.exception.map(|(_, address)| address);
        for &(address, theirs) in &self.memory_after {
            let ours = memory.read(address);
            // Flags that Intel leaves undefined are pushed too.
            let mask = match flags_at.map(|flags| address.wrapping_sub(flags)) {
                Some(byte @ 0..=1) => defined.0[EFLAGS].unwrap_or(!0) >> (byte * 8),
                _ => !0,
            };
            if (ours ^ theirs) & mask as u8 != 0 {
                wrong.push(format!("[{address:X}] {ours:02X}, not {theirs:02X}"));
            }
        }
        let known = |address| {
            let mut all = self.memory_before.iter().chain(&self.memory_after);
            all.any(|&(known, _)| known == address)
        };
        for &(address, value) in &memory.written {
            if !known(address) && value != 0 {
                wrong.push(format!("wrote {value:02X} to [{address:X}]"));
            }
        }
        if wrong.is_empty() {
            return Ok(());
        }
        let changes: Vec<_> = (0..20)
            .map(|index| format!("{}={:X}", NAMES[index], before(index)))
            .collect();
        Err(format!(
            "#{} {} ({line}): {}\n    from {}",
            self.index,
            self.name,
            wrong.join(", "),
            changes.join(" ")
        ))
    }
}

fn state(chunk: &[u8]) -> (Registers, Vec<(u32, u8)>) {
    let mut state = ([None; 20], Vec::new());
    for (name, inside) in chunks(chunk) {
        match name {
            b"RG32" => state.0 = registers(inside),
            b"RAM " => state.1 = memory(inside),
            _ => {}
        }
    }
    state
}

/// A megabyte and a bit, which is all that real mode reaches. It remembers what was
/// written, so that the next case can start clean without clearing all of it.
pub struct Memory {
    bytes: Vec<u8>,
    written: Vec<(u32, u8)>,
}

impl Memory {
    pub fn new() -> Self {
        Self {
            bytes: vec![0; 0x11_0000],
            written: Vec::new(),
        }
    }

    fn clear(&mut self) {
        for (address, _) in self.written.drain(..) {
            self.bytes[address as usize] = 0;
        }
    }
}

impl Bus for Memory {
    fn read(&mut self, address: u32) -> u8 {
        self.bytes[address as usize]
    }

    fn write(&mut self, address: u32, value: u8) {
        self.bytes[address as usize] = value;
        self.written.push((address, value));
    }
}
