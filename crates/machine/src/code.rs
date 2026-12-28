//! Telling code from data.

use alloc::vec;
use alloc::vec::Vec;

use emu6502_cpu::{Instruction, Mnemonic, Mode};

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
        let known = self.known.iter().copied();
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
