//! A cycle-accurate NMOS 6502 whose internals are open to the app using it.
//!
//! Give a [`Cpu`] some memory (anything that implements [`Bus`]) and call
//! [`Cpu::tick`]. Each call is one clock cycle and one bus access. Every
//! register, flag and detail of the instruction in progress is a public field
//! you can read or change between ticks.
//!
//! ```
//! use emu6502_cpu::Cpu;
//!
//! // LDA #$05, then STA $10
//! let mut memory = vec![0u8; 0x10000];
//! memory[0x0600..0x0604].copy_from_slice(&[0xA9, 0x05, 0x85, 0x10]);
//!
//! let mut cpu = Cpu::new();
//! cpu.jump_to(0x0600);
//! cpu.step_instruction(&mut memory);
//! assert_eq!(cpu.a, 5);
//!
//! cpu.a = 42; // reach in and change it
//! cpu.step_instruction(&mut memory);
//! assert_eq!(memory[0x10], 42);
//! ```
//!
//! This crate is `no_std` on purpose: it cannot open files, read a clock, or
//! start threads. Apps do those things and hand the data in.
#![no_std]

extern crate alloc;

mod alu;
mod bus;
mod cpu;
mod disasm;
mod flags;
mod opcode;

pub use bus::{Bus, BusCycle, NextAccess, OtherAccess};
pub use cpu::{Cpu, Current, Interrupt, Stage};
pub use disasm::{disassemble, Instruction};
pub use flags::Flags;
pub use opcode::{MemoryUse, Mnemonic, Mode, Opcode};
