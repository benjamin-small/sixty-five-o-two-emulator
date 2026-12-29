//! The processor: what happens on each clock cycle.

use crate::bus::{Bus, BusCycle, NextAccess};
use crate::flags::Flags;
use crate::opcode::{MemoryUse, Mnemonic, Mode, Opcode};

const NMI_VECTOR: u16 = 0xFFFA;
const RESET_VECTOR: u16 = 0xFFFC;
const IRQ_VECTOR: u16 = 0xFFFE;
const STACK: u16 = 0x0100;

/// What the processor does in one clock cycle.
///
/// An instruction is a short series of these. `LDA $1234,X`, for example, is
/// `FetchOpcode`, `AddressLow`, `AddressHigh`, `Read`, with a `FixPage` before
/// the `Read` if adding X moved the address into the next page. (A page is 256
/// bytes: addresses that share a high byte.)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Stage {
    /// Read the next instruction's opcode.
    #[default]
    FetchOpcode,
    /// Read the next byte and ignore it, while a one-byte instruction works.
    DiscardNext,
    /// Read the value that follows the opcode, and use it.
    Immediate,
    /// Read the low byte of the address.
    AddressLow,
    /// Read the high byte of the address.
    AddressHigh,
    /// Read from the zero page address while the index is added to it.
    IndexZeroPage,
    /// Read the zero page location that holds the pointer.
    PointerAddress,
    /// Read from the pointer's location while X is added to it.
    IndexPointer,
    /// Read the low byte of the address the pointer holds.
    PointerLow,
    /// Read the high byte of the address the pointer holds.
    PointerHigh,
    /// Read from an address whose high byte may not be corrected yet, while
    /// the processor corrects it.
    FixPage,
    /// Read the value at the final address.
    Read,
    /// Write the unchanged value back while the new one is worked out.
    WriteBack,
    /// Write the result.
    Write,
    /// Read how far to branch, and decide whether to.
    BranchOffset,
    /// Read the next byte and ignore it, while the branch target is added up.
    BranchTaken,
    /// Read from the wrong page while the branch target's high byte is fixed.
    BranchFixPage,
    /// Read the top of the stack and ignore it, while the stack pointer moves.
    StackPeek,
    /// Push a register onto the stack.
    Push,
    /// Pull a register from the stack.
    Pull,
    /// Push the high byte of the return address.
    PushPcHigh,
    /// Push the low byte of the return address.
    PushPcLow,
    /// Push the flags.
    PushStatus,
    /// Pull the flags.
    PullStatus,
    /// Pull the low byte of the return address.
    PullPcLow,
    /// Pull the high byte of the return address.
    PullPcHigh,
    /// Step past the last byte of the JSR that called this subroutine.
    FinishReturn,
    /// Read the low byte of the interrupt handler's address.
    VectorLow,
    /// Read the high byte of the interrupt handler's address.
    VectorHigh,
    /// Locked up by a JAM opcode. Only a reset or a jump gets out.
    Jammed,
}

impl Stage {
    /// A short plain-language description, for showing in an app.
    pub const fn describe(self) -> &'static str {
        match self {
            Stage::FetchOpcode => "fetch opcode",
            Stage::DiscardNext => "ignore next byte",
            Stage::Immediate => "read value",
            Stage::AddressLow => "read address low byte",
            Stage::AddressHigh => "read address high byte",
            Stage::IndexZeroPage => "add index to zero page address",
            Stage::PointerAddress => "read pointer location",
            Stage::IndexPointer => "add X to pointer location",
            Stage::PointerLow => "read pointer low byte",
            Stage::PointerHigh => "read pointer high byte",
            Stage::FixPage => "correct address high byte",
            Stage::Read => "read from memory",
            Stage::WriteBack => "write old value back",
            Stage::Write => "write to memory",
            Stage::BranchOffset => "read branch distance",
            Stage::BranchTaken => "add branch distance",
            Stage::BranchFixPage => "correct branch high byte",
            Stage::StackPeek => "move stack pointer",
            Stage::Push => "push register",
            Stage::Pull => "pull register",
            Stage::PushPcHigh => "push return address high byte",
            Stage::PushPcLow => "push return address low byte",
            Stage::PushStatus => "push flags",
            Stage::PullStatus => "pull flags",
            Stage::PullPcLow => "pull return address low byte",
            Stage::PullPcHigh => "pull return address high byte",
            Stage::FinishReturn => "step past the call",
            Stage::VectorLow => "read handler address low byte",
            Stage::VectorHigh => "read handler address high byte",
            Stage::Jammed => "jammed",
        }
    }
}

/// Something other than the program that makes the processor change course.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Interrupt {
    /// The reset line, or power being switched on.
    Reset,
    /// The non-maskable interrupt line. A program cannot ignore it.
    Nmi,
    /// The maskable interrupt line. Ignored while the I flag is set.
    Irq,
}

/// The instruction in progress. These are the chip's scratch values, so
/// changing them changes what the rest of the instruction does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Current {
    /// What the next cycle will do.
    pub stage: Stage,
    /// The instruction's opcode. Before the opcode is fetched, this is still
    /// the previous instruction's.
    pub opcode: Opcode,
    /// How many of the instruction's cycles have finished.
    pub cycle: u8,
    /// The address being worked out, or worked on.
    pub address: u16,
    /// `address` before an index was added.
    pub base: u16,
    /// Where to read an address from, in the indirect modes.
    pub pointer: u16,
    /// The value being changed, in read-modify-write instructions.
    pub value: u8,
    /// Set while an interrupt is being serviced in place of an instruction.
    pub servicing: Option<Interrupt>,
}

impl Default for Current {
    fn default() -> Self {
        Self {
            stage: Stage::FetchOpcode,
            opcode: Opcode::decode(0xEA),
            cycle: 0,
            address: 0,
            base: 0,
            pointer: 0,
            value: 0,
            servicing: None,
        }
    }
}

/// An NMOS 6502.
///
/// Every field is public. Read or change any of them between ticks and the
/// processor carries on from there. To move to a different address, prefer
/// [`jump_to`](Cpu::jump_to) over setting `pc`: it also drops any instruction
/// that is half finished.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Cpu {
    /// The accumulator, where arithmetic happens.
    pub a: u8,
    /// Index register X.
    pub x: u8,
    /// Index register Y.
    pub y: u8,
    /// The stack pointer. The stack lives at `$0100` to `$01FF`, and this
    /// holds the low byte of the next free slot.
    pub sp: u8,
    /// The program counter: the address of the next program byte.
    pub pc: u16,
    /// The status flags.
    pub flags: Flags,
    /// The instruction in progress.
    pub current: Current,

    /// Input line: true while something is asking for a maskable interrupt.
    /// It stays true until whatever set it clears it.
    pub irq: bool,
    /// Input line: a change from false to true triggers one interrupt.
    pub nmi: bool,
    /// Input line: while false, the processor waits on its next read. Other
    /// chips use this to pause it. Normally true.
    pub rdy: bool,

    /// An NMI has been triggered and not yet serviced.
    pub nmi_pending: bool,
    /// The NMI line as of the last cycle, for spotting changes.
    pub nmi_previous: bool,
    /// Whether an interrupt was due at the end of the last cycle. An
    /// instruction checks this as its final cycle begins.
    pub interrupt_due: bool,
    /// The same check as a branch saw it when it started. Branches need it
    /// because they don't look again if they stay on the same page.
    pub interrupt_due_at_branch: bool,

    /// Whether this processor can add and subtract in decimal. The NES's can't:
    /// its maker left that part out, though the decimal flag is still there.
    pub has_decimal: bool,

    /// Clock cycles since the processor was created.
    pub cycles: u64,
}

impl Default for Cpu {
    fn default() -> Self {
        Self::new()
    }
}

impl Cpu {
    /// A processor that has just been switched on. Its first 7 cycles are the
    /// reset sequence, which loads the program counter from `$FFFC`. Use
    /// [`jump_to`](Cpu::jump_to) to skip that and start anywhere.
    pub fn new() -> Self {
        let mut cpu = Self {
            a: 0,
            x: 0,
            y: 0,
            sp: 0,
            pc: 0,
            flags: Flags::default(),
            current: Current::default(),
            irq: false,
            nmi: false,
            rdy: true,
            nmi_pending: false,
            nmi_previous: false,
            interrupt_due: false,
            interrupt_due_at_branch: false,
            has_decimal: true,
            cycles: 0,
        };
        cpu.reset();
        cpu
    }

    /// Pull the reset line. The next 7 cycles run the reset sequence. A, X, Y
    /// and most flags keep their values, as on the real chip.
    pub fn reset(&mut self) {
        self.current = Current {
            servicing: Some(Interrupt::Reset),
            ..Current::default()
        };
        self.nmi_pending = false;
        self.interrupt_due = false;
    }

    /// Drop whatever is in progress and fetch the next opcode from `address`.
    /// Also frees a jammed processor.
    pub fn jump_to(&mut self, address: u16) {
        self.current = Current::default();
        self.interrupt_due = false;
        self.pc = address;
    }

    /// True between instructions: the next cycle begins a new one, or begins
    /// servicing an interrupt.
    pub fn is_between_instructions(&self) -> bool {
        self.current.stage == Stage::FetchOpcode
    }

    /// The address of the instruction about to begin. `None` in the middle of
    /// one, or when an interrupt goes first. This is the one to compare with a
    /// breakpoint.
    pub fn next_instruction(&self) -> Option<u16> {
        (self.is_between_instructions() && self.current.servicing.is_none()).then_some(self.pc)
    }

    /// True after a JAM opcode has locked up the processor.
    pub fn is_jammed(&self) -> bool {
        self.current.stage == Stage::Jammed
    }

    /// Run until the current instruction finishes, or for one whole
    /// instruction if between two. Returns the number of cycles taken.
    ///
    /// Servicing an interrupt counts as one step. Stops early if the processor
    /// jams, or is still paused by RDY after 256 cycles.
    pub fn step_instruction<B: Bus + ?Sized>(&mut self, bus: &mut B) -> u32 {
        for taken in 1..=256 {
            let done = self.tick(bus);
            if self.is_jammed() || (self.is_between_instructions() && !done.stalled) {
                return taken;
            }
        }
        256
    }

    /// What the next cycle will do on the bus. Changes nothing.
    pub fn next_access(&self) -> NextAccess {
        let current = &self.current;
        let stack = STACK | self.sp as u16;
        let [pc_low, pc_high] = self.pc.to_le_bytes();
        match current.stage {
            Stage::FetchOpcode
            | Stage::DiscardNext
            | Stage::Immediate
            | Stage::AddressLow
            | Stage::AddressHigh
            | Stage::PointerAddress
            | Stage::BranchOffset
            | Stage::BranchTaken
            | Stage::BranchFixPage
            | Stage::FinishReturn => NextAccess::read(self.pc),
            Stage::IndexZeroPage | Stage::Read => NextAccess::read(current.address),
            Stage::IndexPointer | Stage::PointerLow => NextAccess::read(current.pointer),
            // The high byte is never carried into, so a pointer at $12FF
            // takes its second byte from $1200.
            Stage::PointerHigh => {
                NextAccess::read(join(current.pointer as u8 as u16 + 1, current.pointer))
            }
            Stage::FixPage => NextAccess::read(join(current.address, current.base)),
            Stage::WriteBack => NextAccess::write(current.address, current.value),
            Stage::Write => self.store(),
            Stage::StackPeek
            | Stage::Pull
            | Stage::PullStatus
            | Stage::PullPcLow
            | Stage::PullPcHigh => NextAccess::read(stack),
            // Reset goes through the motions of an interrupt but reads the
            // stack instead of writing it.
            Stage::PushPcHigh | Stage::PushPcLow | Stage::PushStatus
                if current.servicing == Some(Interrupt::Reset) =>
            {
                NextAccess::read(stack)
            }
            Stage::PushPcHigh => NextAccess::write(stack, pc_high),
            Stage::PushPcLow => NextAccess::write(stack, pc_low),
            Stage::PushStatus if current.servicing.is_some() => {
                NextAccess::write(stack, self.flags.to_byte())
            }
            Stage::PushStatus => NextAccess::write(stack, self.flags.to_byte_with_break()),
            Stage::Push if current.opcode.mnemonic == Mnemonic::PHP => {
                NextAccess::write(stack, self.flags.to_byte_with_break())
            }
            Stage::Push => NextAccess::write(stack, self.a),
            Stage::VectorLow => NextAccess::read(current.pointer),
            Stage::VectorHigh => NextAccess::read(current.pointer.wrapping_add(1)),
            // A jamming chip twitches between these two before it settles.
            Stage::Jammed if matches!(current.cycle, 3 | 4) => NextAccess::read(0xFFFE),
            Stage::Jammed => NextAccess::read(0xFFFF),
        }
    }

    /// Run one clock cycle: one bus access, and whatever the processor does
    /// with it. Returns what happened on the bus.
    pub fn tick<B: Bus + ?Sized>(&mut self, bus: &mut B) -> BusCycle {
        let access = self.next_access();
        let value = match access.write {
            Some(value) => {
                bus.write(access.address, value);
                value
            }
            None => bus.read(access.address),
        };
        // RDY only pauses reads. A write in progress always completes.
        let stalled = !self.rdy && access.write.is_none();
        let done = BusCycle {
            cycle: self.cycles,
            address: access.address,
            value,
            is_write: access.write.is_some(),
            stage: self.current.stage,
            stalled,
            is_opcode_fetch: !stalled && self.next_instruction().is_some(),
            other: None,
        };
        self.cycles += 1;

        if !stalled {
            self.finish_stage(value);
        }
        self.look_at_interrupts();
        done
    }

    /// Look at the interrupt lines, which happens at the end of every cycle.
    /// [`tick`](Self::tick) does this for you. A machine whose chips can still
    /// change the lines after the processor's access, in the same cycle, should
    /// set them and call this again.
    pub fn look_at_interrupts(&mut self) {
        if self.nmi && !self.nmi_previous {
            self.nmi_pending = true;
        }
        self.nmi_previous = self.nmi;
        self.interrupt_due = self.nmi_pending || (self.irq && !self.flags.interrupt_disable);
    }

    /// Use the value from the bus and choose the next stage.
    fn finish_stage(&mut self, value: u8) {
        let Opcode { mnemonic, mode, .. } = self.current.opcode;
        let next = match self.current.stage {
            Stage::FetchOpcode => {
                if self.current.servicing.is_some() {
                    // Interrupts run the BRK sequence in place of the opcode
                    // that was just read.
                    self.current.opcode = Opcode::decode(0x00);
                } else {
                    self.current.opcode = Opcode::decode(value);
                    self.pc = self.pc.wrapping_add(1);
                }
                Some(first_stage(self.current.opcode))
            }
            Stage::DiscardNext => match mnemonic {
                Mnemonic::BRK => {
                    // BRK skips the byte after it. Interrupts skip nothing.
                    if self.current.servicing.is_none() {
                        self.pc = self.pc.wrapping_add(1);
                    }
                    Some(Stage::PushPcHigh)
                }
                Mnemonic::JAM => Some(Stage::Jammed),
                Mnemonic::PHA | Mnemonic::PHP => Some(Stage::Push),
                Mnemonic::PLA | Mnemonic::PLP | Mnemonic::RTI | Mnemonic::RTS => {
                    Some(Stage::StackPeek)
                }
                _ => {
                    self.run_implied(mnemonic);
                    None
                }
            },
            Stage::Immediate => {
                self.pc = self.pc.wrapping_add(1);
                self.run_read(mnemonic, value);
                None
            }

            Stage::AddressLow => {
                self.pc = self.pc.wrapping_add(1);
                self.current.address = value as u16;
                Some(match (mnemonic, mode) {
                    (Mnemonic::JSR, _) => Stage::StackPeek,
                    (_, Mode::ZeroPage) => access_stage(mnemonic),
                    (_, Mode::ZeroPageX | Mode::ZeroPageY) => Stage::IndexZeroPage,
                    _ => Stage::AddressHigh,
                })
            }
            Stage::AddressHigh => {
                self.current.address |= (value as u16) << 8;
                self.pc = self.pc.wrapping_add(1);
                match (mnemonic, mode) {
                    (Mnemonic::JMP, Mode::Indirect) => {
                        self.current.pointer = self.current.address;
                        Some(Stage::PointerLow)
                    }
                    (Mnemonic::JMP | Mnemonic::JSR, _) => {
                        self.pc = self.current.address;
                        None
                    }
                    (_, Mode::AbsoluteX) => Some(self.add_index(self.x)),
                    (_, Mode::AbsoluteY) => Some(self.add_index(self.y)),
                    _ => Some(access_stage(mnemonic)),
                }
            }
            Stage::IndexZeroPage => {
                let index = if mode == Mode::ZeroPageX {
                    self.x
                } else {
                    self.y
                };
                self.current.address = (self.current.address as u8).wrapping_add(index) as u16;
                Some(access_stage(mnemonic))
            }
            Stage::PointerAddress => {
                self.pc = self.pc.wrapping_add(1);
                self.current.pointer = value as u16;
                Some(if mode == Mode::IndirectX {
                    Stage::IndexPointer
                } else {
                    Stage::PointerLow
                })
            }
            Stage::IndexPointer => {
                self.current.pointer = (self.current.pointer as u8).wrapping_add(self.x) as u16;
                Some(Stage::PointerLow)
            }
            Stage::PointerLow => {
                self.current.address = value as u16;
                Some(Stage::PointerHigh)
            }
            Stage::PointerHigh => {
                self.current.address |= (value as u16) << 8;
                match mode {
                    Mode::Indirect => {
                        self.pc = self.current.address;
                        None
                    }
                    Mode::IndirectY => Some(self.add_index(self.y)),
                    _ => Some(access_stage(mnemonic)),
                }
            }
            Stage::FixPage => Some(access_stage(mnemonic)),

            Stage::Read if mnemonic.memory_use() == MemoryUse::Modify => {
                self.current.value = value;
                Some(Stage::WriteBack)
            }
            Stage::Read => {
                self.run_read(mnemonic, value);
                None
            }
            Stage::WriteBack => {
                self.current.value = self.modify(mnemonic, self.current.value);
                Some(Stage::Write)
            }
            Stage::Write => {
                if mnemonic == Mnemonic::TAS {
                    self.sp = self.a & self.x;
                }
                None
            }

            Stage::BranchOffset => {
                self.interrupt_due_at_branch = self.interrupt_due;
                self.pc = self.pc.wrapping_add(1);
                self.current.address = self.pc.wrapping_add_signed(value as i8 as i16);
                self.branch_taken(mnemonic).then_some(Stage::BranchTaken)
            }
            Stage::BranchTaken => {
                let target = self.current.address;
                self.pc = join(target, self.pc);
                if self.pc != target {
                    Some(Stage::BranchFixPage)
                } else {
                    // The chip doesn't look for interrupts again here.
                    self.interrupt_due = self.interrupt_due_at_branch;
                    None
                }
            }
            Stage::BranchFixPage => {
                self.pc = self.current.address;
                self.interrupt_due |= self.interrupt_due_at_branch;
                None
            }

            Stage::StackPeek if mnemonic == Mnemonic::JSR => Some(Stage::PushPcHigh),
            Stage::StackPeek => {
                self.sp = self.sp.wrapping_add(1);
                Some(match mnemonic {
                    Mnemonic::RTI => Stage::PullStatus,
                    Mnemonic::RTS => Stage::PullPcLow,
                    _ => Stage::Pull,
                })
            }
            Stage::Push => {
                self.sp = self.sp.wrapping_sub(1);
                None
            }
            Stage::Pull => {
                if mnemonic == Mnemonic::PLP {
                    self.flags = Flags::from_byte(value);
                } else {
                    self.a = value;
                    self.flags.set_nz(value);
                }
                None
            }
            Stage::PushPcHigh => {
                self.sp = self.sp.wrapping_sub(1);
                Some(Stage::PushPcLow)
            }
            Stage::PushPcLow => {
                self.sp = self.sp.wrapping_sub(1);
                if mnemonic == Mnemonic::JSR {
                    Some(Stage::AddressHigh)
                } else {
                    Some(Stage::PushStatus)
                }
            }
            Stage::PushStatus => {
                self.sp = self.sp.wrapping_sub(1);
                self.current.pointer = self.choose_vector();
                Some(Stage::VectorLow)
            }
            Stage::PullStatus => {
                self.sp = self.sp.wrapping_add(1);
                self.flags = Flags::from_byte(value);
                Some(Stage::PullPcLow)
            }
            Stage::PullPcLow => {
                self.sp = self.sp.wrapping_add(1);
                self.current.address = value as u16;
                Some(Stage::PullPcHigh)
            }
            Stage::PullPcHigh => {
                self.pc = self.current.address | (value as u16) << 8;
                (mnemonic == Mnemonic::RTS).then_some(Stage::FinishReturn)
            }
            Stage::FinishReturn => {
                self.pc = self.pc.wrapping_add(1);
                None
            }

            Stage::VectorLow => {
                self.flags.interrupt_disable = true;
                self.current.address = value as u16;
                Some(Stage::VectorHigh)
            }
            Stage::VectorHigh => {
                self.pc = self.current.address | (value as u16) << 8;
                // The handler's first instruction always runs before another
                // interrupt is looked at.
                self.interrupt_due = false;
                None
            }
            Stage::Jammed => Some(Stage::Jammed),
        };

        match next {
            Some(stage) => {
                self.current.stage = stage;
                self.current.cycle = self.current.cycle.saturating_add(1);
            }
            None => {
                self.current.stage = Stage::FetchOpcode;
                self.current.cycle = 0;
                self.current.servicing = match self.interrupt_due {
                    true if self.nmi_pending => Some(Interrupt::Nmi),
                    true => Some(Interrupt::Irq),
                    false => None,
                };
            }
        }
    }

    /// Add an index register to the address. If the instruction only reads and
    /// the high byte didn't change, the first try was right and there is
    /// nothing to fix.
    fn add_index(&mut self, index: u8) -> Stage {
        let current = &mut self.current;
        current.base = current.address;
        current.address = current.base.wrapping_add(index as u16);
        let same_page = current.address >> 8 == current.base >> 8;
        if same_page && current.opcode.mnemonic.memory_use() == MemoryUse::Read {
            Stage::Read
        } else {
            Stage::FixPage
        }
    }

    /// Which interrupt handler to use. An NMI that arrives early enough takes
    /// over a BRK or IRQ that is already under way.
    fn choose_vector(&mut self) -> u16 {
        if self.current.servicing == Some(Interrupt::Reset) {
            return RESET_VECTOR;
        }
        if core::mem::take(&mut self.nmi_pending) || self.current.servicing == Some(Interrupt::Nmi)
        {
            NMI_VECTOR
        } else {
            IRQ_VECTOR
        }
    }

    /// The final write of a store or read-modify-write instruction.
    fn store(&self) -> NextAccess {
        let value = match self.current.opcode.mnemonic {
            Mnemonic::STA => self.a,
            Mnemonic::STX => self.x,
            Mnemonic::STY => self.y,
            Mnemonic::SAX => self.a & self.x,
            Mnemonic::SHA | Mnemonic::TAS => return self.unstable_store(self.a & self.x),
            Mnemonic::SHX => return self.unstable_store(self.x),
            Mnemonic::SHY => return self.unstable_store(self.y),
            _ => self.current.value,
        };
        NextAccess::write(self.current.address, value)
    }

    /// These undocumented stores AND their value with the address's high byte
    /// plus one. If indexing crossed a page, the value also lands in the high
    /// byte of the address.
    fn unstable_store(&self, register: u8) -> NextAccess {
        let Current { address, base, .. } = self.current;
        let base_high = (base >> 8) as u8;
        let value = register & base_high.wrapping_add(1);
        let crossed = address >> 8 != base >> 8;
        let high = if crossed { value } else { base_high };
        NextAccess::write(u16::from_le_bytes([address as u8, high]), value)
    }
}

/// The low byte of one address with the high byte of another.
fn join(low: u16, high: u16) -> u16 {
    low & 0x00FF | high & 0xFF00
}

/// The stage after the opcode fetch.
fn first_stage(opcode: Opcode) -> Stage {
    match opcode.mode {
        Mode::Implied | Mode::Accumulator => Stage::DiscardNext,
        Mode::Immediate => Stage::Immediate,
        Mode::Relative => Stage::BranchOffset,
        Mode::IndirectX | Mode::IndirectY => Stage::PointerAddress,
        _ => Stage::AddressLow,
    }
}

/// The stage that first touches the final address.
fn access_stage(mnemonic: Mnemonic) -> Stage {
    match mnemonic.memory_use() {
        MemoryUse::Write => Stage::Write,
        _ => Stage::Read,
    }
}
