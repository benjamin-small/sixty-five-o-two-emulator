//! What each instruction does.

use crate::arithmetic::{add, decimal, logic, shift, shift_double, subtract};
use crate::bus::Bus;
use crate::cpu::*;
use crate::flags::Flags;
use crate::instruction::{Instruction, Operand, Repeat, Size};
use crate::opcode::{Condition, Mnemonic};
use crate::protected::Cause;

impl Cpu {
    /// Run an instruction. IP is already past it.
    ///
    /// If it fails, the caller puts the registers and flags back. So one that changes a
    /// segment register or memory does that last.
    #[inline(always)]
    pub(crate) fn execute<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        line: &Instruction,
    ) -> Result<Tick, Fault> {
        use Mnemonic::*;

        let [to, from, third] = line.operands;
        let size = line.size;
        match line.mnemonic {
            Move => {
                let value = self.get(bus, line, from)?;
                self.put(bus, line, to, value)?;
                self.holds_interrupts = to == Operand::Segment(SS);
            }
            Add | AddCarry | Subtract | SubtractBorrow | And | Or | Xor => {
                let (a, b) = (self.get(bus, line, to)?, self.get(bus, line, from)?);
                let (flags, size) = (&mut self.flags, to.size());
                let carry = flags.carry();
                let result = match line.mnemonic {
                    Add => add(flags, a, b, false, size),
                    AddCarry => add(flags, a, b, carry, size),
                    Subtract => subtract(flags, a, b, false, size),
                    SubtractBorrow => subtract(flags, a, b, carry, size),
                    And => logic(flags, a & b, size),
                    Or => logic(flags, a | b, size),
                    _ => logic(flags, a ^ b, size),
                };
                self.put(bus, line, to, result)?;
            }
            Compare => {
                let (a, b) = (self.get(bus, line, to)?, self.get(bus, line, from)?);
                subtract(&mut self.flags, a, b, false, to.size());
            }
            Test => {
                let (a, b) = (self.get(bus, line, to)?, self.get(bus, line, from)?);
                logic(&mut self.flags, a & b, to.size());
            }
            Increment | Decrement => {
                let value = self.get(bus, line, to)?;
                let carry = self.flags.carry();
                let result = if line.mnemonic == Increment {
                    add(&mut self.flags, value, 1, false, to.size())
                } else {
                    subtract(&mut self.flags, value, 1, false, to.size())
                };
                self.flags.set_carry(carry);
                self.put(bus, line, to, result)?;
            }
            Negate => {
                let value = self.get(bus, line, to)?;
                let result = subtract(&mut self.flags, 0, value, false, to.size());
                self.put(bus, line, to, result)?;
            }
            Not => {
                let value = self.get(bus, line, to)?;
                self.put(bus, line, to, !value & to.size().mask())?;
            }
            RotateLeft | RotateRight | RotateCarryLeft | RotateCarryRight | ShiftLeft
            | ShiftRight | ShiftRightSigned => {
                let (value, count) = (self.get(bus, line, to)?, self.get(bus, line, from)?);
                let result = shift(&mut self.flags, line.mnemonic, value, count, to.size());
                self.put(bus, line, to, result)?;
            }
            ShiftLeftDouble | ShiftRightDouble => {
                let value = self.get(bus, line, to)?;
                let filler = self.get(bus, line, from)?;
                let count = self.get(bus, line, third)?;
                let left = line.mnemonic == ShiftLeftDouble;
                let flags = &mut self.flags;
                let result = shift_double(flags, left, value, filler, count, size);
                self.put(bus, line, to, result)?;
            }

            JumpIf(condition) => {
                if self.holds(condition) {
                    self.jump(bus, line, to)?;
                }
            }
            SetIf(condition) => {
                let value = self.holds(condition) as u32;
                self.put(bus, line, to, value)?;
            }
            Jump => self.jump(bus, line, to)?,
            JumpFar => {
                let (segment, offset) = self.far(bus, line, to)?;
                return self.go_far(bus, segment, offset, None);
            }
            Call => {
                let back = self.ip;
                self.jump(bus, line, to)?;
                self.push(bus, back, size)?;
            }
            CallFar => {
                let (segment, offset) = self.far(bus, line, to)?;
                return self.go_far(bus, segment, offset, Some(size));
            }
            Return => {
                let target = self.pop(bus, size)?;
                self.check_target(target)?;
                self.ip = target;
                self.move_stack(arguments(to));
            }
            ReturnFar if self.is_protected() => {
                return self.return_far(bus, size, arguments(to), false);
            }
            ReturnFar => {
                let target = self.pop(bus, size)?;
                let segment = self.pop(bus, size)?;
                self.check_target(target)?;
                self.move_stack(arguments(to));
                self.jump_to(segment as u16, target);
            }
            Loop | LoopWhileEqual | LoopWhileNotEqual => {
                let left = self.register(CX, line.memory.size).wrapping_sub(1);
                self.set_register(CX, left, line.memory.size);
                let wanted = match line.mnemonic {
                    LoopWhileEqual => self.flags.zero(),
                    LoopWhileNotEqual => !self.flags.zero(),
                    _ => true,
                };
                if wanted && left & line.memory.size.mask() != 0 {
                    self.jump(bus, line, to)?;
                }
            }
            JumpIfCxZero => {
                if self.register(CX, line.memory.size) == 0 {
                    self.jump(bus, line, to)?;
                }
            }
            Interrupt => {
                let vector = self.get(bus, line, to)?;
                return self.call_interrupt(bus, vector as u8, Cause::Program);
            }
            InterruptOne => return self.call_interrupt(bus, 1, Cause::Program),
            InterruptThree => return self.call_interrupt(bus, 3, Cause::Program),
            InterruptOverflow => {
                if self.flags.overflow() {
                    return self.call_interrupt(bus, 4, Cause::Program);
                }
            }
            ReturnInterrupt if self.is_protected() => {
                return self.return_far(bus, size, 0, true);
            }
            ReturnInterrupt => {
                let target = self.pop(bus, size)?;
                let segment = self.pop(bus, size)?;
                let flags = self.pop(bus, size)?;
                self.check_target(target)?;
                self.load_flags(flags, size);
                self.jump_to(segment as u16, target);
            }

            Push => {
                let value = self.get(bus, line, to)?;
                match to {
                    // The top half of what a segment register leaves is not written.
                    Operand::Segment(_) if size == Size::Dword => {
                        let top = self.stack_at(4u32.wrapping_neg());
                        self.address(SS, top, 4, true)?;
                        self.write(bus, SS, top, value, Size::Word)?;
                        self.set_stack_pointer(top);
                    }
                    _ => self.push(bus, value, size)?,
                }
            }
            Pop => {
                // A segment register takes two bytes, and skips two more if asked for 32 bits.
                let value = if let Operand::Segment(_) = to {
                    let value = self.read(bus, SS, self.stack_at(0), Size::Word)?;
                    self.move_stack(size.bytes());
                    value
                } else {
                    self.pop(bus, size)?
                };
                self.put(bus, line, to, value)?;
                self.holds_interrupts = to == Operand::Segment(SS);
            }
            // The last register is written first, at the lowest address.
            PushAll => {
                let bytes = size.bytes();
                for place in 0..8 {
                    let offset = self.stack_at((place * bytes).wrapping_sub(8 * bytes));
                    let value = self.registers[7 - place as usize];
                    self.write(bus, SS, offset, value, size)?;
                }
                self.move_stack((8 * bytes).wrapping_neg());
            }
            PopAll => {
                for register in (0..8).rev() {
                    let value = self.pop(bus, size)?;
                    if register != SP {
                        self.set_register(register, value, size);
                    } else if size == Size::Dword {
                        // The part that the stack uses is skipped, but not what is above it.
                        let top = self.stack_at(0);
                        let old = core::mem::replace(&mut self.registers[SP as usize], value);
                        self.set_stack_pointer(old);
                        debug_assert_eq!(self.stack_at(0), top);
                    }
                }
            }
            PushFlags => self.push(bus, self.flags.to_bits() & 0xFFFC_FFFF, size)?,
            PopFlags => {
                let flags = self.pop(bus, size)?;
                self.load_flags(flags, size);
            }
            Enter => self.enter(bus, line)?,
            Leave => {
                self.set_stack_pointer(self.registers[BP as usize]);
                let bp = self.pop(bus, size)?;
                self.set_register(BP, bp, size);
            }

            LoadAddress => {
                let offset = self.offset(line);
                self.put(bus, line, to, offset)?;
            }
            LoadDs | LoadEs | LoadFs | LoadGs | LoadSs => {
                let (segment, offset) = self.far(bus, line, from)?;
                let register = match line.mnemonic {
                    LoadDs => DS,
                    LoadEs => ES,
                    LoadFs => FS,
                    LoadGs => GS,
                    _ => SS,
                };
                self.load_segment(bus, register as usize, segment)?;
                self.put(bus, line, to, offset)?;
            }
            Exchange => {
                let (a, b) = (self.get(bus, line, to)?, self.get(bus, line, from)?);
                self.put(bus, line, to, b)?;
                self.put(bus, line, from, a)?;
            }
            MoveUnsigned => {
                let value = self.get(bus, line, from)?;
                self.put(bus, line, to, value)?;
            }
            MoveSigned => {
                let value = from.size().signed(self.get(bus, line, from)?);
                self.put(bus, line, to, value as u32)?;
            }
            Translate => {
                let bx = self.register(BX, line.memory.size);
                let offset = bx.wrapping_add(self.al() as u32) & line.memory.size.mask();
                let value = self.read(bus, line.memory.segment, offset, Size::Byte)?;
                self.set_al(value as u8);
            }
            WidenAx => {
                let half = if size == Size::Word {
                    Size::Byte
                } else {
                    Size::Word
                };
                let value = half.signed(self.register(AX, half));
                self.set_register(AX, value as u32, size);
            }
            WidenDx => {
                let sign = size.signed(self.register(AX, size)) >> 31;
                self.set_register(DX, sign as u32, size);
            }

            Multiply => {
                let value = self.get(bus, line, to)?;
                let size = to.size();
                let product = value as u64 * self.register(AX, size) as u64;
                self.put_wide(product, size);
                let fits = product >> size.bits() == 0;
                self.flags.set_carry_overflow(!fits, !fits);
            }
            MultiplySigned => {
                let size = to.size();
                let (a, b) = match (from, third) {
                    (Operand::None, _) => (self.get(bus, line, to)?, self.register(AX, size)),
                    (_, Operand::None) => (self.get(bus, line, to)?, self.get(bus, line, from)?),
                    _ => (self.get(bus, line, from)?, self.get(bus, line, third)?),
                };
                let product = size.signed(a) as i64 * size.signed(b) as i64;
                if from == Operand::None {
                    self.put_wide(product as u64, size);
                } else {
                    self.put(bus, line, to, product as u32 & size.mask())?;
                }
                let fits = product == size.signed(product as u32) as i64;
                self.flags.set_carry_overflow(!fits, !fits);
            }
            Divide | DivideSigned => {
                let by = self.get(bus, line, to)?;
                self.divide(by, to.size(), line.mnemonic == DivideSigned)?;
            }
            DecimalAfterAdd | DecimalAfterSubtract => {
                let subtracted = line.mnemonic == DecimalAfterSubtract;
                let al = self.al();
                let al = decimal(&mut self.flags, al, subtracted);
                self.set_al(al);
            }
            AdjustAfterAdd | AdjustAfterSubtract => {
                let carry = self.al() & 15 > 9 || self.flags.half_carry();
                if carry && line.mnemonic == AdjustAfterAdd {
                    self.set_ax(self.ax().wrapping_add(0x106));
                } else if carry {
                    self.set_ax(self.ax().wrapping_sub(0x106));
                }
                self.set_al(self.al() & 15);
                self.flags.set_carry(carry);
                self.flags.set_half_carry(carry);
            }
            AdjustAfterMultiply => {
                let base = self.get(bus, line, to)? as u8;
                let al = self.al();
                self.set_ah(al.checked_div(base).ok_or(Fault::Divide)?);
                self.set_al(al % base);
                self.flags.set_result(self.al() as u32, 8);
            }
            AdjustBeforeDivide => {
                let base = self.get(bus, line, to)? as u8;
                let value = self.ah().wrapping_mul(base).wrapping_add(self.al());
                self.set_ax(value as u16);
                self.flags.set_result(value as u32, 8);
            }

            BitTest | BitSet | BitClear | BitFlip => self.bit(bus, line)?,
            LowestBit | HighestBit => {
                let value = self.get(bus, line, from)?;
                self.flags.set_zero(value == 0);
                if value != 0 {
                    let bit = if line.mnemonic == LowestBit {
                        value.trailing_zeros()
                    } else {
                        31 - value.leading_zeros()
                    };
                    self.put(bus, line, to, bit)?;
                }
            }
            Bound => {
                let value = size.signed(self.get(bus, line, to)?);
                let offset = self.offset(line);
                let segment = line.memory.segment;
                let low = self.read(bus, segment, offset, size)?;
                let above = self.after(line, offset, size.bytes());
                let high = self.read(bus, segment, above, size)?;
                if value < size.signed(low) || value > size.signed(high) {
                    return Err(Fault::Bound);
                }
            }

            MoveString | CompareString | StoreString | LoadString | ScanString | InputString
            | OutputString => return self.string(bus, line),

            Input => {
                let port = self.get(bus, line, from)? as u16;
                self.check_ports(bus, port, to.size())?;
                let value = self.input(bus, port, to.size());
                self.put(bus, line, to, value)?;
            }
            Output => {
                let port = self.get(bus, line, to)? as u16;
                let value = self.get(bus, line, from)?;
                self.check_ports(bus, port, from.size())?;
                output(bus, port, value, from.size());
            }

            LoadFlags => self.set_ah(self.flags.to_bits() as u8),
            StoreFlags => {
                let bits = self.flags.to_bits() & !0xFF | self.ah() as u32;
                self.flags = Flags::from_bits(bits);
            }
            ClearCarry => self.flags.set_carry(false),
            SetCarry => self.flags.set_carry(true),
            FlipCarry => self.flags.set_carry(!self.flags.carry()),
            ClearDown => self.flags.set(Flags::DOWN, false),
            SetDown => self.flags.set(Flags::DOWN, true),
            ClearInterrupts => {
                self.check_interrupt_flag()?;
                self.flags.set(Flags::INTERRUPTS, false);
            }
            SetInterrupts => {
                self.check_interrupt_flag()?;
                self.holds_interrupts = !self.flags.has(Flags::INTERRUPTS);
                self.flags.set(Flags::INTERRUPTS, true);
            }
            SetAlCarry => self.set_al(if self.flags.carry() { 0xFF } else { 0 }),

            StoreSegmentTable | StoreInterruptTable => {
                let table = if line.mnemonic == StoreSegmentTable {
                    self.segment_table
                } else {
                    self.interrupt_table
                };
                let (segment, offset) = (line.memory.segment, self.offset(line));
                self.address(segment, offset, 6, true)?;
                self.write(bus, segment, offset, table.limit as u32, Size::Word)?;
                let after = self.after(line, offset, 2);
                self.write(bus, segment, after, table.base, Size::Dword)?;
            }
            LoadSegmentTable | LoadInterruptTable => {
                self.check_ring_0()?;
                let (segment, offset) = (line.memory.segment, self.offset(line));
                let limit = self.read(bus, segment, offset, Size::Word)? as u16;
                let after = self.after(line, offset, 2);
                let mut base = self.read(bus, segment, after, Size::Dword)?;
                if size == Size::Word {
                    base &= 0xFF_FFFF;
                }
                let table = Table { base, limit };
                if line.mnemonic == LoadSegmentTable {
                    self.segment_table = table;
                } else {
                    self.interrupt_table = table;
                }
            }
            StoreStatus => self.put(bus, line, to, self.control[0] & to.size().mask())?,
            LoadStatus => {
                self.check_ring_0()?;
                // It can enter protected mode, but not leave it.
                let low = self.get(bus, line, to)? & 0xF;
                self.set_cr0(self.control[0] & !0xE | low)?;
            }
            ClearTaskSwitched => {
                self.check_ring_0()?;
                self.control[0] &= !(1 << 3);
            }
            StoreLocalTable | StoreTask | LoadLocalTable | LoadTask | CheckReadable
            | CheckWritable | LoadRights | LoadLimit | AdjustRing => {
                self.execute_protected(bus, line)?;
            }

            Halt => {
                self.check_ring_0()?;
                self.halted = true;
                return Ok(Tick::Halted);
            }
            // There is no 387. One that is missing ignores what it is told, and that
            // is how programs find out.
            Coprocessor if self.control[0] & EMULATED != 0 => return Err(Fault::NoCoprocessor),
            Coprocessor | Wait | Nothing => {}
            Invalid => return Err(Fault::InvalidOpcode),
        }
        Ok(Tick::Done)
    }

    /// The offset of the place in memory that an instruction names.
    #[inline(always)]
    fn offset(&self, line: &Instruction) -> u32 {
        let memory = &line.memory;
        let register = |register: Option<u8>| match register {
            Some(register) => self.registers[register as usize & 7],
            None => 0,
        };
        register(memory.base)
            .wrapping_add(register(memory.index) << memory.doublings)
            .wrapping_add(memory.displacement)
            & memory.size.mask()
    }

    /// The offset of a value's second part, some bytes after the first. A real chip starts again
    /// at 0 after the last offset that the address size has, even if the segment goes on.
    fn after(&self, line: &Instruction, offset: u32, bytes: u32) -> u32 {
        offset.wrapping_add(bytes) & line.memory.size.mask()
    }

    #[inline(always)]
    pub(crate) fn get<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        line: &Instruction,
        operand: Operand,
    ) -> Result<u32, Fault> {
        Ok(match operand {
            Operand::Register(register, size) => self.register(register, size),
            Operand::Memory(size) => {
                self.read(bus, line.memory.segment, self.offset(line), size)?
            }
            Operand::Number(value, _) => value,
            Operand::Segment(register) => self.segments[register as usize].selector as u32,
            Operand::Control(_) | Operand::Debug(_) | Operand::Test(_) => {
                self.check_ring_0()?;
                match operand {
                    Operand::Control(register) => self.control[register as usize & 3],
                    Operand::Debug(register) => self.debug[register as usize],
                    Operand::Test(register) => self.test[register as usize & 1],
                    _ => 0,
                }
            }
            Operand::Target(target) => target,
            Operand::Far(..) | Operand::FarMemory | Operand::None => 0,
        })
    }

    #[inline(always)]
    pub(crate) fn put<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        line: &Instruction,
        operand: Operand,
        value: u32,
    ) -> Result<(), Fault> {
        match operand {
            Operand::Register(register, size) => self.set_register(register, value, size),
            Operand::Memory(size) => {
                self.write(bus, line.memory.segment, self.offset(line), value, size)?
            }
            Operand::Segment(register) => {
                self.load_segment(bus, register as usize, value as u16)?
            }
            Operand::Control(_) | Operand::Debug(_) | Operand::Test(_) => {
                self.check_ring_0()?;
                match operand {
                    Operand::Control(0) => self.set_cr0(value)?,
                    Operand::Control(3) => {
                        self.control[3] = value;
                        self.forget_pages();
                    }
                    Operand::Control(register) => self.control[register as usize & 3] = value,
                    Operand::Debug(register) => self.debug[register as usize] = value,
                    Operand::Test(register) => self.test[register as usize & 1] = value,
                    _ => {}
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Read a segment and an offset, from the instruction or from memory.
    fn far<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        line: &Instruction,
        operand: Operand,
    ) -> Result<(u16, u32), Fault> {
        if let Operand::Far(segment, offset) = operand {
            return Ok((segment, offset));
        }
        let at = self.offset(line);
        let offset = self.read(bus, line.memory.segment, at, line.size)?;
        let after = self.after(line, at, line.size.bytes());
        let segment = self.read(bus, line.memory.segment, after, Size::Word)?;
        Ok((segment as u16, offset))
    }

    /// A jump past the end of the code segment fails before it happens.
    #[inline(always)]
    pub(crate) fn check_target(&self, offset: u32) -> Result<(), Fault> {
        if offset > self.segments[CS as usize].limit {
            return Err(Fault::General(0));
        }
        Ok(())
    }

    #[inline(always)]
    fn jump<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        line: &Instruction,
        to: Operand,
    ) -> Result<(), Fault> {
        let target = self.get(bus, line, to)?;
        self.check_target(target)?;
        self.ip = target;
        Ok(())
    }

    /// Change the flags, but for those that the program's ring may not.
    pub(crate) fn load_flags(&mut self, bits: u32, size: Size) {
        let mut kept = Flags::VIRTUAL;
        if size == Size::Word {
            kept |= 0xFFFF_0000;
        }
        if self.ring() > 0 {
            kept |= 0x3000;
        }
        if !self.may_use_ports() {
            kept |= Flags::INTERRUPTS;
        }
        self.flags = Flags::from_bits(self.flags.to_bits() & kept | bits & !kept);
    }

    #[inline(always)]
    fn holds(&self, condition: Condition) -> bool {
        let flags = self.flags;
        match condition {
            Condition::Overflow => flags.overflow(),
            Condition::NoOverflow => !flags.overflow(),
            Condition::Below => flags.carry(),
            Condition::AboveOrEqual => !flags.carry(),
            Condition::Equal => flags.zero(),
            Condition::NotEqual => !flags.zero(),
            Condition::BelowOrEqual => flags.carry() || flags.zero(),
            Condition::Above => !flags.carry() && !flags.zero(),
            Condition::Sign => flags.sign(),
            Condition::NoSign => !flags.sign(),
            Condition::Parity => flags.parity(),
            Condition::NoParity => !flags.parity(),
            Condition::Less => flags.sign() != flags.overflow(),
            Condition::GreaterOrEqual => flags.sign() == flags.overflow(),
            Condition::LessOrEqual => flags.zero() || flags.sign() != flags.overflow(),
            Condition::Greater => !flags.zero() && flags.sign() == flags.overflow(),
        }
    }

    /// Put a product in AX, DX:AX or EDX:EAX.
    fn put_wide(&mut self, value: u64, size: Size) {
        if size == Size::Byte {
            self.set_ax(value as u16);
        } else {
            self.set_register(AX, value as u32, size);
            self.set_register(DX, (value >> size.bits()) as u32, size);
        }
    }

    fn divide(&mut self, by: u32, size: Size, signed: bool) -> Result<(), Fault> {
        let bits = size.bits();
        let value = if size == Size::Byte {
            self.ax() as u64
        } else {
            (self.register(DX, size) as u64) << bits | self.register(AX, size) as u64
        };
        let (quotient, rest) = if signed {
            let unused = 64 - 2 * bits;
            let value = (value << unused) as i64 >> unused;
            let by = size.signed(by) as i64;
            let quotient = value.checked_div(by).ok_or(Fault::Divide)?;
            if quotient != size.signed(quotient as u32) as i64 {
                return Err(Fault::Divide);
            }
            (quotient as u32, (value % by) as u32)
        } else {
            let quotient = value.checked_div(by as u64).ok_or(Fault::Divide)?;
            if quotient > size.mask() as u64 {
                return Err(Fault::Divide);
            }
            (quotient as u32, (value % by as u64) as u32)
        };
        if size == Size::Byte {
            self.set_al(quotient as u8);
            self.set_ah(rest as u8);
        } else {
            self.set_register(AX, quotient, size);
            self.set_register(DX, rest, size);
        }
        Ok(())
    }

    fn bit<B: Bus + ?Sized>(&mut self, bus: &mut B, line: &Instruction) -> Result<(), Fault> {
        let [to, from, _] = line.operands;
        let size = to.size();
        let number = self.get(bus, line, from)?;
        let mask = 1 << (number & (size.bits() - 1));
        // In memory, a number in a register can reach bits far away on either side.
        let mut line = *line;
        if let (Operand::Memory(_), Operand::Register(..)) = (to, from) {
            let whole = size.signed(number) >> size.bits().trailing_zeros();
            let distance = whole.wrapping_mul(size.bytes() as i32) as u32;
            line.memory.displacement = line.memory.displacement.wrapping_add(distance);
        }
        let value = self.get(bus, &line, to)?;
        let result = match line.mnemonic {
            Mnemonic::BitSet => value | mask,
            Mnemonic::BitClear => value & !mask,
            _ => value ^ mask,
        };
        if line.mnemonic != Mnemonic::BitTest {
            self.put(bus, &line, to, result)?;
        }
        self.flags.set_carry(value & mask != 0);
        Ok(())
    }

    fn enter<B: Bus + ?Sized>(&mut self, bus: &mut B, line: &Instruction) -> Result<(), Fault> {
        let size = line.size;
        let room = self.get(bus, line, line.operands[0])?;
        let depth = self.get(bus, line, line.operands[1])? & 31;
        self.push(bus, self.registers[BP as usize], size)?;
        let frame = self.registers[SP as usize];
        // Copy the places of the variables of the routines around this one.
        for place in 1..depth {
            let from = self.registers[BP as usize].wrapping_sub(place * size.bytes());
            let from = from & self.stack_mask();
            let outer = self.read(bus, SS, from, size)?;
            self.push(bus, outer, size)?;
        }
        if depth > 0 {
            self.push(bus, frame, size)?;
        }
        self.set_register(BP, frame, size);
        self.move_stack(room.wrapping_neg());
        // Nothing is stored in the room, but the processor makes sure that its end is there.
        let end = self.address(SS, self.stack_at(0), 1, true)?;
        self.translate(bus, end, true)?;
        Ok(())
    }

    /// Run one round of a string instruction.
    fn string<B: Bus + ?Sized>(&mut self, bus: &mut B, line: &Instruction) -> Result<Tick, Fault> {
        let (size, pointer) = (line.size, line.memory.size);
        let left = self.register(CX, pointer);
        if line.repeat.is_some() && left == 0 {
            return Ok(Tick::Done);
        }
        let from = (line.segment.unwrap_or(DS), self.register(SI, pointer));
        let to = self.register(DI, pointer);
        let (mut uses_si, mut uses_di) = (false, true);
        let mut goes_on = true;
        match line.mnemonic {
            Mnemonic::MoveString => {
                let value = self.read(bus, from.0, from.1, size)?;
                self.write(bus, ES, to, value, size)?;
                uses_si = true;
            }
            Mnemonic::StoreString => {
                self.write(bus, ES, to, self.register(AX, size), size)?;
            }
            Mnemonic::LoadString => {
                let value = self.read(bus, from.0, from.1, size)?;
                self.set_register(AX, value, size);
                (uses_si, uses_di) = (true, false);
            }
            Mnemonic::CompareString | Mnemonic::ScanString => {
                let a = if line.mnemonic == Mnemonic::CompareString {
                    uses_si = true;
                    self.read(bus, from.0, from.1, size)?
                } else {
                    self.register(AX, size)
                };
                let b = self.read(bus, ES, to, size)?;
                subtract(&mut self.flags, a, b, false, size);
                goes_on = self.flags.zero() == (line.repeat == Some(Repeat::WhileEqual));
            }
            Mnemonic::InputString => {
                // A port that was read can't be read again, so all else is checked first.
                self.check_ports(bus, self.dx(), size)?;
                let address = self.address(ES, to, size.bytes(), true)?;
                self.check_pages(bus, address, size.bytes())?;
                let value = self.input(bus, self.dx(), size);
                self.write(bus, ES, to, value, size)?;
            }
            _ => {
                self.check_ports(bus, self.dx(), size)?;
                let value = self.read(bus, from.0, from.1, size)?;
                output(bus, self.dx(), value, size);
                (uses_si, uses_di) = (true, false);
            }
        }
        let step = if self.flags.has(Flags::DOWN) {
            size.bytes().wrapping_neg()
        } else {
            size.bytes()
        };
        if uses_si {
            self.set_register(SI, from.1.wrapping_add(step), pointer);
        }
        if uses_di {
            self.set_register(DI, to.wrapping_add(step), pointer);
        }
        if line.repeat.is_none() {
            return Ok(Tick::Done);
        }
        self.set_register(CX, left - 1, pointer);
        Ok(if left > 1 && goes_on {
            Tick::Repeats
        } else {
            Tick::Done
        })
    }

    fn input<B: Bus + ?Sized>(&self, bus: &mut B, port: u16, size: Size) -> u32 {
        (0..size.bytes()).fold(0, |value, byte| {
            value | (bus.input(port.wrapping_add(byte as u16)) as u32) << (byte * 8)
        })
    }
}

/// How many bytes of arguments a routine takes off the stack itself.
fn arguments(bytes: Operand) -> u32 {
    match bytes {
        Operand::Number(bytes, _) => bytes,
        _ => 0,
    }
}

fn output<B: Bus + ?Sized>(bus: &mut B, port: u16, value: u32, size: Size) {
    for byte in 0..size.bytes() {
        bus.output(port.wrapping_add(byte as u16), (value >> (byte * 8)) as u8);
    }
}

impl Operand {
    #[inline(always)]
    fn size(self) -> Size {
        match self {
            Operand::Register(_, size) | Operand::Memory(size) | Operand::Number(_, size) => size,
            _ => Size::Word,
        }
    }
}
