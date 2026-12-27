//! Turning bytes back into readable assembly.

use core::fmt;

use crate::opcode::{Mode, Opcode};

/// One disassembled instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Instruction {
    /// Where the instruction starts.
    pub address: u16,
    /// Its opcode: name, addressing mode, and whether it is undocumented.
    pub opcode: Opcode,
    /// The raw operand: a byte, or a two-byte address. Zero if there is none.
    pub operand: u16,
}

impl Instruction {
    /// Read the instruction at `address`. `peek` looks at a byte of memory; it
    /// should have no side effects. Addresses wrap at the end of memory.
    ///
    /// ```
    /// use emu6502_cpu::Instruction;
    ///
    /// let memory = [0xD0, 0xFB];
    /// let line = Instruction::read(0x0605, |addr| memory[addr as usize - 0x0605]);
    /// assert_eq!(line.to_string(), "BNE $0602");
    /// ```
    pub fn read(address: u16, peek: impl Fn(u16) -> u8) -> Self {
        let opcode = Opcode::decode(peek(address));
        let mut operand = 0;
        if opcode.len() > 1 {
            operand = peek(address.wrapping_add(1)) as u16;
        }
        if opcode.len() > 2 {
            operand |= (peek(address.wrapping_add(2)) as u16) << 8;
        }
        Self {
            address,
            opcode,
            operand,
        }
    }

    /// The instruction's bytes, in memory order.
    pub fn bytes(&self) -> impl Iterator<Item = u8> {
        let [low, high] = self.operand.to_le_bytes();
        [self.opcode.byte, low, high]
            .into_iter()
            .take(self.opcode.len() as usize)
    }

    /// Where the following instruction starts.
    pub fn next_address(&self) -> u16 {
        self.address.wrapping_add(self.opcode.len() as u16)
    }

    /// Where a branch goes when it is taken. `None` for anything else.
    pub fn branch_target(&self) -> Option<u16> {
        (self.opcode.mode == Mode::Relative).then(|| {
            self.next_address()
                .wrapping_add_signed(self.operand as u8 as i8 as i16)
        })
    }
}

/// Standard 6502 assembly, such as `LDA ($10),Y`.
impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let value = self.operand;
        write!(f, "{}", self.opcode.mnemonic)?;
        match self.opcode.mode {
            Mode::Implied => Ok(()),
            Mode::Accumulator => write!(f, " A"),
            Mode::Immediate => write!(f, " #${value:02X}"),
            Mode::ZeroPage => write!(f, " ${value:02X}"),
            Mode::ZeroPageX => write!(f, " ${value:02X},X"),
            Mode::ZeroPageY => write!(f, " ${value:02X},Y"),
            Mode::Absolute => write!(f, " ${value:04X}"),
            Mode::AbsoluteX => write!(f, " ${value:04X},X"),
            Mode::AbsoluteY => write!(f, " ${value:04X},Y"),
            Mode::Indirect => write!(f, " (${value:04X})"),
            Mode::IndirectX => write!(f, " (${value:02X},X)"),
            Mode::IndirectY => write!(f, " (${value:02X}),Y"),
            Mode::Relative => write!(f, " ${:04X}", self.branch_target().unwrap_or_default()),
        }
    }
}

/// Disassemble instruction after instruction, starting at `address`. The
/// iterator never ends; use `take` or `take_while`.
pub fn disassemble(address: u16, peek: impl Fn(u16) -> u8) -> impl Iterator<Item = Instruction> {
    let mut next = address;
    core::iter::repeat_with(move || {
        let instruction = Instruction::read(next, &peek);
        next = instruction.next_address();
        instruction
    })
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::string::ToString;
    use std::vec::Vec;

    fn text(address: u16, bytes: &[u8]) -> std::string::String {
        Instruction::read(address, |addr| {
            bytes
                .get(addr.wrapping_sub(address) as usize)
                .copied()
                .unwrap_or(0)
        })
        .to_string()
    }

    #[test]
    fn every_addressing_mode_reads_as_standard_assembly() {
        let cases: &[(&[u8], &str)] = &[
            (&[0xE8], "INX"),
            (&[0x0A], "ASL A"),
            (&[0xA9, 0x05], "LDA #$05"),
            (&[0xA5, 0x10], "LDA $10"),
            (&[0xB5, 0x10], "LDA $10,X"),
            (&[0xB6, 0x10], "LDX $10,Y"),
            (&[0xAD, 0x34, 0x12], "LDA $1234"),
            (&[0xBD, 0x34, 0x12], "LDA $1234,X"),
            (&[0xB9, 0x34, 0x12], "LDA $1234,Y"),
            (&[0x6C, 0x34, 0x12], "JMP ($1234)"),
            (&[0xA1, 0x10], "LDA ($10,X)"),
            (&[0xB1, 0x10], "LDA ($10),Y"),
            (&[0xF0, 0x02], "BEQ $0604"),
        ];
        for (bytes, expected) in cases {
            assert_eq!(&text(0x0600, bytes), expected);
        }
    }

    #[test]
    fn branches_show_where_they_go() {
        assert_eq!(text(0x0605, &[0xD0, 0xFB]), "BNE $0602");
    }

    #[test]
    fn operands_wrap_around_the_end_of_memory() {
        let mut memory = std::vec![0u8; 0x10000];
        memory[0xFFFF] = 0xAD;
        memory[0x0000] = 0x34;
        memory[0x0001] = 0x12;
        let line = Instruction::read(0xFFFF, |addr| memory[addr as usize]);
        assert_eq!(line.to_string(), "LDA $1234");
        assert_eq!(line.next_address(), 0x0002);
    }

    #[test]
    fn undocumented_opcodes_are_named_and_marked() {
        let line = Instruction::read(0, |addr| [0xA7, 0x10][addr as usize]);
        assert_eq!(line.to_string(), "LAX $10");
        assert!(line.opcode.undocumented);
    }

    #[test]
    fn a_listing_walks_from_one_instruction_to_the_next() {
        let program = [0xA2, 0x00, 0xE8, 0x00];
        let lines: Vec<_> = disassemble(0x0600, |addr| program[addr as usize - 0x0600])
            .take(3)
            .map(|line| (line.address, line.to_string(), line.bytes().count()))
            .collect();
        assert_eq!(
            lines,
            [
                (0x0600, "LDX #$00".to_string(), 2),
                (0x0602, "INX".to_string(), 1),
                (0x0603, "BRK".to_string(), 1),
            ]
        );
    }
}
