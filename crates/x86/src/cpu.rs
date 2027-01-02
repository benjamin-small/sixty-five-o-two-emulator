//! The processor: its registers, and what one tick does.

use crate::bus::Bus;
use crate::flags::Flags;
use crate::instruction::{Instruction, Size, LONGEST};
use crate::opcode::Mnemonic;
use crate::pages::{Page, PAGING, REMEMBERED};
use crate::protected::Cause;
use crate::segment::{Rights, Segment};

pub(crate) const AX: u8 = 0;
pub(crate) const CX: u8 = 1;
pub(crate) const DX: u8 = 2;
pub(crate) const BX: u8 = 3;
pub(crate) const SP: u8 = 4;
pub(crate) const BP: u8 = 5;
pub(crate) const SI: u8 = 6;
pub(crate) const DI: u8 = 7;

pub(crate) const ES: u8 = 0;
pub(crate) const CS: u8 = 1;
pub(crate) const SS: u8 = 2;
pub(crate) const DS: u8 = 3;
pub(crate) const FS: u8 = 4;
pub(crate) const GS: u8 = 5;

/// CR0's bit for protected mode.
pub(crate) const PROTECTED: u32 = 1;
/// CR0's bit that says a program does without the 387.
pub(crate) const EMULATED: u32 = 1 << 2;

/// The interrupt for a fault while the processor was calling the routine for another.
pub(crate) const DOUBLE_FAULT: u8 = 8;

/// Where a table that the processor uses is in memory.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Table {
    /// Its address.
    pub base: u32,
    /// The offset of its last byte.
    pub limit: u16,
}

/// Something wrong with an instruction. The processor undoes what the instruction did to the
/// registers, and calls the interrupt with its [number](Fault::number).
///
/// In protected mode, some put a code on the stack. It is the selector that is to blame, or 0. Its
/// lowest bit is set if the program isn't the reason, and the next one if it is the number of an
/// interrupt instead, times 8.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Fault {
    /// Dividing by zero, or an answer that doesn't fit.
    Divide,
    /// `BOUND` found a number outside the limits.
    Bound,
    /// Not an instruction.
    InvalidOpcode,
    /// An instruction for the 387, while CR0 says to do without it.
    NoCoprocessor,
    /// What the task says about an inner ring's stack is wrong.
    BadTask(u16),
    /// A segment that isn't in memory.
    NotPresent(u16),
    /// Past the end of the stack's segment, or a stack that isn't in memory.
    Stack(u16),
    /// Past the end of any other segment, or something else that the program may not do.
    General(u16),
    /// A page that isn't in memory, or that the program may not use. CR2 has the address. Bit 0
    /// of the code is set if the page is there, bit 1 for writing, and bit 2 in ring 3.
    Page(u16),
}

impl Fault {
    /// The number of its interrupt.
    pub const fn number(self) -> u8 {
        match self {
            Self::Divide => 0,
            Self::Bound => 5,
            Self::InvalidOpcode => 6,
            Self::NoCoprocessor => 7,
            Self::BadTask(_) => 10,
            Self::NotPresent(_) => 11,
            Self::Stack(_) => 12,
            Self::General(_) => 13,
            Self::Page(_) => 14,
        }
    }

    /// The code that it puts on the stack in protected mode, if it has one.
    pub const fn code(self) -> Option<u16> {
        match self {
            Self::BadTask(code)
            | Self::NotPresent(code)
            | Self::Stack(code)
            | Self::General(code)
            | Self::Page(code) => Some(code),
            _ => None,
        }
    }

    /// Whether it makes a double fault, if it happens while the processor calls the routine
    /// for the fault with this number.
    fn doubles(self, first: u8) -> bool {
        let is_serious = |number| matches!(number, 0 | 10..=13);
        match first {
            14 => is_serious(self.number()) || self.number() == 14,
            _ => is_serious(first) && is_serious(self.number()),
        }
    }
}

/// Why the processor can't go on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stop {
    /// The program is about to switch to another task, which isn't emulated. The instruction
    /// or interrupt that would do it hasn't happened.
    Task,
    /// The program is about to enter virtual 8086 mode, which runs real mode programs inside
    /// protected mode and isn't emulated. The instruction that would do it hasn't run.
    Virtual,
    /// Something went wrong while the processor was calling the routine for something else
    /// that went wrong. A real PC restarts.
    Shutdown,
}

/// What one tick did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tick {
    /// Ran an instruction, or its last round.
    Done,
    /// Ran one round of an instruction that repeats. The next tick runs another.
    Repeats,
    /// Nothing, as the processor waits for an interrupt.
    Halted,
    /// Called the routine for this interrupt, because an instruction couldn't be done or
    /// the trap flag is set. `INT` and its like count as [`Tick::Done`].
    Interrupted(u8),
    /// Nothing: it can't go on.
    Stopped(Stop),
}

/// A 386. It starts in real mode, and a program can switch it to protected mode.
///
/// Everything is public, and may be changed between ticks.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Cpu {
    /// EAX, ECX, EDX, EBX, ESP, EBP, ESI and EDI, as instructions number them. Methods such
    /// as [`Cpu::ax`] and [`Cpu::set_al`] reach their halves.
    pub registers: [u32; 8],
    /// EIP: the next instruction's offset in the code segment.
    pub ip: u32,
    /// ES, CS, SS, DS, FS and GS, as instructions number them. [`Cpu::load_segment`] changes
    /// one as a program would.
    pub segments: [Segment; 6],
    /// The flags.
    pub flags: Flags,
    /// CR0 to CR3, which control the processor.
    pub control: [u32; 4],
    /// DR0 to DR7, for breakpoints. Programs can use them, but nothing listens to them.
    pub debug: [u32; 8],
    /// TR6 and TR7, for testing the chip. Nothing listens to them either.
    pub test: [u32; 2],
    /// GDTR: the table that describes segments in protected mode. Each entry is a
    /// [`Descriptor`](crate::Descriptor).
    pub segment_table: Table,
    /// IDTR: the table of interrupt routines. In real mode it holds an offset and a
    /// segment for each, at address 0 unless a program moves it. In protected mode, each
    /// entry is a [`Descriptor`](crate::Descriptor) that leads to a routine.
    pub interrupt_table: Table,
    /// LDTR: a second table of segments, which a program can have for itself.
    pub local_table: Segment,
    /// TR: the notes about the current task. They hold the stacks for the inner rings, and which
    /// ports the outer ones may use.
    pub task: Segment,
    /// The pages that were used last, each in the place that the low bits of its number say.
    /// [`Cpu::forget_pages`] clears them.
    pub pages: [Page; REMEMBERED],
    /// Waiting for an interrupt.
    pub halted: bool,
    /// Interrupts wait until the next instruction is done, because this one changed SS or has
    /// only just allowed them. The stack may be half changed until then.
    pub holds_interrupts: bool,
    /// How many ticks have run.
    pub ticks: u64,
    /// How many instructions have run. One that repeats counts once.
    pub instructions: u64,
}

macro_rules! registers {
    ($($get:ident $set:ident $name:literal $register:ident $type:ident $shift:literal),+ $(,)?) => {
        /// The registers by name.
        impl Cpu {
            $(
                #[doc = concat!("Read ", $name, ".")]
                #[inline(always)]
                pub fn $get(&self) -> $type {
                    (self.registers[$register as usize] >> $shift) as _
                }

                #[doc = concat!("Change ", $name, ", and leave the rest of its register.")]
                #[inline(always)]
                pub fn $set(&mut self, value: $type) {
                    let mask = $type::MAX as u32;
                    let register = &mut self.registers[$register as usize];
                    *register = *register & !(mask << $shift) | (value as u32) << $shift;
                }
            )+
        }
    };
}

registers! {
    ax set_ax "AX" AX u16 0,
    cx set_cx "CX" CX u16 0,
    dx set_dx "DX" DX u16 0,
    bx set_bx "BX" BX u16 0,
    sp set_sp "SP" SP u16 0,
    bp set_bp "BP" BP u16 0,
    si set_si "SI" SI u16 0,
    di set_di "DI" DI u16 0,
    al set_al "AL" AX u8 0,
    ah set_ah "AH" AX u8 8,
    cl set_cl "CL" CX u8 0,
    ch set_ch "CH" CX u8 8,
    dl set_dl "DL" DX u8 0,
    dh set_dh "DH" DX u8 8,
    bl set_bl "BL" BX u8 0,
    bh set_bh "BH" BX u8 8,
}

impl Cpu {
    /// A processor as it is after being switched on, except that it is about to run the
    /// instruction at `0000:0000`. A real one starts at `F000:FFF0`, in the BIOS.
    pub fn new() -> Self {
        Self {
            registers: [0; 8],
            ip: 0,
            segments: [Segment {
                selector: 0,
                base: 0,
                limit: 0xFFFF,
                rights: Rights::REAL_MODE,
            }; 6],
            flags: Flags::default(),
            control: [0; 4],
            debug: [0; 8],
            test: [0; 2],
            segment_table: Table {
                base: 0,
                limit: 0xFFFF,
            },
            interrupt_table: Table {
                base: 0,
                limit: 0x3FF,
            },
            local_table: Segment::NONE,
            task: Segment::NONE,
            pages: [Page::default(); REMEMBERED],
            halted: false,
            holds_interrupts: false,
            ticks: 0,
            instructions: 0,
        }
    }

    /// Continue at `segment:offset`, in real mode.
    pub fn jump_to(&mut self, segment: u16, offset: u32) {
        self.set_segment(CS as usize, segment);
        self.ip = offset;
        self.halted = false;
    }

    /// Put a number in a segment register as a program in real mode would, by its place in
    /// [`Cpu::segments`]. Where the segment starts follows from it. In protected mode, use
    /// [`Cpu::load_segment`].
    #[inline(always)]
    pub fn set_segment(&mut self, register: usize, selector: u16) {
        let segment = &mut self.segments[register];
        segment.selector = selector;
        segment.base = (selector as u32) << 4;
        segment.rights = Rights::REAL_MODE;
    }

    /// CS: the segment that the program runs in.
    pub fn cs(&self) -> u16 {
        self.segments[CS as usize].selector
    }

    /// DS: the segment that most instructions read and write.
    pub fn ds(&self) -> u16 {
        self.segments[DS as usize].selector
    }

    /// ES: another segment for data. String instructions write to it.
    pub fn es(&self) -> u16 {
        self.segments[ES as usize].selector
    }

    /// SS: the segment that the stack is in.
    pub fn ss(&self) -> u16 {
        self.segments[SS as usize].selector
    }

    /// The address of the next instruction, as one number.
    #[inline(always)]
    pub fn next_address(&self) -> u32 {
        self.segments[CS as usize].base.wrapping_add(self.ip)
    }

    /// Whether code is 16-bit or 32-bit, as its segment says. That decides how wide numbers and
    /// addresses are in instructions that don't say otherwise.
    #[inline(always)]
    pub fn code_size(&self) -> Size {
        if self.segments[CS as usize].rights.is_wide() {
            Size::Dword
        } else {
            Size::Word
        }
    }

    /// The next instruction, taken apart. `peek` looks at an address, as the program sees it, and
    /// should have no side effects.
    pub fn next_instruction(&self, peek: impl Fn(u32) -> u8) -> Instruction {
        let base = self.segments[CS as usize].base;
        let peek = |offset| peek(base.wrapping_add(offset));
        Instruction::read(self.ip, self.code_size(), peek)
    }

    /// Whether a chip may interrupt before the next tick.
    pub fn accepts_interrupts(&self) -> bool {
        self.flags.has(Flags::INTERRUPTS) && !self.holds_interrupts
    }

    /// Run one instruction, or one round of one that repeats.
    pub fn tick<B: Bus + ?Sized>(&mut self, bus: &mut B) -> Tick {
        // While it waits, it doesn't look at the next one.
        if self.halted {
            self.ticks += 1;
            return Tick::Halted;
        }
        let line = self.fetch_instruction(bus);
        self.tick_with(bus, line.as_ref().map_err(|fault| *fault))
    }

    /// Read the next instruction as the processor does, to run it. It fails if that goes on past
    /// the end of the code segment, or to a page that isn't there. It may turn out invalid,
    /// or too long to run.
    #[inline]
    pub fn fetch_instruction<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
    ) -> Result<Instruction, Fault> {
        let code = self.segments[CS as usize];
        Instruction::decode(self.ip, self.code_size(), |offset| {
            if offset > code.limit {
                return Err(Fault::General(0));
            }
            let address = self.translate(bus, code.base.wrapping_add(offset), false)?;
            Ok(bus.fetch(address))
        })
    }

    /// Do what [`Cpu::tick`] does, with an instruction from [`Cpu::fetch_instruction`]. Taking
    /// one apart is half the work, and most run again and again, so it is much faster to
    /// remember them.
    pub fn tick_with<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        line: Result<&Instruction, Fault>,
    ) -> Tick {
        let (done, is_traced) = self.tick_before_trap(bus, line);
        if !is_traced {
            return done;
        }
        match self.interrupt(bus, 1) {
            Ok(()) => Tick::Interrupted(1),
            Err(stop) => Tick::Stopped(stop),
        }
    }

    /// The same, but without interrupt 1, which follows each instruction while the trap flag is
    /// set. This says whether it is due, and [`Cpu::interrupt`] calls it.
    #[inline(never)]
    pub fn tick_before_trap<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        line: Result<&Instruction, Fault>,
    ) -> (Tick, bool) {
        if self.halted {
            self.ticks += 1;
            return (Tick::Halted, false);
        }
        let traps = self.flags.has(Flags::TRAP);
        self.holds_interrupts = false;

        let start = self.ip;
        let (registers, flags) = (self.registers, self.flags);
        let done = match line {
            Err(fault) => Err(fault),
            // The prefix that mustn't be there is noticed first.
            Ok(line) if line.lock && !line.can_lock() => Err(Fault::InvalidOpcode),
            Ok(line) if line.length > LONGEST => Err(Fault::General(0)),
            Ok(line) => {
                self.ip = line.next_address();
                self.execute(bus, line)
            }
        };
        match done {
            Ok(Tick::Stopped(stop)) => {
                (self.registers, self.flags, self.ip) = (registers, flags, start);
                return (Tick::Stopped(stop), false);
            }
            Ok(Tick::Repeats) => self.ip = start,
            Ok(_) => self.instructions += 1,
            Err(fault) => {
                // POPA is the exception: what it has already taken stays.
                if line.is_ok_and(|line| line.mnemonic == Mnemonic::PopAll) {
                    self.set_stack_pointer(registers[SP as usize]);
                } else {
                    self.registers = registers;
                }
                (self.flags, self.ip) = (flags, start);
                self.ticks += 1;
                return (self.fail(bus, fault), false);
            }
        }
        self.ticks += 1;
        // A routine called by an instruction starts with the flag clear.
        let is_traced = traps && !self.holds_interrupts && !self.halted && !calls_interrupt(line);
        (done.unwrap_or(Tick::Done), is_traced)
    }

    #[cold]
    fn fail<B: Bus + ?Sized>(&mut self, bus: &mut B, fault: Fault) -> Tick {
        let number = fault.number();
        match self.interrupt_for(bus, number, Cause::Fault(fault.code())) {
            Ok(()) => Tick::Interrupted(number),
            Err(stop) => Tick::Stopped(stop),
        }
    }

    /// Call the routine for an interrupt, as a chip does. It will return to the next
    /// instruction, or to the next round of one that repeats. Check
    /// [`Cpu::accepts_interrupts`] first, if it is one that programs can hold off.
    pub fn interrupt<B: Bus + ?Sized>(&mut self, bus: &mut B, vector: u8) -> Result<(), Stop> {
        self.interrupt_for(bus, vector, Cause::Outside)
    }

    fn interrupt_for<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        mut vector: u8,
        mut cause: Cause,
    ) -> Result<(), Stop> {
        loop {
            let stack = self.registers[SP as usize];
            let fault = match self.call_interrupt(bus, vector, cause) {
                Ok(Tick::Stopped(stop)) => return Err(stop),
                Ok(_) => return Ok(()),
                Err(fault) => fault,
            };
            // That went wrong too. After some faults, interrupt 8 is for this, and there is
            // nothing after it. Otherwise the new one is next.
            self.registers[SP as usize] = stack;
            let is_fault = matches!(cause, Cause::Fault(_));
            if is_fault && vector == DOUBLE_FAULT {
                return Err(Stop::Shutdown);
            }
            (vector, cause) = if is_fault && fault.doubles(vector) {
                (DOUBLE_FAULT, Cause::Fault(Some(0)))
            } else {
                (fault.number(), Cause::Fault(fault.code()))
            };
        }
    }

    pub(crate) fn call_interrupt<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        vector: u8,
        cause: Cause,
    ) -> Result<Tick, Fault> {
        if self.is_protected() {
            return self.interrupt_through_gate(bus, vector, cause);
        }
        let entry = vector as u32 * 4;
        if entry + 3 > self.interrupt_table.limit as u32 {
            return Err(Fault::General(0));
        }
        let entry = self.interrupt_table.base.wrapping_add(entry);
        let offset = bus.read_word(entry);
        let segment = bus.read_word(entry.wrapping_add(2));
        self.push(bus, self.flags.to_bits(), Size::Word)?;
        self.push(bus, self.cs() as u32, Size::Word)?;
        self.push(bus, self.ip, Size::Word)?;
        self.flags.set(Flags::INTERRUPTS | Flags::TRAP, false);
        self.jump_to(segment, offset as u32);
        Ok(Tick::Done)
    }

    /// Change CR0. Pages are for protected mode only.
    pub(crate) fn set_cr0(&mut self, value: u32) -> Result<(), Fault> {
        if value & PAGING != 0 && value & PROTECTED == 0 {
            return Err(Fault::General(0));
        }
        if (self.control[0] ^ value) & PAGING != 0 {
            self.forget_pages();
        }
        self.control[0] = value;
        Ok(())
    }

    /// The address of some bytes at an offset in a segment, if all of them are inside it and the
    /// segment lets the program read or write there.
    #[inline(always)]
    pub(crate) fn address(
        &self,
        segment: u8,
        offset: u32,
        bytes: u32,
        to_write: bool,
    ) -> Result<u32, Fault> {
        let place = &self.segments[segment as usize];
        let is_inside = offset <= place.limit && place.limit - offset >= bytes - 1;
        if !is_inside || !place.rights.is_plain(to_write) {
            return self.unusual_address(segment, offset, bytes, to_write);
        }
        Ok(place.base.wrapping_add(offset))
    }

    /// The same for the rest: what can only be read, what grows down, and all that isn't allowed.
    #[cold]
    #[inline(never)]
    fn unusual_address(
        &self,
        segment: u8,
        offset: u32,
        bytes: u32,
        to_write: bool,
    ) -> Result<u32, Fault> {
        let place = &self.segments[segment as usize];
        let rights = place.rights;
        let is_allowed = if to_write {
            rights.is_writable()
        } else {
            rights.is_readable()
        };
        if !is_allowed {
            return Err(Fault::General(0));
        }
        let last = offset.checked_add(bytes - 1);
        let is_inside = last.is_some_and(|last| {
            if rights.grows_down() {
                let highest = if rights.is_wide() { !0 } else { 0xFFFF };
                offset > place.limit && last <= highest
            } else {
                last <= place.limit
            }
        });
        if !is_inside {
            return Err(if segment == SS {
                Fault::Stack(0)
            } else {
                Fault::General(0)
            });
        }
        Ok(place.base.wrapping_add(offset))
    }

    #[inline(always)]
    pub(crate) fn read<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        segment: u8,
        offset: u32,
        size: Size,
    ) -> Result<u32, Fault> {
        let address = self.address(segment, offset, size.bytes(), false)?;
        if self.has_pages() {
            return self.read_through_pages(bus, address, size);
        }
        Ok(match size {
            Size::Byte => bus.read(address) as u32,
            Size::Word => bus.read_word(address) as u32,
            Size::Dword => bus.read_dword(address),
        })
    }

    #[inline(always)]
    pub(crate) fn write<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        segment: u8,
        offset: u32,
        value: u32,
        size: Size,
    ) -> Result<(), Fault> {
        let address = self.address(segment, offset, size.bytes(), true)?;
        if self.has_pages() {
            return self.write_through_pages(bus, address, value, size);
        }
        match size {
            Size::Byte => bus.write(address, value as u8),
            Size::Word => bus.write_word(address, value as u16),
            Size::Dword => bus.write_dword(address, value),
        }
        Ok(())
    }

    /// The part of ESP that a stack in its segment uses.
    #[inline(always)]
    pub(crate) fn stack_mask(&self) -> u32 {
        if self.segments[SS as usize].rights.is_wide() {
            0xFFFF_FFFF
        } else {
            0xFFFF
        }
    }

    /// The offset in the stack's segment some bytes after its top. Whether the stack uses all of
    /// ESP or only SP depends on its segment.
    #[inline(always)]
    pub fn stack_at(&self, distance: u32) -> u32 {
        self.registers[SP as usize].wrapping_add(distance) & self.stack_mask()
    }

    /// Change ESP, or only SP if the stack uses no more.
    #[inline(always)]
    pub(crate) fn set_stack_pointer(&mut self, value: u32) {
        let mask = self.stack_mask();
        let pointer = &mut self.registers[SP as usize];
        *pointer = *pointer & !mask | value & mask;
    }

    #[inline(always)]
    pub(crate) fn move_stack(&mut self, distance: u32) {
        self.set_stack_pointer(self.registers[SP as usize].wrapping_add(distance));
    }

    #[inline(always)]
    pub(crate) fn push<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        value: u32,
        size: Size,
    ) -> Result<(), Fault> {
        let top = self.stack_at(size.bytes().wrapping_neg());
        self.write(bus, SS, top, value, size)?;
        self.set_stack_pointer(top);
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn pop<B: Bus + ?Sized>(&mut self, bus: &mut B, size: Size) -> Result<u32, Fault> {
        let value = self.read(bus, SS, self.stack_at(0), size)?;
        self.move_stack(size.bytes());
        Ok(value)
    }

    /// Read a general register, as an operand names it.
    #[inline(always)]
    pub fn register(&self, register: u8, size: Size) -> u32 {
        match size {
            Size::Byte => self.registers[register as usize & 3] >> (register << 1 & 8) & 0xFF,
            _ => self.registers[register as usize & 7] & size.mask(),
        }
    }

    /// Change a general register, as an operand names it.
    #[inline(always)]
    pub fn set_register(&mut self, register: u8, value: u32, size: Size) {
        let (register, shift) = match size {
            Size::Byte => (register & 3, register << 1 & 8),
            _ => (register & 7, 0),
        };
        let all = &mut self.registers[register as usize];
        *all = *all & !(size.mask() << shift) | (value & size.mask()) << shift;
    }
}

impl Default for Cpu {
    fn default() -> Self {
        Self::new()
    }
}

/// Whether an instruction called an interrupt's routine by itself.
fn calls_interrupt(line: Result<&Instruction, Fault>) -> bool {
    line.is_ok_and(|line| {
        matches!(
            line.mnemonic,
            Mnemonic::Interrupt | Mnemonic::InterruptOne | Mnemonic::InterruptThree
        )
    })
}
