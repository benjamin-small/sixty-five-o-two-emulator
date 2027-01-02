//! Telling code from data.

use alloc::vec;
use alloc::vec::Vec;
use core::ops::RangeInclusive;

use emu6502_cpu::{Instruction, MemoryUse, Mnemonic, Mode};

use crate::Machine;

const ADDRESSES: usize = 0x10000;

/// What a byte of memory is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ByteKind {
    /// Not an instruction, as far as anyone can tell.
    Data,
    /// The first byte of an instruction.
    Start,
    /// A later byte of one.
    Rest,
}

/// What an instruction does with the address it names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UseKind {
    /// Calls the routine there: `JSR`.
    Call,
    /// Goes on from there: `JMP`.
    Jump,
    /// Goes on from there if a flag says so, as `BNE` does.
    Branch,
    /// Reads the byte there.
    Read,
    /// Writes to it.
    Write,
    /// Reads it and writes a new value, as `INC` does.
    Change,
}

impl UseKind {
    /// Whether it reads the byte there.
    pub fn reads(self) -> bool {
        matches!(self, Self::Read | Self::Change)
    }

    /// Whether it writes to the byte there.
    pub fn writes(self) -> bool {
        matches!(self, Self::Write | Self::Change)
    }
}

/// An instruction that names an address. Get these with [`CodeMap::uses`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Use {
    /// Where the instruction is.
    pub by: u16,
    /// The address it names. If it adds X or Y, this is before adding.
    pub address: u16,
    /// What it does there.
    pub kind: UseKind,
}

impl Use {
    /// What an instruction does with the address it names, if it names one.
    ///
    /// `STA ($FB),Y` names `$FB`, and only reads what is there. Where it writes to
    /// depends on that.
    pub fn of(instruction: &Instruction) -> Option<Self> {
        let Instruction {
            address: by,
            opcode,
            operand,
        } = *instruction;
        let (address, kind) = match (opcode.mode, opcode.mnemonic) {
            (Mode::Implied | Mode::Accumulator | Mode::Immediate, _) => return None,
            (Mode::Relative, _) => (instruction.branch_target()?, UseKind::Branch),
            (Mode::Indirect | Mode::IndirectX | Mode::IndirectY, _) => (operand, UseKind::Read),
            (_, Mnemonic::JSR) => (operand, UseKind::Call),
            (_, Mnemonic::JMP) => (operand, UseKind::Jump),
            (_, mnemonic) => match mnemonic.memory_use() {
                MemoryUse::Read => (operand, UseKind::Read),
                MemoryUse::Write => (operand, UseKind::Write),
                MemoryUse::Modify => (operand, UseKind::Change),
                MemoryUse::Special => return None,
            },
        };
        Some(Self { by, address, kind })
    }
}

/// Which bytes of memory are instructions.
///
/// Memory doesn't say what is code and what is a picture. This finds out by
/// following the program: from places known to be code, from where interrupts
/// go, and from every instruction that has run, on through jumps, calls and
/// branches. Whatever it never gets to is data.
///
/// ```
/// # use emu6502_machine::{FlatMachine, Machine};
/// use emu6502_machine::{ByteKind, CodeMap};
///
/// // JMP over two bytes of data to an RTS
/// let machine = FlatMachine::with_program(0x0600, &[0x4C, 0x05, 0x06, 0xA9, 0x01, 0x60])?;
/// let mut code = CodeMap::default();
/// code.known.push(0x0600);
/// code.find(&machine);
/// assert_eq!(code.bytes[0x0603], ByteKind::Data);
/// assert_eq!(code.bytes[0x0605], ByteKind::Start);
/// # Ok::<(), emu6502_machine::LoadError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeMap {
    /// Places you know to be code, such as the routines a program has names
    /// for.
    pub known: Vec<u16>,
    /// Places you know to be code, but where no routine has to start, such as a line
    /// that someone named in the middle of one. Only [`routines`](Self::routines)
    /// treats these differently.
    pub known_places: Vec<u16>,
    /// Places you know to be data, such as the tables a program has names for.
    /// They keep it from running on past a branch that is always taken. What
    /// has run counts for more.
    pub known_data: Vec<u16>,
    /// For each address, the opcode that ran there last. It only counts while
    /// that opcode is still there. A [`Debugger`](crate::Debugger) fills this
    /// in as it runs.
    pub ran: Vec<Option<u8>>,
    /// What each byte is. [`find`](Self::find) works this out.
    pub bytes: Vec<ByteKind>,
}

impl Default for CodeMap {
    fn default() -> Self {
        Self {
            known: Vec::new(),
            known_places: Vec::new(),
            known_data: Vec::new(),
            ran: vec![None; ADDRESSES],
            bytes: vec![ByteKind::Data; ADDRESSES],
        }
    }
}

impl CodeMap {
    /// Work out what each byte of a machine's memory is, as it is now.
    pub fn find<M: Machine + ?Sized>(&mut self, machine: &M) {
        self.bytes.fill(ByteKind::Data);

        // These are certain, even where one instruction is inside another.
        let ran = (0..=0xFFFF).filter(|&at| self.ran[at as usize] == Some(machine.peek(at)));
        let known = self.known.iter().chain(&self.known_places).copied();
        let known = known.filter(|&at| !machine.disassemble(at).opcode.undocumented);
        let certain: Vec<Instruction> = ran
            .chain([machine.current_instruction()])
            .chain(known)
            .map(|at| machine.disassemble(at))
            .collect();
        for instruction in &certain {
            self.bytes[instruction.address as usize] = ByteKind::Start;
        }
        for instruction in &certain {
            self.mark_rest(instruction);
        }

        // An address that was never set leads to zeros, which are BRK.
        let mut places = machine.code_hints();
        places.retain(|&at| machine.peek(at) != 0);
        places.extend(certain.iter().flat_map(ways_on).flatten());
        let mut is_data = vec![false; ADDRESSES];
        for &at in &self.known_data {
            is_data[at as usize] = true;
        }
        while let Some(at) = places.pop() {
            let instruction = machine.disassemble(at);
            let crosses_data = [at]
                .into_iter()
                .chain(rest(&instruction))
                .any(|at| is_data[at as usize]);
            if !crosses_data && self.fits(&instruction) {
                self.bytes[at as usize] = ByteKind::Start;
                self.mark_rest(&instruction);
                places.extend(ways_on(&instruction).into_iter().flatten());
            }
        }
    }

    /// The instructions that name any of some addresses, lowest first, going by what
    /// [`find`](Self::find) found last. Ask for all of a variable's bytes at once:
    ///
    /// ```
    /// # use emu6502_machine::{CodeMap, FlatMachine};
    /// use emu6502_machine::{Use, UseKind};
    ///
    /// // LDA $10, then STA $11, then RTS
    /// let machine = FlatMachine::with_program(0x0600, &[0xA5, 0x10, 0x85, 0x11, 0x60])?;
    /// let mut code = CodeMap::default();
    /// code.find(&machine);
    /// let writes = Use { by: 0x0602, address: 0x11, kind: UseKind::Write };
    /// assert_eq!(code.uses(&machine, 0x11..=0x11), [writes]);
    /// assert_eq!(code.uses(&machine, 0x10..=0x11).len(), 2);
    /// # Ok::<(), emu6502_machine::LoadError>(())
    /// ```
    ///
    /// This can't know about instructions that get to an address some other way: with
    /// an index that starts elsewhere, or through a pointer. A
    /// [`Breakpoint`](crate::Breakpoint) catches those as they happen. With a
    /// cartridge, only the banks that are showing are looked through.
    pub fn uses<M: Machine + ?Sized>(
        &self,
        machine: &M,
        addresses: RangeInclusive<u16>,
    ) -> Vec<Use> {
        (0..=0xFFFF)
            .filter(|&at| self.bytes[at as usize] == ByteKind::Start)
            .filter_map(|at| Use::of(&machine.disassemble(at)))
            .filter(|it| addresses.contains(&it.address))
            .collect()
    }

    /// Whether there could be an instruction here that isn't marked yet.
    fn fits(&self, instruction: &Instruction) -> bool {
        self.bytes[instruction.address as usize] == ByteKind::Data
            && !instruction.opcode.undocumented
            && rest(instruction).all(|at| self.bytes[at as usize] != ByteKind::Start)
    }

    fn mark_rest(&mut self, instruction: &Instruction) {
        for at in rest(instruction) {
            let kind = &mut self.bytes[at as usize];
            if *kind == ByteKind::Data {
                *kind = ByteKind::Rest;
            }
        }
    }
}

/// The addresses of an instruction's bytes after the first.
fn rest(instruction: &Instruction) -> impl Iterator<Item = u16> {
    let address = instruction.address;
    (1..instruction.opcode.len() as u16).map(move |offset| address.wrapping_add(offset))
}

/// Where the processor can go from an instruction: on to the next one, and to
/// the address it names. A jump by way of memory could go anywhere.
fn ways_on(instruction: &Instruction) -> [Option<u16>; 2] {
    let next = Some(instruction.next_address());
    match (instruction.opcode.mnemonic, instruction.opcode.mode) {
        (Mnemonic::JMP, Mode::Absolute) => [Some(instruction.operand), None],
        (Mnemonic::JMP | Mnemonic::RTS | Mnemonic::RTI | Mnemonic::BRK, _) => [None, None],
        (Mnemonic::JSR, _) => [next, Some(instruction.operand)],
        _ => [next, instruction.branch_target()],
    }
}
