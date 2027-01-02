//! Bytes as instructions, and instructions as text.

use core::convert::Infallible;
use core::fmt;

use crate::opcode::{Entry, Mnemonic, Place, Width, REGISTER_NAMES, SEGMENT_NAMES};

/// How many bytes a value has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Size {
    /// One.
    Byte = 1,
    /// Two.
    Word = 2,
    /// Four.
    Dword = 4,
}

impl Size {
    /// How many bytes.
    #[inline(always)]
    pub const fn bytes(self) -> u32 {
        self as u32
    }

    /// How many bits.
    #[inline(always)]
    pub const fn bits(self) -> u32 {
        self as u32 * 8
    }

    /// The largest number that fits, which has every bit set.
    #[inline(always)]
    pub const fn mask(self) -> u32 {
        match self {
            Size::Byte => 0xFF,
            Size::Word => 0xFFFF,
            Size::Dword => 0xFFFF_FFFF,
        }
    }

    /// Widen a value of this size to 32 bits, with its sign.
    #[inline(always)]
    pub const fn signed(self, value: u32) -> i32 {
        match self {
            Size::Byte => value as i8 as i32,
            Size::Word => value as i16 as i32,
            Size::Dword => value as i32,
        }
    }
}

/// Which place in memory an instruction names: `base + index * scale + displacement`, in
/// a segment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Memory {
    /// The segment register's number, in the order of [`SEGMENT_NAMES`].
    pub segment: u8,
    /// A register to add.
    pub base: Option<u8>,
    /// Another register to add.
    pub index: Option<u8>,
    /// How many times to double the index first.
    pub doublings: u8,
    /// A number to add.
    pub displacement: u32,
    /// How wide the sum is. Whatever doesn't fit is dropped.
    pub size: Size,
}

/// What an instruction works on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Operand {
    /// Nothing.
    None,
    /// A general register. For a byte, 4 to 7 are AH, CH, DH and BH.
    Register(u8, Size),
    /// The place in the instruction's [`memory`](Instruction::memory).
    Memory(Size),
    /// The place in the instruction's `memory`, which holds an offset and then a segment.
    FarMemory,
    /// A segment register.
    Segment(u8),
    /// A control register, such as CR0.
    Control(u8),
    /// A breakpoint register, such as DR7.
    Debug(u8),
    /// A register for testing the chip.
    Test(u8),
    /// A number.
    Number(u32, Size),
    /// Where to jump, as an offset in the same segment.
    Target(u32),
    /// Where to jump, as a segment and an offset.
    Far(u16, u32),
}

/// A prefix that repeats a string instruction, as many times as CX says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Repeat {
    /// `REP`. One that compares also stops at the first difference: `REPE`.
    WhileEqual,
    /// `REPNE`. One that compares also stops at the first match.
    WhileNotEqual,
}

/// One instruction, taken apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Instruction {
    /// Its offset in the code segment.
    pub address: u32,
    /// How many bytes it has.
    pub length: u8,
    /// What it does.
    pub mnemonic: Mnemonic,
    /// What it works on, the one that changes first.
    pub operands: [Operand; 3],
    /// The place in memory that an operand names. Only one of them can.
    pub memory: Memory,
    /// How wide its work is, where the operands don't say.
    pub size: Size,
    /// The segment register that a prefix names.
    pub segment: Option<u8>,
    /// The prefix that repeats it.
    pub repeat: Option<Repeat>,
    /// The prefix that keeps other processors away from memory meanwhile.
    pub lock: bool,
}

/// The longest instruction that the processor accepts, prefixes included.
pub(crate) const LONGEST: u8 = 15;

const SS: u8 = 2;
const DS: u8 = 3;

impl Instruction {
    /// Read the instruction at `address`, an offset in the code segment. `peek` looks at a
    /// byte there, and should have no side effects.
    ///
    /// The same bytes mean something else in 16-bit and in 32-bit code, so `code` says which it
    /// is: [`Size::Word`] or [`Size::Dword`]. [`Cpu::code_size`](crate::Cpu::code_size) knows for
    /// a running program.
    ///
    /// ```
    /// use emu6502_x86::{Instruction, Size};
    ///
    /// let code = [0x8B, 0x47, 0x02];
    /// let peek = |offset: u32| code[offset as usize - 0x100];
    /// let line = Instruction::read(0x100, Size::Word, peek);
    /// assert_eq!(line.to_string(), "MOV AX,[BX+0002]");
    /// assert_eq!(line.length, 3);
    ///
    /// let line = Instruction::read(0x100, Size::Dword, peek);
    /// assert_eq!(line.to_string(), "MOV EAX,[EDI+00000002]");
    /// ```
    pub fn read(address: u32, code: Size, peek: impl Fn(u32) -> u8) -> Self {
        let first = peek(address);
        Self::decode(address, code, |offset| Ok::<_, Infallible>(peek(offset)))
            .ok()
            .filter(|line| line.length <= LONGEST)
            .unwrap_or(Self::invalid(address, first))
    }

    /// A byte that is no instruction.
    fn invalid(address: u32, byte: u8) -> Self {
        Self {
            address,
            length: 1,
            mnemonic: Mnemonic::Invalid,
            operands: [
                Operand::Number(byte as u32, Size::Byte),
                Operand::None,
                Operand::None,
            ],
            memory: Memory {
                segment: DS,
                base: None,
                index: None,
                doublings: 0,
                displacement: 0,
                size: Size::Word,
            },
            size: Size::Word,
            segment: None,
            repeat: None,
            lock: false,
        }
    }

    /// Take the instruction at `address` apart. It fails if `fetch` does, for one of its bytes. It
    /// may turn out too long to run.
    #[inline(always)]
    pub(crate) fn decode<E>(
        address: u32,
        code: Size,
        mut fetch: impl FnMut(u32) -> Result<u8, E>,
    ) -> Result<Self, E> {
        let mut at = address;
        let mut next = || {
            let byte = fetch(at);
            at = at.wrapping_add(1);
            byte
        };

        let first = next()?;
        let mut line = Self::invalid(address, first);
        let mut opcode = first as u16;
        // A prefix asks for the size that isn't the usual one.
        let (usual, other) = match code {
            Size::Dword => (Size::Dword, Size::Word),
            _ => (Size::Word, Size::Dword),
        };
        let mut wide = usual;
        let mut memory_size = usual;
        loop {
            match opcode {
                0x26 | 0x2E | 0x36 | 0x3E => line.segment = Some((opcode >> 3) as u8 & 3),
                0x64 | 0x65 => line.segment = Some(opcode as u8 - 0x60),
                0x66 => wide = other,
                0x67 => memory_size = other,
                0xF0 => line.lock = true,
                0xF2 => line.repeat = Some(Repeat::WhileNotEqual),
                0xF3 => line.repeat = Some(Repeat::WhileEqual),
                _ => break,
            }
            line.length += 1;
            if line.length > LONGEST {
                return Ok(line);
            }
            opcode = next()? as u16;
        }
        if opcode == 0x0F {
            opcode = 0x100 | next()? as u16;
        }

        line.memory.size = memory_size;
        let mut fields = 0;
        let mut in_memory = false;
        let mut segment = DS;
        if Entry::has_operand_byte(opcode) {
            fields = next()?;
            // The registers that control the processor never have memory beside them.
            in_memory = fields < 0xC0 && !(0x120..0x128).contains(&opcode);
            if in_memory {
                segment = line.memory.read(fields, &mut next)?;
            }
        }
        let which = fields >> 3 & 7;
        let entry = Entry::find(opcode, which);
        line.mnemonic = entry.mnemonic;
        line.size = if entry.bytes { Size::Byte } else { wide };

        let size = |width| match width {
            Width::Byte => Size::Byte,
            Width::Word => Size::Word,
            Width::Full => wide,
        };
        let mut number = |size| {
            Ok(match size {
                Size::Byte => next()? as u32,
                Size::Word => u16::from_le_bytes([next()?, next()?]) as u32,
                Size::Dword => u32::from_le_bytes([next()?, next()?, next()?, next()?]),
            })
        };
        let mut is_valid = entry.mnemonic != Mnemonic::Invalid;
        for (operand, place) in line.operands.iter_mut().zip(entry.places) {
            *operand = match place {
                Place::None => Operand::None,
                Place::Either(width) if in_memory => Operand::Memory(size(width)),
                Place::Either(width) => Operand::Register(fields & 7, size(width)),
                Place::Memory(width) => {
                    is_valid &= in_memory;
                    Operand::Memory(size(width))
                }
                Place::FarMemory => {
                    is_valid &= in_memory;
                    Operand::FarMemory
                }
                Place::Register(width) => Operand::Register(which, size(width)),
                Place::InOpcode(width) => Operand::Register(opcode as u8 & 7, size(width)),
                Place::Fixed(register, width) => Operand::Register(register, size(width)),
                Place::Segment => {
                    is_valid &= which < 6;
                    Operand::Segment(which)
                }
                Place::FixedSegment(register) => Operand::Segment(register),
                Place::Control => {
                    is_valid &= matches!(which, 0 | 2 | 3);
                    Operand::Control(which)
                }
                Place::Debug => Operand::Debug(which),
                Place::Test => {
                    is_valid &= which >= 6;
                    Operand::Test(which)
                }
                Place::Immediate(width) => Operand::Number(number(size(width))?, size(width)),
                Place::SignedByte => {
                    let value = Size::Byte.signed(number(Size::Byte)?) as u32;
                    Operand::Number(value & wide.mask(), wide)
                }
                Place::Number(value) => Operand::Number(value as u32, Size::Byte),
                Place::Address(width) => {
                    line.memory.displacement = number(memory_size)?;
                    Operand::Memory(size(width))
                }
                // Counted from the next instruction, whose address isn't known yet.
                Place::Distance(width) => {
                    Operand::Target(size(width).signed(number(size(width))?) as u32)
                }
                Place::FarAddress => {
                    let offset = number(wide)?;
                    Operand::Far(number(Size::Word)? as u16, offset)
                }
            };
        }
        if entry.places[0] == Place::Segment && which == 1 {
            is_valid = false; // MOV can't change CS
        }
        // A segment register has two bytes, whatever the instruction's size.
        if entry.places[1] == Place::Segment && in_memory {
            line.operands[0] = Operand::Memory(Size::Word);
        }
        // Registers for control are always 32 bits wide.
        if (0x120..0x128).contains(&opcode) {
            for operand in &mut line.operands {
                if let Operand::Register(_, size) = operand {
                    *size = Size::Dword;
                }
            }
        }
        if !is_valid {
            return Ok(Self::invalid(address, first));
        }
        line.length = at.wrapping_sub(address) as u8;
        if let Operand::Target(distance) = &mut line.operands[0] {
            *distance = at.wrapping_add(*distance) & wide.mask();
        }
        line.memory.segment = line.segment.unwrap_or(segment);
        Ok(line)
    }

    /// Whether its bytes are no instruction at all.
    pub fn is_invalid(&self) -> bool {
        self.mnemonic == Mnemonic::Invalid
    }

    /// The offset of the instruction after it.
    pub fn next_address(&self) -> u32 {
        self.address.wrapping_add(self.length as u32)
    }

    /// Where it goes on, or can, if it names that itself: a segment and an offset. `segment` is
    /// the one that the instruction is in. `None` for one that goes by a register or by memory.
    pub fn jump_target(&self, segment: u16) -> Option<(u16, u32)> {
        self.operands.iter().find_map(|operand| match *operand {
            Operand::Target(offset) => Some((segment, offset)),
            Operand::Far(segment, offset) => Some((segment, offset)),
            _ => None,
        })
    }

    /// Its name, with the size where the name tells: `MOVSB`, `CWDE`, `IRETD`.
    fn full_name(&self) -> &'static str {
        use Mnemonic::*;
        let by_size = |names: [&'static str; 3]| match self.size {
            Size::Byte => names[0],
            Size::Word => names[1],
            Size::Dword => names[2],
        };
        match self.mnemonic {
            MoveString => by_size(["MOVSB", "MOVSW", "MOVSD"]),
            CompareString => by_size(["CMPSB", "CMPSW", "CMPSD"]),
            StoreString => by_size(["STOSB", "STOSW", "STOSD"]),
            LoadString => by_size(["LODSB", "LODSW", "LODSD"]),
            ScanString => by_size(["SCASB", "SCASW", "SCASD"]),
            InputString => by_size(["INSB", "INSW", "INSD"]),
            OutputString => by_size(["OUTSB", "OUTSW", "OUTSD"]),
            WidenAx => by_size(["CBW", "CBW", "CWDE"]),
            WidenDx => by_size(["CWD", "CWD", "CDQ"]),
            PushAll => by_size(["PUSHA", "PUSHA", "PUSHAD"]),
            PopAll => by_size(["POPA", "POPA", "POPAD"]),
            PushFlags => by_size(["PUSHF", "PUSHF", "PUSHFD"]),
            PopFlags => by_size(["POPF", "POPF", "POPFD"]),
            ReturnInterrupt => by_size(["IRET", "IRET", "IRETD"]),
            Return => by_size(["RET", "RET", "RETD"]),
            ReturnFar => by_size(["RETF", "RETF", "RETFD"]),
            JumpIfCxZero if self.memory.size == Size::Dword => "JECXZ",
            _ => self.mnemonic.name(),
        }
    }

    /// Whether it is one that [`Repeat`] works on.
    #[inline(always)]
    pub fn is_string(&self) -> bool {
        use Mnemonic::*;
        matches!(
            self.mnemonic,
            MoveString
                | CompareString
                | StoreString
                | LoadString
                | ScanString
                | InputString
                | OutputString
        )
    }

    /// Whether the `LOCK` prefix may be used: only where something in memory is read and
    /// then written.
    pub(crate) fn can_lock(&self) -> bool {
        use Mnemonic::*;
        let [to, from, _] = self.operands;
        let changes = matches!(
            self.mnemonic,
            Add | AddCarry
                | And
                | BitClear
                | BitFlip
                | BitSet
                | Decrement
                | Exchange
                | Increment
                | Negate
                | Not
                | Or
                | Subtract
                | SubtractBorrow
                | Xor
        );
        changes
            && (matches!(to, Operand::Memory(_))
                || matches!(from, Operand::Memory(_)) && self.mnemonic == Exchange)
    }

    /// Whether a register among the operands says how much memory it uses.
    fn shows_size(&self) -> bool {
        use Mnemonic::*;
        let shifts = matches!(
            self.mnemonic,
            RotateLeft
                | RotateRight
                | RotateCarryLeft
                | RotateCarryRight
                | ShiftLeft
                | ShiftRight
                | ShiftRightSigned
                | MoveSigned
                | MoveUnsigned
        );
        let named = |operand: &Operand| {
            matches!(
                operand,
                Operand::Register(..) | Operand::Segment(_) | Operand::Control(_)
            )
        };
        !shifts && self.operands.iter().any(named)
    }
}

impl Memory {
    /// Read which place `fields` names, and any bytes that go with it. Gives the segment
    /// that is used unless a prefix says otherwise.
    #[inline(always)]
    fn read<E>(&mut self, fields: u8, next: &mut impl FnMut() -> Result<u8, E>) -> Result<u8, E> {
        const BX: u8 = 3;
        const SP: u8 = 4;
        const BP: u8 = 5;
        const SI: u8 = 6;
        const DI: u8 = 7;

        let (mode, which) = (fields >> 6, fields & 7);
        // How many bytes of displacement there are.
        let mut extra = match mode {
            0 => 0,
            1 => 1,
            _ => self.size.bytes(),
        };
        if self.size == Size::Word {
            (self.base, self.index) = match which {
                0 => (Some(BX), Some(SI)),
                1 => (Some(BX), Some(DI)),
                2 => (Some(BP), Some(SI)),
                3 => (Some(BP), Some(DI)),
                4 => (Some(SI), None),
                5 => (Some(DI), None),
                6 => (Some(BP), None),
                _ => (Some(BX), None),
            };
            if mode == 0 && which == 6 {
                (self.base, extra) = (None, 2);
            }
        } else {
            let mut base = which;
            if which == SP {
                let more = next()?;
                base = more & 7;
                self.doublings = more >> 6;
                self.index = Some(more >> 3 & 7).filter(|&index| index != SP);
            }
            self.base = Some(base);
            if mode == 0 && base == BP {
                (self.base, extra) = (None, 4);
            }
        }
        // The stack's registers count from the stack's segment.
        let segment = match self.base {
            Some(SP | BP) => SS,
            _ => DS,
        };
        if self.index.is_none() && self.doublings > 0 {
            // Intel leaves this out: with no index, a real 386 doubles the base instead.
            self.index = self.base.take();
        }
        self.displacement = match extra {
            0 => 0,
            1 => next()? as i8 as u32 & self.size.mask(),
            2 => u16::from_le_bytes([next()?, next()?]) as u32,
            _ => u32::from_le_bytes([next()?, next()?, next()?, next()?]),
        };
        Ok(segment)
    }
}

/// `[BX+SI+0004]`, without the segment.
impl fmt::Display for Memory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let e = if self.size == Size::Dword { "E" } else { "" };
        let digits = self.size.bytes() as usize * 2;
        write!(f, "[")?;
        if let Some(base) = self.base {
            write!(f, "{e}{}", REGISTER_NAMES[base as usize & 7])?;
        }
        if let Some(index) = self.index {
            let plus = if self.base.is_some() { "+" } else { "" };
            write!(f, "{plus}{e}{}", REGISTER_NAMES[index as usize & 7])?;
            if self.doublings > 0 {
                write!(f, "*{}", 1 << self.doublings)?;
            }
        }
        let distance = self.size.signed(self.displacement);
        if self.base.is_none() && self.index.is_none() {
            write!(f, "{:0digits$X}", self.displacement)?;
        } else if distance < 0 && distance > -0x1000 {
            write!(f, "-{:0digits$X}", -distance)?;
        } else if distance != 0 {
            write!(f, "+{:0digits$X}", self.displacement)?;
        }
        write!(f, "]")
    }
}

/// Assembly as Intel writes it, such as `MOV AX,[BX+0002]`. Numbers are hexadecimal.
impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.lock {
            write!(f, "LOCK ")?;
        }
        if self.is_string() {
            let compares = matches!(
                self.mnemonic,
                Mnemonic::CompareString | Mnemonic::ScanString
            );
            match self.repeat {
                Some(Repeat::WhileNotEqual) => write!(f, "REPNE ")?,
                Some(Repeat::WhileEqual) if compares => write!(f, "REPE ")?,
                Some(Repeat::WhileEqual) => write!(f, "REP ")?,
                None => {}
            }
        }
        let has_memory = self
            .operands
            .iter()
            .any(|operand| matches!(operand, Operand::Memory(_) | Operand::FarMemory));
        if !has_memory && (self.is_string() || self.mnemonic == Mnemonic::Translate) {
            if let Some(segment) = self.segment {
                write!(f, "{}: ", SEGMENT_NAMES[segment as usize])?;
            }
        }
        write!(f, "{}", self.full_name())?;

        let digits = self.size.bytes().max(2) as usize * 2;
        for (index, operand) in self.operands.iter().enumerate() {
            if *operand == Operand::None {
                break;
            }
            write!(f, "{}", if index == 0 { " " } else { "," })?;
            match *operand {
                Operand::None => {}
                Operand::Register(register, Size::Byte) => {
                    let half = if register < 4 { "L" } else { "H" };
                    write!(f, "{}{half}", ["A", "C", "D", "B"][register as usize & 3])?;
                }
                Operand::Register(register, size) => {
                    let e = if size == Size::Dword { "E" } else { "" };
                    write!(f, "{e}{}", REGISTER_NAMES[register as usize & 7])?;
                }
                Operand::Memory(_) | Operand::FarMemory => {
                    if let (Operand::Memory(size), false) = (operand, self.shows_size()) {
                        let name = match size {
                            Size::Byte => "BYTE",
                            Size::Word => "WORD",
                            Size::Dword => "DWORD",
                        };
                        write!(f, "{name} ")?;
                    }
                    if self.segment.is_some() {
                        write!(f, "{}:", SEGMENT_NAMES[self.memory.segment as usize])?;
                    }
                    write!(f, "{}", self.memory)?;
                }
                Operand::Segment(register) => write!(f, "{}", SEGMENT_NAMES[register as usize])?,
                Operand::Control(register) => write!(f, "CR{register}")?,
                Operand::Debug(register) => write!(f, "DR{register}")?,
                Operand::Test(register) => write!(f, "TR{register}")?,
                Operand::Number(value, size) => {
                    write!(f, "{value:0digits$X}", digits = size.bytes() as usize * 2)?
                }
                Operand::Target(address) => write!(f, "{address:0digits$X}")?,
                Operand::Far(segment, offset) => write!(f, "{segment:04X}:{offset:0digits$X}")?,
            }
        }
        Ok(())
    }
}

/// Disassemble instruction after instruction, starting at `address`, as 16-bit or 32-bit code. The
/// iterator never ends; use `take` or `take_while`.
pub fn disassemble(
    address: u32,
    code: Size,
    peek: impl Fn(u32) -> u8,
) -> impl Iterator<Item = Instruction> {
    let mut next = address;
    core::iter::repeat_with(move || {
        let line = Instruction::read(next, code, &peek);
        next = line.next_address();
        line
    })
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::string::{String, ToString};
    use std::vec::Vec;

    fn text(bytes: &[u8]) -> String {
        let peek = |offset| bytes.get(offset as usize - 0x100).copied().unwrap_or(0);
        Instruction::read(0x100, Size::Word, peek).to_string()
    }

    #[test]
    fn every_kind_of_operand_reads_as_assembly() {
        let cases: &[(&[u8], &str)] = &[
            (&[0x40], "INC AX"),
            (&[0x66, 0x40], "INC EAX"),
            (&[0x88, 0xE0], "MOV AL,AH"),
            (&[0xB8, 0x34, 0x12], "MOV AX,1234"),
            (&[0x66, 0xB8, 0x78, 0x56, 0x34, 0x12], "MOV EAX,12345678"),
            (&[0x8B, 0x47, 0x02], "MOV AX,[BX+0002]"),
            (&[0x8B, 0x46, 0xFC], "MOV AX,[BP-0004]"),
            (&[0x26, 0x8A, 0x04], "MOV AL,ES:[SI]"),
            (&[0xA1, 0x80, 0x00], "MOV AX,[0080]"),
            (&[0xC6, 0x06, 0x00, 0x02, 0x05], "MOV BYTE [0200],05"),
            (&[0x83, 0xC4, 0xF8], "ADD SP,FFF8"),
            (&[0xD3, 0x20], "SHL WORD [BX+SI],CL"),
            (
                &[0x67, 0x8B, 0x44, 0x8B, 0x10],
                "MOV AX,[EBX+ECX*4+00000010]",
            ),
            (&[0x67, 0x8B, 0x04, 0x65, 0, 0, 0, 0], "MOV AX,[00000000]"),
            (&[0x0F, 0xB6, 0x07], "MOVZX AX,BYTE [BX]"),
            (&[0x8E, 0xD8], "MOV DS,AX"),
            (&[0x0F, 0x20, 0xC0], "MOV EAX,CR0"),
            (&[0x74, 0xFE], "JE 0100"),
            (&[0xE8, 0x00, 0x01], "CALL 0203"),
            (&[0x9A, 0x34, 0x12, 0x78, 0x56], "CALL FAR 5678:1234"),
            (&[0xFF, 0x1E, 0x10, 0x00], "CALL FAR [0010]"),
            (&[0xCD, 0x21], "INT 21"),
            (&[0xF3, 0xA4], "REP MOVSB"),
            (&[0xF3, 0x26, 0xA5], "REP ES: MOVSW"),
            (&[0xF2, 0xAE], "REPNE SCASB"),
            (&[0x66, 0x99], "CDQ"),
            (&[0xD9, 0x06, 0x00, 0x02], "ESC WORD [0200]"),
        ];
        for (bytes, expected) in cases {
            assert_eq!(&text(bytes), expected);
        }
    }

    #[test]
    fn bytes_that_are_no_instruction_are_data() {
        for bytes in [&[0x0F, 0xFF][..], &[0x8E, 0xC8], &[0x8D, 0xC0], &[0x66; 20]] {
            let line = Instruction::read(0, Size::Word, |offset| bytes[offset as usize]);
            assert!(line.is_invalid(), "{line}");
            assert_eq!(line.length, 1);
            assert_eq!(line.to_string(), std::format!("DB {:02X}", bytes[0]));
        }
    }

    #[test]
    fn a_listing_walks_from_one_instruction_to_the_next() {
        let program = [0xB4, 0x09, 0xCD, 0x21, 0xC3];
        let lines: Vec<_> =
            disassemble(0x100, Size::Word, |offset| program[offset as usize - 0x100])
                .take(3)
                .map(|line| (line.address, line.to_string()))
                .collect();
        let expected = [(0x100, "MOV AH,09"), (0x102, "INT 21"), (0x104, "RET")];
        assert_eq!(
            lines,
            expected.map(|(address, text)| (address, text.to_string()))
        );
    }
}
