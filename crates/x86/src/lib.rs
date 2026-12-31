//! The processor of a PC, a 386, whose internals are open to the app using it.
//!
//! Give a [`Cpu`] some memory (anything that implements [`Bus`]) and call
//! [`Cpu::tick`]. Each call is one instruction, or one round of an instruction that
//! repeats. Every register and flag can be read or changed between ticks.
//!
//! ```
//! use emu6502_x86::Cpu;
//!
//! // MOV AX,1234, then INC AX
//! let mut memory = vec![0u8; 0x100000];
//! memory[0x10000..0x10004].copy_from_slice(&[0xB8, 0x34, 0x12, 0x40]);
//!
//! let mut cpu = Cpu::new();
//! cpu.jump_to(0x1000, 0x0000);
//! cpu.tick(&mut memory);
//! assert_eq!(cpu.ax(), 0x1234);
//!
//! cpu.set_ax(41); // reach in and change it
//! cpu.tick(&mut memory);
//! assert_eq!(cpu.ax(), 42);
//! ```
//!
//! It runs in **real mode**, the way every PC starts: a program names a place with two
//! numbers, a segment and an offset, and the address is `segment * 16 + offset`.
//!
//! This crate is `no_std` on purpose: it cannot open files, read a clock, or
//! start threads. Apps do those things and hand the data in.
#![no_std]

extern crate alloc;

mod arithmetic;
mod bus;
mod cpu;
mod execute;
mod flags;
mod instruction;
mod opcode;

pub use bus::Bus;
pub use cpu::{Cpu, Fault, Segment, Stop, Table, Tick};
pub use flags::Flags;
pub use instruction::{disassemble, Instruction, Memory, Operand, Repeat, Size};
pub use opcode::{Condition, Entry, Mnemonic, Place, Width, REGISTER_NAMES, SEGMENT_NAMES};
