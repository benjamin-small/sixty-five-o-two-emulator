//! The processor: its registers, and what one tick does.

use crate::bus::Bus;
use crate::flags::Flags;
use crate::instruction::{Instruction, Size, LONGEST};
use crate::opcode::Mnemonic;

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
const PROTECTED: u32 = 1;
/// CR0's bit that says a program does without the 387.
pub(crate) const EMULATED: u32 = 1 << 2;

/// A segment register: a stretch of memory that offsets count from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Segment {
    /// The number that programs see.
    pub selector: u16,
    /// Where it starts in memory. In real mode, 16 times the selector.
    pub base: u32,
    /// The highest offset in it. In real mode, `FFFF`.
    pub limit: u32,
}

/// Where a table that the processor uses is in memory.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Table {
    /// Its address.
    pub base: u32,
    /// The offset of its last byte.
    pub limit: u16,
}

/// Something wrong with an instruction. The processor undoes what the instruction did to the
/// registers, and calls the interrupt of the same number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Fault {
    /// Dividing by zero, or an answer that doesn't fit.
    Divide = 0,
    /// `BOUND` found a number outside the limits.
    Bound = 5,
    /// Not an instruction.
    InvalidOpcode = 6,
    /// An instruction for the 387, while CR0 says to do without it.
    NoCoprocessor = 7,
    /// Past the end of the stack's segment.
    Stack = 12,
    /// Past the end of any other segment.
    General = 13,
}

/// Why the processor can't go on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stop {
    /// The program is about to enter protected mode, which isn't emulated yet. The
    /// instruction that would do it hasn't run.
    ProtectedMode,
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

/// A 386, in real mode.
///
/// Everything is public, and may be changed between ticks.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Cpu {
    /// EAX, ECX, EDX, EBX, ESP, EBP, ESI and EDI, as instructions number them. Methods such
    /// as [`Cpu::ax`] and [`Cpu::set_al`] reach their halves.
    pub registers: [u32; 8],
    /// EIP: the next instruction's offset in the code segment.
    pub ip: u32,
    /// ES, CS, SS, DS, FS and GS, as instructions number them. [`Cpu::set_segment`] changes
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
    /// GDTR: the table that describes segments in protected mode.
    pub segment_table: Table,
    /// IDTR: the table of interrupt routines. In real mode it holds an offset and a
    /// segment for each, at address 0 unless a program moves it.
    pub interrupt_table: Table,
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
            halted: false,
            holds_interrupts: false,
            ticks: 0,
            instructions: 0,
        }
    }

    /// Continue at `segment:offset`.
    pub fn jump_to(&mut self, segment: u16, offset: u32) {
        self.set_segment(CS as usize, segment);
        self.ip = offset;
        self.halted = false;
    }

    /// Put a number in a segment register as a program would, by its place in
    /// [`Cpu::segments`]. Where the segment starts follows from it.
    #[inline(always)]
    pub fn set_segment(&mut self, register: usize, selector: u16) {
        let segment = &mut self.segments[register];
        segment.selector = selector;
        segment.base = (selector as u32) << 4;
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

    /// The next instruction, taken apart. `peek` looks at an address, and should have no
    /// side effects.
    pub fn next_instruction(&self, peek: impl Fn(u32) -> u8) -> Instruction {
        let base = self.segments[CS as usize].base;
        Instruction::read(self.ip, |offset| peek(base.wrapping_add(offset)))
    }

    /// Whether a chip may interrupt before the next tick.
    pub fn accepts_interrupts(&self) -> bool {
        self.flags.has(Flags::INTERRUPTS) && !self.holds_interrupts
    }

    /// Run one instruction, or one round of one that repeats.
    pub fn tick<B: Bus + ?Sized>(&mut self, bus: &mut B) -> Tick {
        let line = self.fetch_instruction(bus);
        self.tick_with(bus, line.as_ref())
    }

    /// Read the next instruction as the processor does, to run it. `None` if it goes on past
    /// the end of the code segment. It may turn out invalid, or too long to run.
    #[inline]
    pub fn fetch_instruction<B: Bus + ?Sized>(&self, bus: &mut B) -> Option<Instruction> {
        let code = &self.segments[CS as usize];
        Instruction::decode(self.ip, |offset| {
            (offset <= code.limit).then(|| bus.fetch(code.base.wrapping_add(offset)))
        })
    }

    /// Do what [`Cpu::tick`] does, with an instruction from [`Cpu::fetch_instruction`]. Taking
    /// one apart is half the work, and most run again and again, so it is much faster to
    /// remember them.
    #[inline(never)]
    pub fn tick_with<B: Bus + ?Sized>(&mut self, bus: &mut B, line: Option<&Instruction>) -> Tick {
        if self.halted {
            self.ticks += 1;
            return Tick::Halted;
        }
        let traps = self.flags.has(Flags::TRAP);
        self.holds_interrupts = false;

        let start = self.ip;
        let (registers, flags) = (self.registers, self.flags);
        let done = match line {
            None => Err(Fault::General),
            // The prefix that mustn't be there is noticed first.
            Some(line) if line.lock && !line.can_lock() => Err(Fault::InvalidOpcode),
            Some(line) if line.length > LONGEST => Err(Fault::General),
            Some(line) => {
                self.ip = line.next_address();
                self.execute(bus, line)
            }
        };
        match done {
            Ok(Tick::Stopped(stop)) => {
                self.ip = start;
                return Tick::Stopped(stop);
            }
            Ok(Tick::Repeats) => self.ip = start,
            Ok(_) => self.instructions += 1,
            Err(fault) => {
                // POPA is the exception: what it has already taken stays.
                if line.is_some_and(|line| line.mnemonic == Mnemonic::PopAll) {
                    self.set_sp(registers[SP as usize] as u16);
                } else {
                    self.registers = registers;
                }
                (self.flags, self.ip) = (flags, start);
                self.ticks += 1;
                return self.fail(bus, fault);
            }
        }
        self.ticks += 1;
        // A routine called by an instruction starts with the flag clear.
        if traps && !self.holds_interrupts && !self.halted && !calls_interrupt(line) {
            return match self.interrupt(bus, 1) {
                Ok(()) => Tick::Interrupted(1),
                Err(stop) => Tick::Stopped(stop),
            };
        }
        done.unwrap_or(Tick::Done)
    }

    #[cold]
    fn fail<B: Bus + ?Sized>(&mut self, bus: &mut B, fault: Fault) -> Tick {
        match self.interrupt(bus, fault as u8) {
            Ok(()) => Tick::Interrupted(fault as u8),
            Err(stop) => Tick::Stopped(stop),
        }
    }

    /// Call the routine for an interrupt, as a chip does. It will return to the next
    /// instruction, or to the next round of one that repeats. Check
    /// [`Cpu::accepts_interrupts`] first, if it is one that programs can hold off.
    pub fn interrupt<B: Bus + ?Sized>(&mut self, bus: &mut B, vector: u8) -> Result<(), Stop> {
        let stack = self.sp();
        if self.call_interrupt(bus, vector).is_ok() {
            return Ok(());
        }
        // That went wrong too. Interrupt 8 is for this, and there is nothing after it.
        self.set_sp(stack);
        self.call_interrupt(bus, 8).map_err(|_| Stop::Shutdown)
    }

    pub(crate) fn call_interrupt<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        vector: u8,
    ) -> Result<(), Fault> {
        let entry = vector as u32 * 4;
        if entry + 3 > self.interrupt_table.limit as u32 {
            return Err(Fault::General);
        }
        let entry = self.interrupt_table.base.wrapping_add(entry);
        let offset = bus.read_word(entry);
        let segment = bus.read_word(entry.wrapping_add(2));
        self.push(bus, self.flags.to_bits(), Size::Word)?;
        self.push(bus, self.cs() as u32, Size::Word)?;
        self.push(bus, self.ip, Size::Word)?;
        self.flags.set(Flags::INTERRUPTS | Flags::TRAP, false);
        self.jump_to(segment, offset as u32);
        Ok(())
    }

    /// Change CR0, unless that would enter protected mode.
    pub(crate) fn set_cr0(&mut self, value: u32) -> Tick {
        if value & PROTECTED != 0 {
            return Tick::Stopped(Stop::ProtectedMode);
        }
        self.control[0] = value;
        Tick::Done
    }

    /// The address of `size` bytes at an offset in a segment, if all of them are inside it.
    #[inline(always)]
    pub(crate) fn address(&self, segment: u8, offset: u32, bytes: u32) -> Result<u32, Fault> {
        let place = &self.segments[segment as usize];
        if offset > place.limit || place.limit - offset < bytes - 1 {
            return Err(if segment == SS {
                Fault::Stack
            } else {
                Fault::General
            });
        }
        Ok(place.base.wrapping_add(offset))
    }

    #[inline(always)]
    pub(crate) fn read<B: Bus + ?Sized>(
        &self,
        bus: &mut B,
        segment: u8,
        offset: u32,
        size: Size,
    ) -> Result<u32, Fault> {
        let address = self.address(segment, offset, size.bytes())?;
        Ok(match size {
            Size::Byte => bus.read(address) as u32,
            Size::Word => bus.read_word(address) as u32,
            Size::Dword => bus.read_dword(address),
        })
    }

    #[inline(always)]
    pub(crate) fn write<B: Bus + ?Sized>(
        &self,
        bus: &mut B,
        segment: u8,
        offset: u32,
        value: u32,
        size: Size,
    ) -> Result<(), Fault> {
        let address = self.address(segment, offset, size.bytes())?;
        match size {
            Size::Byte => bus.write(address, value as u8),
            Size::Word => bus.write_word(address, value as u16),
            Size::Dword => bus.write_dword(address, value),
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn push<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        value: u32,
        size: Size,
    ) -> Result<(), Fault> {
        let sp = self.sp().wrapping_sub(size.bytes() as u16);
        self.write(bus, SS, sp as u32, value, size)?;
        self.set_sp(sp);
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn pop<B: Bus + ?Sized>(&mut self, bus: &mut B, size: Size) -> Result<u32, Fault> {
        let value = self.read(bus, SS, self.sp() as u32, size)?;
        self.set_sp(self.sp().wrapping_add(size.bytes() as u16));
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
fn calls_interrupt(line: Option<&Instruction>) -> bool {
    line.is_some_and(|line| {
        matches!(
            line.mnemonic,
            Mnemonic::Interrupt | Mnemonic::InterruptOne | Mnemonic::InterruptThree
        )
    })
}
