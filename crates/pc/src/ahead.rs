//! What is about to happen.

use alloc::vec::Vec;

use emu6502_x86::{Cpu, Instruction, Mnemonic};

use crate::{Access, Event, Pc, Request};

/// What the next tick will do. Get it with [`Pc::look_ahead`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ahead {
    /// The instruction.
    pub instruction: Instruction,
    /// What it asks DOS or the BIOS for. The answer comes with the tick after it.
    pub request: Option<Request>,
    /// How it will go.
    pub event: Event,
    /// Every byte that will be read or written, in order, apart from the instruction itself. For
    /// one that repeats, this is its next round.
    pub accesses: Vec<Access>,
    /// The processor as it will be afterwards.
    pub cpu: Cpu,
}

impl Ahead {
    /// Whether it will jump to the address it names, or `None` if that doesn't depend on
    /// anything.
    pub fn takes_branch(&self) -> Option<bool> {
        use Mnemonic::*;
        let depends = matches!(
            self.instruction.mnemonic,
            JumpIf(_) | JumpIfCxZero | Loop | LoopWhileEqual | LoopWhileNotEqual
        );
        depends.then(|| self.cpu.ip != self.instruction.next_address())
    }
}

impl Pc {
    /// Find out what the next tick will do, without doing it.
    ///
    /// ```
    /// use emu6502_pc::{Name, Pc};
    ///
    /// // MOV [0200],AX
    /// let mut pc = Pc::default();
    /// pc.load(Name::parse("store.com").unwrap(), &[0xA3, 0x00, 0x02], "")?;
    /// pc.cpu.set_ax(0x1234);
    /// let ahead = pc.look_ahead();
    /// let bytes: Vec<u8> = ahead.accesses.iter().map(|access| access.to).collect();
    /// assert_eq!(bytes, [0x34, 0x12]);
    /// assert_eq!(pc.memory.peek(0x7420 + 0x200), 0); // It hasn't happened yet.
    /// # Ok::<(), emu6502_pc::LoadError>(())
    /// ```
    pub fn look_ahead(&self) -> Ahead {
        let mut later = self.clone();
        later.memory.notes = Some(Vec::new());
        let event = later.tick();
        Ahead {
            instruction: self.next_instruction(),
            request: self.next_request(),
            event,
            accesses: later.memory.notes.take().unwrap_or_default(),
            cpu: later.cpu,
        }
    }
}
