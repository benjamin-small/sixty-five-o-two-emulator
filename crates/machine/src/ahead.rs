//! What is about to happen.

use alloc::vec::Vec;

use emu6502_cpu::{BusCycle, Cpu, Instruction, Interrupt, Mode, Stage};

/// What the next instruction will do. Get it with
/// [`Machine::look_ahead`](crate::Machine::look_ahead).
///
/// ```
/// use emu6502_machine::{FlatMachine, Machine};
///
/// // LDA #$05
/// let machine = FlatMachine::with_program(0x0600, &[0xA9, 0x05])?;
/// let ahead = machine.look_ahead();
/// assert_eq!(ahead.cpu.a, 5);
/// assert_eq!(ahead.cycles.len(), 2);
/// assert_eq!(machine.cpu.a, 0); // It hasn't happened yet.
/// # Ok::<(), emu6502_machine::LoadError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ahead {
    /// The instruction, or `None` if an interrupt comes first.
    pub instruction: Option<Instruction>,
    /// The interrupt that the processor will start to handle instead.
    pub interrupt: Option<Interrupt>,
    /// Everything that will happen on the bus, in order. Partway through an
    /// instruction, that is what is left of it.
    ///
    /// Cycles in which another chip holds the processor up are here too, marked
    /// [`stalled`](BusCycle::stalled).
    pub cycles: Vec<BusCycle>,
    /// The processor as it will be afterwards.
    pub cpu: Cpu,
}

impl Ahead {
    /// Whether it will jump to the address it names, or `None` if it isn't a
    /// branch.
    pub fn takes_branch(&self) -> Option<bool> {
        let is_branch = self.instruction?.opcode.mode == Mode::Relative;
        let is_jumping = |cycle: &BusCycle| {
            // Both only happen on the way there.
            matches!(cycle.stage, Stage::BranchTaken | Stage::BranchFixPage)
        };
        is_branch.then(|| self.cycles.iter().any(is_jumping))
    }
}
