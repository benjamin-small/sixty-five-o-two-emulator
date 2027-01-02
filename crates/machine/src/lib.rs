//! The interface apps use to run, inspect and edit a 6502 machine.
//!
//! [`Machine`] is the same for every machine, whatever hardware it models.
//! [`FlatMachine`] is the simplest one: a processor and 64K of memory.
//!
//! Step a program and print the registers:
//!
//! ```
//! use emu6502_machine::{FlatMachine, Machine};
//!
//! // LDX #$03, then DEX, then BNE back to DEX, then BRK
//! let mut machine = FlatMachine::with_program(0x0600, &[0xA2, 0x03, 0xCA, 0xD0, 0xFD, 0x00])?;
//! while machine.peek(machine.cpu.pc) != 0x00 {
//!     println!("{}   X = {}", machine.disassemble(machine.cpu.pc), machine.cpu.x);
//!     machine.step_instruction();
//! }
//! assert_eq!(machine.cpu.x, 0);
//! # Ok::<(), emu6502_machine::LoadError>(())
//! ```
//!
//! Change a register while it runs. Here the loop would count down from 3, but
//! we stop it and make it start again from 100:
//!
//! ```
//! # use emu6502_machine::{FlatMachine, Machine, Stop};
//! # let mut machine = FlatMachine::with_program(0x0600, &[0xA2, 0x03, 0xCA, 0xD0, 0xFD, 0x00])?;
//! let stop = machine.run_until(1_000, |m| m.cpu.next_instruction() == Some(0x0602));
//! assert_eq!(stop, Stop::Condition);
//! machine.cpu.x = 100;
//!
//! machine.run_until(1_000, |m| m.cpu.next_instruction() == Some(0x0605));
//! assert_eq!(machine.activity.fetches[0x0602], 100);
//! # Ok::<(), emu6502_machine::LoadError>(())
//! ```
//!
//! Save and go back:
//!
//! ```
//! # use emu6502_machine::{FlatMachine, Machine};
//! # let mut machine = FlatMachine::with_program(0x0600, &[0xE8, 0xE8])?;
//! let before = machine.clone();
//! machine.step_instruction();
//! assert_eq!(machine.cpu.x, 1);
//! machine = before;
//! assert_eq!(machine.cpu.x, 0);
//! # Ok::<(), emu6502_machine::LoadError>(())
//! ```
//!
//! Pause when something happens, and step around routines, with a
//! [`Debugger`]:
//!
//! ```
//! # use emu6502_machine::{FlatMachine, Machine};
//! use emu6502_machine::{Breakpoint, Condition, Debugger, Pause, When};
//!
//! # let mut machine = FlatMachine::with_program(0x0600, &[0xA2, 0x03, 0xCA, 0xD0, 0xFD, 0x00])?;
//! let mut debugger = Debugger::default();
//! debugger.add(Breakpoint {
//!     condition: Some(Condition::parse("x = 1", |_| None).unwrap()),
//!     ..Breakpoint::new(0x0602, When::Run)
//! });
//! let (_, pause) = debugger.run(&mut machine, 1_000);
//! assert_eq!(pause, Pause::Reached { breakpoint: 0, address: 0x0602 });
//! assert_eq!(machine.cpu.x, 1);
//! # Ok::<(), emu6502_machine::LoadError>(())
//! ```
//!
//! Find out what the next instruction will do, before it does:
//!
//! ```
//! # use emu6502_machine::{FlatMachine, Machine};
//! # let machine = FlatMachine::with_program(0x0600, &[0xA2, 0x03, 0xCA, 0xD0, 0xFD, 0x00])?;
//! let ahead = machine.look_ahead();
//! assert_eq!(ahead.cpu.x, 3);
//! assert_eq!(machine.cpu.x, 0);
//! # Ok::<(), emu6502_machine::LoadError>(())
//! ```
//!
//! Go back through what ran, with a [`History`]:
//!
//! ```
//! # use emu6502_machine::{Debugger, FlatMachine, History, Machine};
//! # let mut machine = FlatMachine::with_program(0x0600, &[0xA2, 0x03, 0xCA, 0xD0, 0xFD, 0x00])?;
//! let mut debugger = Debugger::default();
//! let mut history = History::default();
//! history.run(&mut debugger, &mut machine, 4); // LDX, then DEX
//! assert_eq!(machine.cpu.x, 2);
//! history.back(&mut debugger, &mut machine, 1);
//! assert_eq!(machine.cpu.x, 3);
//! # Ok::<(), emu6502_machine::LoadError>(())
//! ```
#![no_std]

extern crate alloc;

mod activity;
mod ahead;
mod blocks;
mod code;
mod condition;
mod debugger;
mod flat;
mod history;
mod machine;
mod notes;
mod register;
mod sound;

pub use activity::Activity;
pub use ahead::Ahead;
pub use blocks::{Block, Way, WayKind};
pub use code::{ByteKind, CodeMap, Use, UseKind};
pub use condition::{Comparison, Condition, ConditionError, Subject};
pub use debugger::{Breakpoint, Call, CallKind, Cause, Debugger, Goal, Pause, Touch, When};
pub use emu6502_cpu as cpu;
pub use flat::FlatMachine;
pub use history::{History, Moment};
pub use machine::{LoadError, Machine, Region, Screen, Stop, LONGEST_STEP};
pub use notes::{check_name, NameError, Note, NoteKind, Notes, NotesError};
pub use register::Register;
pub use sound::{ChipFilter, Cut, Filter, Levels, RegisterWrite, Sound, SoundVoice, MOST_VOICES};
