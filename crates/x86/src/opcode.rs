//! What every opcode means. The processor and the disassembler both read this
//! table, so they cannot disagree.

/// The eight general registers, as 16-bit names in the order instructions number them.
/// The 32-bit ones put an E in front.
pub const REGISTER_NAMES: [&str; 8] = ["AX", "CX", "DX", "BX", "SP", "BP", "SI", "DI"];

/// The six segment registers, in the order instructions number them.
pub const SEGMENT_NAMES: [&str; 6] = ["ES", "CS", "SS", "DS", "FS", "GS"];

/// How many bytes an operand has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Width {
    /// One.
    Byte,
    /// Two, always.
    Word,
    /// Two or four. It depends on the code segment, and a prefix asks for the other.
    Full,
}

/// Where an instruction says that an operand is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Place {
    /// There is none.
    None,
    /// A register or a place in memory. The byte after the opcode says which.
    Either(Width),
    /// A place in memory only. The same instruction with a register is invalid.
    Memory(Width),
    /// Four or six bytes in memory: an offset, then a segment.
    FarMemory,
    /// A register. Three bits of the byte after the opcode say which.
    Register(Width),
    /// A register. The opcode's last three bits say which.
    InOpcode(Width),
    /// Always this register.
    Fixed(u8, Width),
    /// A segment register. The byte after the opcode says which.
    Segment,
    /// Always this segment register.
    FixedSegment(u8),
    /// One of the registers that control the processor: CR0 to CR3.
    Control,
    /// One of the registers for breakpoints: DR0 to DR7.
    Debug,
    /// One of the two registers for testing the chip: TR6 and TR7.
    Test,
    /// The value follows the instruction.
    Immediate(Width),
    /// One byte follows the instruction, and is widened with its sign.
    SignedByte,
    /// Always this number.
    Number(u8),
    /// The address in memory follows the instruction.
    Address(Width),
    /// How far to jump follows the instruction.
    Distance(Width),
    /// An offset and a segment follow the instruction.
    FarAddress,
}

/// What a conditional instruction waits for. Each has an opposite right beside it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Condition {
    /// The result didn't fit, as a number with a sign.
    Overflow,
    /// It did fit.
    NoOverflow,
    /// Below, without signs. Also: there was a carry.
    Below,
    /// Above or equal, without signs.
    AboveOrEqual,
    /// Equal, or zero.
    Equal,
    /// Not equal, or not zero.
    NotEqual,
    /// Below or equal, without signs.
    BelowOrEqual,
    /// Above, without signs.
    Above,
    /// Negative.
    Sign,
    /// Not negative.
    NoSign,
    /// The low byte has an even number of ones.
    Parity,
    /// It has an odd number.
    NoParity,
    /// Less, with signs.
    Less,
    /// Greater or equal, with signs.
    GreaterOrEqual,
    /// Less or equal, with signs.
    LessOrEqual,
    /// Greater, with signs.
    Greater,
}

impl Condition {
    /// All sixteen, in the order opcodes number them.
    pub const ALL: [Condition; 16] = [
        Condition::Overflow,
        Condition::NoOverflow,
        Condition::Below,
        Condition::AboveOrEqual,
        Condition::Equal,
        Condition::NotEqual,
        Condition::BelowOrEqual,
        Condition::Above,
        Condition::Sign,
        Condition::NoSign,
        Condition::Parity,
        Condition::NoParity,
        Condition::Less,
        Condition::GreaterOrEqual,
        Condition::LessOrEqual,
        Condition::Greater,
    ];

    const JUMPS: [&'static str; 16] = [
        "JO", "JNO", "JB", "JAE", "JE", "JNE", "JBE", "JA", "JS", "JNS", "JP", "JNP", "JL", "JGE",
        "JLE", "JG",
    ];
    const SETS: [&'static str; 16] = [
        "SETO", "SETNO", "SETB", "SETAE", "SETE", "SETNE", "SETBE", "SETA", "SETS", "SETNS",
        "SETP", "SETNP", "SETL", "SETGE", "SETLE", "SETG",
    ];
}

macro_rules! mnemonics {
    ($($(#[$meta:meta])* $name:ident $text:literal),+ $(,)?) => {
        /// What an instruction does.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum Mnemonic {
            /// Not an instruction.
            Invalid,
            /// Jump if a condition holds.
            JumpIf(Condition),
            /// Set a byte to 1 if a condition holds, and to 0 if not.
            SetIf(Condition),
            $($(#[$meta])* $name),+
        }

        impl Mnemonic {
            /// The name as written in assembly, such as `"MOV"`. Some instructions have
            /// another name for 32 bits, which [`Instruction`](crate::Instruction) knows.
            pub const fn name(self) -> &'static str {
                match self {
                    Mnemonic::Invalid => "DB",
                    Mnemonic::JumpIf(condition) => Condition::JUMPS[condition as usize],
                    Mnemonic::SetIf(condition) => Condition::SETS[condition as usize],
                    $(Mnemonic::$name => $text),+
                }
            }
        }
    };
}

mnemonics! {
    /// Fix AL after adding two digits, one in each byte.
    AdjustAfterAdd "AAA",
    /// Turn two digits in AH and AL into a number, before dividing it.
    AdjustBeforeDivide "AAD",
    /// Split AL into two digits, after multiplying.
    AdjustAfterMultiply "AAM",
    /// Fix AL after subtracting two digits, one in each byte.
    AdjustAfterSubtract "AAS",
    /// Add, with the last carry.
    AddCarry "ADC",
    /// Add.
    Add "ADD",
    /// Keep the bits that both have.
    And "AND",
    /// Lower the ring that a selector asks for to that of another, so that an inner ring
    /// doesn't use for its caller what the caller may not.
    AdjustRing "ARPL",
    /// Interrupt 5 if a number is outside two limits.
    Bound "BOUND",
    /// Find the lowest bit that is 1.
    LowestBit "BSF",
    /// Find the highest bit that is 1.
    HighestBit "BSR",
    /// Copy one bit to CF.
    BitTest "BT",
    /// Copy one bit to CF, and flip it.
    BitFlip "BTC",
    /// Copy one bit to CF, and clear it.
    BitClear "BTR",
    /// Copy one bit to CF, and set it.
    BitSet "BTS",
    /// Call a routine in this segment.
    Call "CALL",
    /// Call a routine in any segment.
    CallFar "CALL FAR",
    /// Widen AL into AX, with its sign. With 32 bits, AX into EAX.
    WidenAx "CBW",
    /// Clear CF.
    ClearCarry "CLC",
    /// Clear DF, so that string instructions work upwards.
    ClearDown "CLD",
    /// Stop chips from interrupting.
    ClearInterrupts "CLI",
    /// Clear the note that another task ran.
    ClearTaskSwitched "CLTS",
    /// Flip CF.
    FlipCarry "CMC",
    /// Subtract, and keep only the flags.
    Compare "CMP",
    /// Compare the memory at SI and DI, and move both on.
    CompareString "CMPS",
    /// Copy AX's sign to all of DX. With 32 bits, EAX's to EDX.
    WidenDx "CWD",
    /// Fix AL after adding two pairs of digits.
    DecimalAfterAdd "DAA",
    /// Fix AL after subtracting two pairs of digits.
    DecimalAfterSubtract "DAS",
    /// Subtract one, and leave CF alone.
    Decrement "DEC",
    /// Divide, without signs.
    Divide "DIV",
    /// Make room on the stack for a routine's variables.
    Enter "ENTER",
    /// For the 387, which does fractions.
    Coprocessor "ESC",
    /// Wait for an interrupt.
    Halt "HLT",
    /// Divide, with signs.
    DivideSigned "IDIV",
    /// Multiply, with signs.
    MultiplySigned "IMUL",
    /// Read a port.
    Input "IN",
    /// Add one, and leave CF alone.
    Increment "INC",
    /// Read a port into the memory at DI, and move DI on.
    InputString "INS",
    /// Call an interrupt's routine, as programs ask DOS for something.
    Interrupt "INT",
    /// Interrupt 1.
    InterruptOne "INT1",
    /// Interrupt 3, in one byte, which debuggers put where they want to stop.
    InterruptThree "INT3",
    /// Interrupt 4 if OF is set.
    InterruptOverflow "INTO",
    /// Return from an interrupt.
    ReturnInterrupt "IRET",
    /// Jump if CX is zero.
    JumpIfCxZero "JCXZ",
    /// Jump in this segment.
    Jump "JMP",
    /// Jump to any segment.
    JumpFar "JMP FAR",
    /// Copy flags to AH.
    LoadFlags "LAHF",
    /// Look up who may use a segment.
    LoadRights "LAR",
    /// Load DS and a register from memory.
    LoadDs "LDS",
    /// Work out an address, without reading it.
    LoadAddress "LEA",
    /// Undo `ENTER`.
    Leave "LEAVE",
    /// Load ES and a register from memory.
    LoadEs "LES",
    /// Load FS and a register from memory.
    LoadFs "LFS",
    /// Load the place of the table of segments.
    LoadSegmentTable "LGDT",
    /// Load GS and a register from memory.
    LoadGs "LGS",
    /// Load the place of the table of interrupts.
    LoadInterruptTable "LIDT",
    /// Load the selector of the program's own table of segments.
    LoadLocalTable "LLDT",
    /// Load the low half of CR0.
    LoadStatus "LMSW",
    /// Read the memory at SI into AX, and move SI on.
    LoadString "LODS",
    /// Subtract one from CX, and jump unless it is zero.
    Loop "LOOP",
    /// Subtract one from CX, and jump unless it is zero or the last result wasn't.
    LoopWhileEqual "LOOPE",
    /// Subtract one from CX, and jump unless it or the last result is zero.
    LoopWhileNotEqual "LOOPNE",
    /// Look up how large a segment is.
    LoadLimit "LSL",
    /// Load SS and a register from memory.
    LoadSs "LSS",
    /// Load the selector of the current task.
    LoadTask "LTR",
    /// Copy.
    Move "MOV",
    /// Copy the memory at SI to DI, and move both on.
    MoveString "MOVS",
    /// Copy, and widen with the sign.
    MoveSigned "MOVSX",
    /// Copy, and widen with zeros.
    MoveUnsigned "MOVZX",
    /// Multiply, without signs.
    Multiply "MUL",
    /// Subtract from zero.
    Negate "NEG",
    /// Do nothing.
    Nothing "NOP",
    /// Flip every bit.
    Not "NOT",
    /// Keep the bits that either has.
    Or "OR",
    /// Write a port.
    Output "OUT",
    /// Write the memory at SI to a port, and move SI on.
    OutputString "OUTS",
    /// Take from the stack.
    Pop "POP",
    /// Take all eight registers from the stack.
    PopAll "POPA",
    /// Take the flags from the stack.
    PopFlags "POPF",
    /// Put on the stack.
    Push "PUSH",
    /// Put all eight registers on the stack.
    PushAll "PUSHA",
    /// Put the flags on the stack.
    PushFlags "PUSHF",
    /// Rotate left, through CF.
    RotateCarryLeft "RCL",
    /// Rotate right, through CF.
    RotateCarryRight "RCR",
    /// Return from `CALL`.
    Return "RET",
    /// Return from `CALL FAR`.
    ReturnFar "RETF",
    /// Rotate left.
    RotateLeft "ROL",
    /// Rotate right.
    RotateRight "ROR",
    /// Copy AH to flags.
    StoreFlags "SAHF",
    /// Set all of AL to CF. Intel never documented it.
    SetAlCarry "SALC",
    /// Shift right, and keep the sign.
    ShiftRightSigned "SAR",
    /// Subtract, with the last borrow.
    SubtractBorrow "SBB",
    /// Compare AX with the memory at DI, and move DI on.
    ScanString "SCAS",
    /// Store the place of the table of segments.
    StoreSegmentTable "SGDT",
    /// Shift left.
    ShiftLeft "SHL",
    /// Shift left, filling up from another register.
    ShiftLeftDouble "SHLD",
    /// Shift right.
    ShiftRight "SHR",
    /// Shift right, filling up from another register.
    ShiftRightDouble "SHRD",
    /// Store the place of the table of interrupts.
    StoreInterruptTable "SIDT",
    /// Store the selector of the program's own table of segments.
    StoreLocalTable "SLDT",
    /// Store the low half of CR0.
    StoreStatus "SMSW",
    /// Set CF.
    SetCarry "STC",
    /// Set DF, so that string instructions work downwards.
    SetDown "STD",
    /// Let chips interrupt, from the next instruction on.
    SetInterrupts "STI",
    /// Write AX to the memory at DI, and move DI on.
    StoreString "STOS",
    /// Store the selector of the current task.
    StoreTask "STR",
    /// Subtract.
    Subtract "SUB",
    /// AND, and keep only the flags.
    Test "TEST",
    /// Find out whether a segment can be read.
    CheckReadable "VERR",
    /// Find out whether a segment can be written.
    CheckWritable "VERW",
    /// Wait for the 387.
    Wait "WAIT",
    /// Swap.
    Exchange "XCHG",
    /// Look AL up in a table at BX.
    Translate "XLAT",
    /// Keep the bits that only one has.
    Xor "XOR",
}

/// What one opcode means.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Entry {
    /// What it does.
    pub mnemonic: Mnemonic,
    /// Where its operands are, the one that changes first.
    pub places: [Place; 3],
    /// It works on single bytes. For instructions that have no operands to say so.
    pub bytes: bool,
}

impl Entry {
    /// What an opcode means. Those that start with `0F` are 100 to 1FF here. For some, three
    /// bits of the next byte are needed too, as `extension`.
    ///
    /// ```
    /// use emu6502_x86::{Entry, Mnemonic};
    ///
    /// assert_eq!(Entry::find(0x90, 0).mnemonic, Mnemonic::Nothing);
    /// assert_eq!(Entry::find(0xF7, 6).mnemonic, Mnemonic::Divide);
    /// ```
    #[inline(always)]
    pub fn find(opcode: u16, extension: u8) -> &'static Entry {
        match &TABLE[opcode as usize & 0x1FF] {
            Row::One(entry) => entry,
            Row::Group(entries) => &entries[extension as usize & 7],
        }
    }

    /// Whether a byte follows the opcode that says which operands to use.
    #[inline(always)]
    pub(crate) fn has_operand_byte(opcode: u16) -> bool {
        HAS_OPERAND_BYTE[opcode as usize & 0x1FF]
    }
}

#[derive(Clone, Copy)]
enum Row {
    One(Entry),
    /// One entry for each value of three bits in the next byte.
    Group([Entry; 8]),
}

static TABLE: [Row; 0x200] = table();
static HAS_OPERAND_BYTE: [bool; 0x200] = has_operand_byte();

const fn entry(mnemonic: Mnemonic, places: [Place; 3]) -> Entry {
    Entry {
        mnemonic,
        places,
        bytes: false,
    }
}

const INVALID: Entry = entry(Mnemonic::Invalid, [Place::None; 3]);

/// The whole table. The short names are close to those in Intel's manuals: `EB` is a
/// register or memory of one byte, and `EV` one of two or four.
const fn table() -> [Row; 0x200] {
    use Mnemonic::*;
    use Place::{
        Address, Control, Debug, Distance, Either, FarAddress, FarMemory, Fixed, FixedSegment,
        Immediate, InOpcode, Memory, Number, Register, Segment, SignedByte,
    };
    use Width::{Byte, Full, Word};
    const NONE: Place = Place::None;
    const EB: Place = Either(Byte);
    const EW: Place = Either(Word);
    const EV: Place = Either(Full);
    const GB: Place = Register(Byte);
    const GV: Place = Register(Full);
    const IB: Place = Immediate(Byte);
    const IW: Place = Immediate(Word);
    const IV: Place = Immediate(Full);
    const AL: Place = Fixed(0, Byte);
    const AX: Place = Fixed(0, Full);
    const CL: Place = Fixed(1, Byte);
    const DX: Place = Fixed(2, Word);

    const fn none(mnemonic: Mnemonic) -> Row {
        Row::One(entry(mnemonic, [Place::None; 3]))
    }
    const fn bytes(mnemonic: Mnemonic) -> Row {
        let mut entry = entry(mnemonic, [Place::None; 3]);
        entry.bytes = true;
        Row::One(entry)
    }
    const fn one(mnemonic: Mnemonic, place: Place) -> Row {
        Row::One(entry(mnemonic, [place, Place::None, Place::None]))
    }
    const fn two(mnemonic: Mnemonic, to: Place, from: Place) -> Row {
        Row::One(entry(mnemonic, [to, from, Place::None]))
    }
    const fn three(mnemonic: Mnemonic, places: [Place; 3]) -> Row {
        Row::One(entry(mnemonic, places))
    }
    const fn group(mnemonics: [Mnemonic; 8], to: Place, from: Place) -> Row {
        let mut entries = [INVALID; 8];
        let mut index = 0;
        while index < 8 {
            if !matches!(mnemonics[index], Mnemonic::Invalid) {
                entries[index] = entry(mnemonics[index], [to, from, Place::None]);
            }
            index += 1;
        }
        Row::Group(entries)
    }
    const fn only_first(mnemonic: Mnemonic, to: Place, from: Place) -> Row {
        let mut entries = [INVALID; 8];
        entries[0] = entry(mnemonic, [to, from, Place::None]);
        Row::Group(entries)
    }

    const SUMS: [Mnemonic; 8] = [
        Add,
        Or,
        AddCarry,
        SubtractBorrow,
        And,
        Subtract,
        Xor,
        Compare,
    ];
    const SHIFTS: [Mnemonic; 8] = [
        RotateLeft,
        RotateRight,
        RotateCarryLeft,
        RotateCarryRight,
        ShiftLeft,
        ShiftRight,
        ShiftLeft,
        ShiftRightSigned,
    ];
    const BITS: [Mnemonic; 8] = [
        Invalid, Invalid, Invalid, Invalid, BitTest, BitSet, BitClear, BitFlip,
    ];

    let mut t = [Row::One(INVALID); 0x200];
    let mut n = 0;
    while n < 8 {
        let base = n * 8;
        t[base] = two(SUMS[n], EB, GB);
        t[base + 1] = two(SUMS[n], EV, GV);
        t[base + 2] = two(SUMS[n], GB, EB);
        t[base + 3] = two(SUMS[n], GV, EV);
        t[base + 4] = two(SUMS[n], AL, IB);
        t[base + 5] = two(SUMS[n], AX, IV);

        t[0x40 + n] = one(Increment, InOpcode(Full));
        t[0x48 + n] = one(Decrement, InOpcode(Full));
        t[0x50 + n] = one(Push, InOpcode(Full));
        t[0x58 + n] = one(Pop, InOpcode(Full));
        t[0x90 + n] = two(Exchange, InOpcode(Full), AX);
        t[0xB0 + n] = two(Move, InOpcode(Byte), IB);
        t[0xB8 + n] = two(Move, InOpcode(Full), IV);
        t[0xD8 + n] = one(Coprocessor, EV);
        n += 1;
    }
    n = 0;
    while n < 4 {
        t[n * 8 + 0x06] = one(Push, FixedSegment(n as u8));
        t[n * 8 + 0x07] = one(Pop, FixedSegment(n as u8));
        n += 1;
    }
    n = 0;
    while n < 16 {
        t[0x70 + n] = one(JumpIf(Condition::ALL[n]), Distance(Byte));
        t[0x180 + n] = one(JumpIf(Condition::ALL[n]), Distance(Full));
        t[0x190 + n] = one(SetIf(Condition::ALL[n]), EB);
        n += 1;
    }
    // 0F starts the second half of the table, and there is no way to load CS alone.
    t[0x0F] = none(Invalid);
    t[0x27] = none(DecimalAfterAdd);
    t[0x2F] = none(DecimalAfterSubtract);
    t[0x37] = none(AdjustAfterAdd);
    t[0x3F] = none(AdjustAfterSubtract);

    t[0x60] = none(PushAll);
    t[0x61] = none(PopAll);
    t[0x62] = two(Bound, GV, Memory(Full));
    t[0x63] = two(AdjustRing, EW, Register(Word));
    t[0x68] = one(Push, IV);
    t[0x69] = three(MultiplySigned, [GV, EV, IV]);
    t[0x6A] = one(Push, SignedByte);
    t[0x6B] = three(MultiplySigned, [GV, EV, SignedByte]);
    t[0x6C] = bytes(InputString);
    t[0x6D] = none(InputString);
    t[0x6E] = bytes(OutputString);
    t[0x6F] = none(OutputString);

    t[0x80] = group(SUMS, EB, IB);
    t[0x81] = group(SUMS, EV, IV);
    t[0x82] = group(SUMS, EB, IB);
    t[0x83] = group(SUMS, EV, SignedByte);
    t[0x84] = two(Test, EB, GB);
    t[0x85] = two(Test, EV, GV);
    t[0x86] = two(Exchange, EB, GB);
    t[0x87] = two(Exchange, EV, GV);
    t[0x88] = two(Move, EB, GB);
    t[0x89] = two(Move, EV, GV);
    t[0x8A] = two(Move, GB, EB);
    t[0x8B] = two(Move, GV, EV);
    t[0x8C] = two(Move, EV, Segment);
    t[0x8D] = two(LoadAddress, GV, Memory(Full));
    t[0x8E] = two(Move, Segment, EW);
    t[0x8F] = only_first(Pop, EV, NONE);

    t[0x90] = none(Nothing);
    t[0x98] = none(WidenAx);
    t[0x99] = none(WidenDx);
    t[0x9A] = one(CallFar, FarAddress);
    t[0x9B] = none(Wait);
    t[0x9C] = none(PushFlags);
    t[0x9D] = none(PopFlags);
    t[0x9E] = none(StoreFlags);
    t[0x9F] = none(LoadFlags);

    t[0xA0] = two(Move, AL, Address(Byte));
    t[0xA1] = two(Move, AX, Address(Full));
    t[0xA2] = two(Move, Address(Byte), AL);
    t[0xA3] = two(Move, Address(Full), AX);
    t[0xA4] = bytes(MoveString);
    t[0xA5] = none(MoveString);
    t[0xA6] = bytes(CompareString);
    t[0xA7] = none(CompareString);
    t[0xA8] = two(Test, AL, IB);
    t[0xA9] = two(Test, AX, IV);
    t[0xAA] = bytes(StoreString);
    t[0xAB] = none(StoreString);
    t[0xAC] = bytes(LoadString);
    t[0xAD] = none(LoadString);
    t[0xAE] = bytes(ScanString);
    t[0xAF] = none(ScanString);

    t[0xC0] = group(SHIFTS, EB, IB);
    t[0xC1] = group(SHIFTS, EV, IB);
    t[0xC2] = one(Return, IW);
    t[0xC3] = none(Return);
    t[0xC4] = two(LoadEs, GV, FarMemory);
    t[0xC5] = two(LoadDs, GV, FarMemory);
    t[0xC6] = only_first(Move, EB, IB);
    t[0xC7] = only_first(Move, EV, IV);
    t[0xC8] = two(Enter, IW, IB);
    t[0xC9] = none(Leave);
    t[0xCA] = one(ReturnFar, IW);
    t[0xCB] = none(ReturnFar);
    t[0xCC] = none(InterruptThree);
    t[0xCD] = one(Interrupt, IB);
    t[0xCE] = none(InterruptOverflow);
    t[0xCF] = none(ReturnInterrupt);

    t[0xD0] = group(SHIFTS, EB, Number(1));
    t[0xD1] = group(SHIFTS, EV, Number(1));
    t[0xD2] = group(SHIFTS, EB, CL);
    t[0xD3] = group(SHIFTS, EV, CL);
    t[0xD4] = one(AdjustAfterMultiply, IB);
    t[0xD5] = one(AdjustBeforeDivide, IB);
    t[0xD6] = none(SetAlCarry);
    t[0xD7] = none(Translate);

    t[0xE0] = one(LoopWhileNotEqual, Distance(Byte));
    t[0xE1] = one(LoopWhileEqual, Distance(Byte));
    t[0xE2] = one(Loop, Distance(Byte));
    t[0xE3] = one(JumpIfCxZero, Distance(Byte));
    t[0xE4] = two(Input, AL, IB);
    t[0xE5] = two(Input, AX, IB);
    t[0xE6] = two(Output, IB, AL);
    t[0xE7] = two(Output, IB, AX);
    t[0xE8] = one(Call, Distance(Full));
    t[0xE9] = one(Jump, Distance(Full));
    t[0xEA] = one(JumpFar, FarAddress);
    t[0xEB] = one(Jump, Distance(Byte));
    t[0xEC] = two(Input, AL, DX);
    t[0xED] = two(Input, AX, DX);
    t[0xEE] = two(Output, DX, AL);
    t[0xEF] = two(Output, DX, AX);

    t[0xF1] = none(InterruptOne);
    t[0xF4] = none(Halt);
    t[0xF5] = none(FlipCarry);
    t[0xF8] = none(ClearCarry);
    t[0xF9] = none(SetCarry);
    t[0xFA] = none(ClearInterrupts);
    t[0xFB] = none(SetInterrupts);
    t[0xFC] = none(ClearDown);
    t[0xFD] = none(SetDown);
    const fn unary(place: Place, immediate: Place) -> Row {
        let one = [place, Place::None, Place::None];
        let test = entry(Mnemonic::Test, [place, immediate, Place::None]);
        Row::Group([
            test,
            test,
            entry(Mnemonic::Not, one),
            entry(Mnemonic::Negate, one),
            entry(Mnemonic::Multiply, one),
            entry(Mnemonic::MultiplySigned, one),
            entry(Mnemonic::Divide, one),
            entry(Mnemonic::DivideSigned, one),
        ])
    }
    t[0xF6] = unary(EB, IB);
    t[0xF7] = unary(EV, IV);
    let mut counts = [INVALID; 8];
    counts[0] = entry(Increment, [EB, NONE, NONE]);
    counts[1] = entry(Decrement, [EB, NONE, NONE]);
    t[0xFE] = Row::Group(counts);
    t[0xFF] = Row::Group([
        entry(Increment, [EV, NONE, NONE]),
        entry(Decrement, [EV, NONE, NONE]),
        entry(Call, [EV, NONE, NONE]),
        entry(CallFar, [FarMemory, NONE, NONE]),
        entry(Jump, [EV, NONE, NONE]),
        entry(JumpFar, [FarMemory, NONE, NONE]),
        entry(Push, [EV, NONE, NONE]),
        INVALID,
    ]);

    // Those that start with 0F.
    t[0x100] = group(
        [
            StoreLocalTable,
            StoreTask,
            LoadLocalTable,
            LoadTask,
            CheckReadable,
            CheckWritable,
            Invalid,
            Invalid,
        ],
        EW,
        NONE,
    );
    let far = [FarMemory, NONE, NONE];
    t[0x101] = Row::Group([
        entry(StoreSegmentTable, far),
        entry(StoreInterruptTable, far),
        entry(LoadSegmentTable, far),
        entry(LoadInterruptTable, far),
        entry(StoreStatus, [EV, NONE, NONE]),
        INVALID,
        entry(LoadStatus, [EW, NONE, NONE]),
        INVALID,
    ]);
    t[0x102] = two(LoadRights, GV, EW);
    t[0x103] = two(LoadLimit, GV, EW);
    t[0x106] = none(ClearTaskSwitched);
    t[0x120] = two(Move, Either(Full), Control);
    t[0x121] = two(Move, Either(Full), Debug);
    t[0x122] = two(Move, Control, Either(Full));
    t[0x123] = two(Move, Debug, Either(Full));
    t[0x124] = two(Move, Either(Full), Place::Test);
    t[0x126] = two(Move, Place::Test, Either(Full));
    t[0x1A0] = one(Push, FixedSegment(4));
    t[0x1A1] = one(Pop, FixedSegment(4));
    t[0x1A3] = two(BitTest, EV, GV);
    t[0x1A4] = three(ShiftLeftDouble, [EV, GV, IB]);
    t[0x1A5] = three(ShiftLeftDouble, [EV, GV, CL]);
    t[0x1A8] = one(Push, FixedSegment(5));
    t[0x1A9] = one(Pop, FixedSegment(5));
    t[0x1AB] = two(BitSet, EV, GV);
    t[0x1AC] = three(ShiftRightDouble, [EV, GV, IB]);
    t[0x1AD] = three(ShiftRightDouble, [EV, GV, CL]);
    t[0x1AF] = two(MultiplySigned, GV, EV);
    t[0x1B2] = two(LoadSs, GV, FarMemory);
    t[0x1B3] = two(BitClear, EV, GV);
    t[0x1B4] = two(LoadFs, GV, FarMemory);
    t[0x1B5] = two(LoadGs, GV, FarMemory);
    t[0x1B6] = two(MoveUnsigned, GV, EB);
    t[0x1B7] = two(MoveUnsigned, GV, EW);
    t[0x1BA] = group(BITS, EV, IB);
    t[0x1BB] = two(BitFlip, EV, GV);
    t[0x1BC] = two(LowestBit, GV, EV);
    t[0x1BD] = two(HighestBit, GV, EV);
    t[0x1BE] = two(MoveSigned, GV, EB);
    t[0x1BF] = two(MoveSigned, GV, EW);
    t
}

const fn has_operand_byte() -> [bool; 0x200] {
    let table = table();
    let mut answer = [false; 0x200];
    let mut opcode = 0;
    while opcode < 0x200 {
        answer[opcode] = match &table[opcode] {
            Row::Group(_) => true,
            Row::One(entry) => {
                needs_operand_byte(entry.places[0]) || needs_operand_byte(entry.places[1])
            }
        };
        opcode += 1;
    }
    answer
}

const fn needs_operand_byte(place: Place) -> bool {
    matches!(
        place,
        Place::Either(_)
            | Place::Memory(_)
            | Place::FarMemory
            | Place::Register(_)
            | Place::Segment
            | Place::Control
            | Place::Debug
            | Place::Test
    )
}
