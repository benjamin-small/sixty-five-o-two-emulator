//! What every opcode means. The processor and the disassembler both read this
//! table, so they cannot disagree.

use core::fmt;

/// How an instruction finds the data it works on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mode {
    /// No operand: `INX`.
    Implied,
    /// Works on A itself: `ASL A`.
    Accumulator,
    /// The value is the next byte: `LDA #$05`.
    Immediate,
    /// A one-byte address in the first 256 bytes: `LDA $10`.
    ZeroPage,
    /// Zero page plus X, wrapping within the page: `LDA $10,X`.
    ZeroPageX,
    /// Zero page plus Y, wrapping within the page: `LDX $10,Y`.
    ZeroPageY,
    /// A full two-byte address: `LDA $1234`.
    Absolute,
    /// A full address plus X: `LDA $1234,X`.
    AbsoluteX,
    /// A full address plus Y: `LDA $1234,Y`.
    AbsoluteY,
    /// The address is stored at another address. Only `JMP ($1234)`.
    Indirect,
    /// Add X to a zero page address, then read the real address from there:
    /// `LDA ($10,X)`.
    IndirectX,
    /// Read an address from zero page, then add Y to it: `LDA ($10),Y`.
    IndirectY,
    /// A signed distance from the next instruction, used by branches.
    Relative,
}

impl Mode {
    /// How many bytes follow the opcode.
    pub const fn operand_len(self) -> u8 {
        match self {
            Mode::Implied | Mode::Accumulator => 0,
            Mode::Absolute | Mode::AbsoluteX | Mode::AbsoluteY | Mode::Indirect => 2,
            _ => 1,
        }
    }
}

/// What an instruction does with the memory it addresses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MemoryUse {
    /// Reads a value.
    Read,
    /// Writes a value.
    Write,
    /// Reads a value, writes it back unchanged, then writes the new value.
    Modify,
    /// Has its own sequence: stack, jump, and branch instructions, and those
    /// with no memory operand.
    Special,
}

macro_rules! mnemonics {
    ($($(#[$meta:meta])* $name:ident),+ $(,)?) => {
        /// An instruction's name.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[allow(clippy::upper_case_acronyms)]
        pub enum Mnemonic { $($(#[$meta])* $name),+ }

        impl Mnemonic {
            /// The name as written in assembly, such as `"LDA"`.
            pub const fn name(self) -> &'static str {
                match self { $(Mnemonic::$name => stringify!($name)),+ }
            }
        }
    };
}

mnemonics! {
    /// Add with carry.
    ADC,
    /// Bitwise AND with A.
    AND,
    /// Shift left.
    ASL,
    /// Branch if carry is clear.
    BCC,
    /// Branch if carry is set.
    BCS,
    /// Branch if the result was zero (equal).
    BEQ,
    /// Test bits against A.
    BIT,
    /// Branch if the result was negative.
    BMI,
    /// Branch if the result was not zero (not equal).
    BNE,
    /// Branch if the result was positive.
    BPL,
    /// Software interrupt.
    BRK,
    /// Branch if overflow is clear.
    BVC,
    /// Branch if overflow is set.
    BVS,
    /// Clear carry.
    CLC,
    /// Clear decimal mode.
    CLD,
    /// Allow maskable interrupts.
    CLI,
    /// Clear overflow.
    CLV,
    /// Compare with A.
    CMP,
    /// Compare with X.
    CPX,
    /// Compare with Y.
    CPY,
    /// Subtract one from memory.
    DEC,
    /// Subtract one from X.
    DEX,
    /// Subtract one from Y.
    DEY,
    /// Bitwise exclusive OR with A.
    EOR,
    /// Add one to memory.
    INC,
    /// Add one to X.
    INX,
    /// Add one to Y.
    INY,
    /// Jump.
    JMP,
    /// Call a subroutine.
    JSR,
    /// Load A.
    LDA,
    /// Load X.
    LDX,
    /// Load Y.
    LDY,
    /// Shift right.
    LSR,
    /// Do nothing.
    NOP,
    /// Bitwise OR with A.
    ORA,
    /// Push A.
    PHA,
    /// Push the status flags.
    PHP,
    /// Pull A.
    PLA,
    /// Pull the status flags.
    PLP,
    /// Rotate left through carry.
    ROL,
    /// Rotate right through carry.
    ROR,
    /// Return from an interrupt.
    RTI,
    /// Return from a subroutine.
    RTS,
    /// Subtract with borrow.
    SBC,
    /// Set carry.
    SEC,
    /// Set decimal mode.
    SED,
    /// Ignore maskable interrupts.
    SEI,
    /// Store A.
    STA,
    /// Store X.
    STX,
    /// Store Y.
    STY,
    /// Copy A to X.
    TAX,
    /// Copy A to Y.
    TAY,
    /// Copy the stack pointer to X.
    TSX,
    /// Copy X to A.
    TXA,
    /// Copy X to the stack pointer.
    TXS,
    /// Copy Y to A.
    TYA,

    /// Undocumented: AND, then shift A right.
    ALR,
    /// Undocumented: AND, then copy N into carry.
    ANC,
    /// Undocumented and unstable: roughly `A = X AND value`.
    ANE,
    /// Undocumented: AND, then rotate A right with unusual flags.
    ARR,
    /// Undocumented: DEC, then CMP.
    DCP,
    /// Undocumented: INC, then SBC.
    ISC,
    /// Undocumented: locks up the processor until reset.
    JAM,
    /// Undocumented: A, X and SP all become `value AND SP`.
    LAS,
    /// Undocumented: load A and X together.
    LAX,
    /// Undocumented and unstable: roughly `A = X = value`.
    LXA,
    /// Undocumented: ROL, then AND.
    RLA,
    /// Undocumented: ROR, then ADC.
    RRA,
    /// Undocumented: store `A AND X`.
    SAX,
    /// Undocumented: `X = (A AND X) - value`.
    SBX,
    /// Undocumented: store `A AND X AND (high address byte + 1)`.
    SHA,
    /// Undocumented: store `X AND (high address byte + 1)`.
    SHX,
    /// Undocumented: store `Y AND (high address byte + 1)`.
    SHY,
    /// Undocumented: ASL, then ORA.
    SLO,
    /// Undocumented: LSR, then EOR.
    SRE,
    /// Undocumented: `SP = A AND X`, then store like SHA.
    TAS,
}

impl Mnemonic {
    /// What the instruction does with memory when it has a memory operand.
    pub const fn memory_use(self) -> MemoryUse {
        use Mnemonic::*;
        match self {
            ADC | AND | BIT | CMP | CPX | CPY | EOR | LDA | LDX | LDY | ORA | SBC | NOP | ALR
            | ANC | ANE | ARR | LAS | LAX | LXA | SBX => MemoryUse::Read,
            STA | STX | STY | SAX | SHA | SHX | SHY | TAS => MemoryUse::Write,
            ASL | DEC | INC | LSR | ROL | ROR | DCP | ISC | RLA | RRA | SLO | SRE => {
                MemoryUse::Modify
            }
            _ => MemoryUse::Special,
        }
    }

    const fn is_undocumented(self) -> bool {
        use Mnemonic::*;
        matches!(
            self,
            ALR | ANC
                | ANE
                | ARR
                | DCP
                | ISC
                | JAM
                | LAS
                | LAX
                | LXA
                | RLA
                | RRA
                | SAX
                | SBX
                | SHA
                | SHX
                | SHY
                | SLO
                | SRE
                | TAS
        )
    }
}

impl fmt::Display for Mnemonic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// One entry in the opcode table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Opcode {
    /// The opcode byte.
    pub byte: u8,
    /// The instruction's name.
    pub mnemonic: Mnemonic,
    /// How it finds its data.
    pub mode: Mode,
    /// True for opcodes the chip's makers never documented.
    pub undocumented: bool,
}

impl Opcode {
    /// Look up an opcode byte. Every byte means something.
    pub const fn decode(byte: u8) -> Opcode {
        let (mnemonic, mode) = TABLE[byte as usize];
        let undocumented = mnemonic.is_undocumented()
            // Extra copies of documented instructions.
            || (matches!(mnemonic, Mnemonic::NOP) && byte != 0xEA)
            || byte == 0xEB;
        Opcode {
            byte,
            mnemonic,
            mode,
            undocumented,
        }
    }

    /// The instruction's length in bytes, including the opcode.
    pub const fn len(self) -> u8 {
        1 + self.mode.operand_len()
    }

    /// Always false: every instruction has at least its opcode byte.
    pub const fn is_empty(self) -> bool {
        false
    }
}

/// Sixteen rows of sixteen, in opcode order.
#[rustfmt::skip]
const TABLE: [(Mnemonic, Mode); 256] = {
    use Mnemonic::*;
    use Mode::{
        Absolute as Abs, AbsoluteX as AbX, AbsoluteY as AbY, Accumulator as Acc, Immediate as Imm,
        Implied as Imp, Indirect as Ind, IndirectX as InX, IndirectY as InY, Relative as Rel,
        ZeroPage as Zp, ZeroPageX as ZpX, ZeroPageY as ZpY,
    };
    [
        // 0x
        (BRK, Imp), (ORA, InX), (JAM, Imp), (SLO, InX), (NOP, Zp),  (ORA, Zp),  (ASL, Zp),  (SLO, Zp),
        (PHP, Imp), (ORA, Imm), (ASL, Acc), (ANC, Imm), (NOP, Abs), (ORA, Abs), (ASL, Abs), (SLO, Abs),
        // 1x
        (BPL, Rel), (ORA, InY), (JAM, Imp), (SLO, InY), (NOP, ZpX), (ORA, ZpX), (ASL, ZpX), (SLO, ZpX),
        (CLC, Imp), (ORA, AbY), (NOP, Imp), (SLO, AbY), (NOP, AbX), (ORA, AbX), (ASL, AbX), (SLO, AbX),
        // 2x
        (JSR, Abs), (AND, InX), (JAM, Imp), (RLA, InX), (BIT, Zp),  (AND, Zp),  (ROL, Zp),  (RLA, Zp),
        (PLP, Imp), (AND, Imm), (ROL, Acc), (ANC, Imm), (BIT, Abs), (AND, Abs), (ROL, Abs), (RLA, Abs),
        // 3x
        (BMI, Rel), (AND, InY), (JAM, Imp), (RLA, InY), (NOP, ZpX), (AND, ZpX), (ROL, ZpX), (RLA, ZpX),
        (SEC, Imp), (AND, AbY), (NOP, Imp), (RLA, AbY), (NOP, AbX), (AND, AbX), (ROL, AbX), (RLA, AbX),
        // 4x
        (RTI, Imp), (EOR, InX), (JAM, Imp), (SRE, InX), (NOP, Zp),  (EOR, Zp),  (LSR, Zp),  (SRE, Zp),
        (PHA, Imp), (EOR, Imm), (LSR, Acc), (ALR, Imm), (JMP, Abs), (EOR, Abs), (LSR, Abs), (SRE, Abs),
        // 5x
        (BVC, Rel), (EOR, InY), (JAM, Imp), (SRE, InY), (NOP, ZpX), (EOR, ZpX), (LSR, ZpX), (SRE, ZpX),
        (CLI, Imp), (EOR, AbY), (NOP, Imp), (SRE, AbY), (NOP, AbX), (EOR, AbX), (LSR, AbX), (SRE, AbX),
        // 6x
        (RTS, Imp), (ADC, InX), (JAM, Imp), (RRA, InX), (NOP, Zp),  (ADC, Zp),  (ROR, Zp),  (RRA, Zp),
        (PLA, Imp), (ADC, Imm), (ROR, Acc), (ARR, Imm), (JMP, Ind), (ADC, Abs), (ROR, Abs), (RRA, Abs),
        // 7x
        (BVS, Rel), (ADC, InY), (JAM, Imp), (RRA, InY), (NOP, ZpX), (ADC, ZpX), (ROR, ZpX), (RRA, ZpX),
        (SEI, Imp), (ADC, AbY), (NOP, Imp), (RRA, AbY), (NOP, AbX), (ADC, AbX), (ROR, AbX), (RRA, AbX),
        // 8x
        (NOP, Imm), (STA, InX), (NOP, Imm), (SAX, InX), (STY, Zp),  (STA, Zp),  (STX, Zp),  (SAX, Zp),
        (DEY, Imp), (NOP, Imm), (TXA, Imp), (ANE, Imm), (STY, Abs), (STA, Abs), (STX, Abs), (SAX, Abs),
        // 9x
        (BCC, Rel), (STA, InY), (JAM, Imp), (SHA, InY), (STY, ZpX), (STA, ZpX), (STX, ZpY), (SAX, ZpY),
        (TYA, Imp), (STA, AbY), (TXS, Imp), (TAS, AbY), (SHY, AbX), (STA, AbX), (SHX, AbY), (SHA, AbY),
        // Ax
        (LDY, Imm), (LDA, InX), (LDX, Imm), (LAX, InX), (LDY, Zp),  (LDA, Zp),  (LDX, Zp),  (LAX, Zp),
        (TAY, Imp), (LDA, Imm), (TAX, Imp), (LXA, Imm), (LDY, Abs), (LDA, Abs), (LDX, Abs), (LAX, Abs),
        // Bx
        (BCS, Rel), (LDA, InY), (JAM, Imp), (LAX, InY), (LDY, ZpX), (LDA, ZpX), (LDX, ZpY), (LAX, ZpY),
        (CLV, Imp), (LDA, AbY), (TSX, Imp), (LAS, AbY), (LDY, AbX), (LDA, AbX), (LDX, AbY), (LAX, AbY),
        // Cx
        (CPY, Imm), (CMP, InX), (NOP, Imm), (DCP, InX), (CPY, Zp),  (CMP, Zp),  (DEC, Zp),  (DCP, Zp),
        (INY, Imp), (CMP, Imm), (DEX, Imp), (SBX, Imm), (CPY, Abs), (CMP, Abs), (DEC, Abs), (DCP, Abs),
        // Dx
        (BNE, Rel), (CMP, InY), (JAM, Imp), (DCP, InY), (NOP, ZpX), (CMP, ZpX), (DEC, ZpX), (DCP, ZpX),
        (CLD, Imp), (CMP, AbY), (NOP, Imp), (DCP, AbY), (NOP, AbX), (CMP, AbX), (DEC, AbX), (DCP, AbX),
        // Ex
        (CPX, Imm), (SBC, InX), (NOP, Imm), (ISC, InX), (CPX, Zp),  (SBC, Zp),  (INC, Zp),  (ISC, Zp),
        (INX, Imp), (SBC, Imm), (NOP, Imp), (SBC, Imm), (CPX, Abs), (SBC, Abs), (INC, Abs), (ISC, Abs),
        // Fx
        (BEQ, Rel), (SBC, InY), (JAM, Imp), (ISC, InY), (NOP, ZpX), (SBC, ZpX), (INC, ZpX), (ISC, ZpX),
        (SED, Imp), (SBC, AbY), (NOP, Imp), (ISC, AbY), (NOP, AbX), (SBC, AbX), (INC, AbX), (ISC, AbX),
    ]
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_chip_has_151_documented_opcodes() {
        let documented = (0..=255u8)
            .filter(|&byte| !Opcode::decode(byte).undocumented)
            .count();
        assert_eq!(documented, 151);
    }

    #[test]
    fn twelve_opcodes_jam_the_chip() {
        let jams = (0..=255u8)
            .filter(|&byte| Opcode::decode(byte).mnemonic == Mnemonic::JAM)
            .count();
        assert_eq!(jams, 12);
    }
}
