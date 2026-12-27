//! The simplest machine: a processor and 64K of plain memory.

use alloc::vec;
use alloc::vec::Vec;

use emu6502_cpu::{Bus, BusCycle, Cpu};

use crate::{Activity, LoadError, Machine, Region};

const REGIONS: [Region; 4] = [
    Region {
        name: "Zero page",
        start: 0x0000,
        end: 0x00FF,
    },
    Region {
        name: "Stack",
        start: 0x0100,
        end: 0x01FF,
    },
    Region {
        name: "Memory",
        start: 0x0200,
        end: 0xFFF9,
    },
    Region {
        name: "Vectors",
        start: 0xFFFA,
        end: 0xFFFF,
    },
];

/// A processor with 64K of memory and nothing else.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlatMachine {
    /// The processor.
    pub cpu: Cpu,
    /// All 65,536 bytes of memory.
    pub memory: Vec<u8>,
    /// What the processor has been touching.
    pub activity: Activity,
}

impl Default for FlatMachine {
    fn default() -> Self {
        Self::new()
    }
}

impl FlatMachine {
    /// A machine with empty memory, about to run its reset sequence.
    pub fn new() -> Self {
        Self {
            cpu: Cpu::new(),
            memory: vec![0; 0x10000],
            activity: Activity::default(),
        }
    }

    /// A machine with a program loaded and about to run its first instruction.
    /// The stack starts empty.
    pub fn with_program(address: u16, program: &[u8]) -> Result<Self, LoadError> {
        let mut machine = Self::new();
        machine.load(address, program)?;
        machine.cpu.jump_to(address);
        machine.cpu.sp = 0xFF;
        Ok(machine)
    }
}

impl Machine for FlatMachine {
    fn cpu(&self) -> &Cpu {
        &self.cpu
    }

    fn cpu_mut(&mut self) -> &mut Cpu {
        &mut self.cpu
    }

    fn tick(&mut self) -> BusCycle {
        let cycle = self.cpu.tick(&mut self.memory);
        self.activity.record(cycle);
        cycle
    }

    fn reset(&mut self) {
        self.cpu.reset();
    }

    fn peek(&self, address: u16) -> u8 {
        self.memory.get(address as usize).copied().unwrap_or(0)
    }

    fn poke(&mut self, address: u16, value: u8) {
        self.memory.write(address, value);
    }

    fn bus_read(&mut self, address: u16) -> u8 {
        self.memory.read(address)
    }

    fn bus_write(&mut self, address: u16, value: u8) {
        self.memory.write(address, value);
    }

    fn regions(&self) -> &[Region] {
        &REGIONS
    }

    fn activity(&self) -> &Activity {
        &self.activity
    }

    fn activity_mut(&mut self) -> &mut Activity {
        &mut self.activity
    }
}
