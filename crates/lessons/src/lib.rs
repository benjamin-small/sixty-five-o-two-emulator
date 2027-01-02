//! Lessons that someone takes on a running 6502 machine.
//!
//! A lesson is a Markdown file that reads well by itself. Each step asks for one thing, and has a
//! block that says how to know it was done. This crate reads those files, holds ours, and judges
//! steps by looking at the machine. What is on the screen is up to an app.
//!
//! ````
//! use emu6502_lessons::{Attempt, Lesson, Now, Place};
//! use emu6502_machine::{Debugger, FlatMachine, Machine};
//!
//! let lesson = Lesson::read("\
//! ## Change a number
//!
//! ```lesson
//! id: change-a-number
//! program: mine
//! view: inside
//! minutes: 1
//! ```
//!
//! ### Put 9 there
//!
//! Change `lives` to 9.
//!
//! ```step
//! do: poke lives 9
//! done: by hand lives = 9
//! ```
//!
//! That was all.
//! ")?;
//!
//! let mut machine = FlatMachine::with_program(0x0600, &[0xEA])?;
//! let debugger = Debugger::default();
//! // What only the app knows
//! let now = Now { running: false, speed: 1_000_000, real_speed: 1_000_000 };
//! let find = |name: &str| (name == "lives").then(|| Place::from(0x10));
//!
//! let mut attempt = Attempt::new(&lesson.steps[0].done);
//! assert!(!attempt.look(&machine, &debugger, now, find));
//! machine.poke(0x10, 9);
//! assert!(attempt.look(&machine, &debugger, now, find));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ````
#![no_std]

extern crate alloc;

mod attempt;
mod check;
mod lesson;
mod text;

pub use attempt::{Attempt, Now, Place, Watched};
pub use check::{Check, CheckError};
pub use emu6502_machine as machine;
pub use lesson::{Lesson, Step, TEXTS};
pub use text::{Paragraph, Span, TextError};
