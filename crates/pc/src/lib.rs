//! A PC that runs DOS programs, whose internals are open to the app using it.
//!
//! Load a `.COM` or `.EXE` file into a [`Pc`] and run it:
//!
//! ```
//! use emu6502_pc::{Event, Name, Pc, Stop};
//!
//! // MOV AH,9; MOV DX,0109; INT 21; INT 20; then the text
//! let program = b"\xB4\x09\xBA\x09\x01\xCD\x21\xCD\x20Hello from DOS$";
//! let mut pc = Pc::default();
//! pc.load(Name::parse("hello.com").unwrap(), program, "")?;
//! assert_eq!(pc.run(1_000), Some(Event::Stopped(Stop::Finished { code: 0 })));
//! assert_eq!(pc.printed.to_vec(), b"Hello from DOS");
//! # Ok::<(), emu6502_pc::LoadError>(())
//! ```
//!
//! Programs ask DOS for things with `INT 21h`. There is no DOS in the PC's memory: when the
//! processor gets to where it would be, the PC does what was asked, in Rust. The routines still
//! have addresses, so a program can put its own in front of one. [`Request`] has names for them.
//!
//! The library never opens a file. A program can only use what an app puts on the [`Drive`], and
//! what it changes stays there:
//!
//! ```
//! use emu6502_pc::{Drive, Name};
//!
//! let mut drive = Drive::default();
//! let name = Name::parse("notes.txt").unwrap();
//! drive.add(name, b"first line\r\n");
//! assert_eq!(drive.file(name).unwrap().contents.len(), 12);
//! ```
//!
//! Pause when something happens, step around routines, and go back, with a [`Debugger`] and a
//! [`History`]:
//!
//! ```
//! use emu6502_pc::{Breakpoint, Debugger, History, Name, Pause, Pc};
//!
//! # let program = b"\xB4\x09\xBA\x09\x01\xCD\x21\xCD\x20Hello from DOS$";
//! # let mut pc = Pc::default();
//! # pc.load(Name::parse("hello.com").unwrap(), program, "")?;
//! let (mut debugger, mut history) = (Debugger::default(), History::default());
//! debugger.add(Breakpoint::for_dos(Some(0x09)));
//! let (_, pause) = history.run(&mut debugger, &mut pc, 1_000);
//! let Pause::Asked { request, .. } = pause else { panic!() };
//! assert_eq!(request.describe(&pc), "print text: \"Hello from DOS\"");
//!
//! debugger.step_over(&mut pc, 1_000);
//! assert_eq!(pc.printed.len(), 14);
//! history.back(&mut debugger, &mut pc, 2); // the answer, and the INT
//! assert_eq!(pc.printed.len(), 0);
//! # Ok::<(), emu6502_pc::LoadError>(())
//! ```
//!
//! Press keys as a person would, and look at the screen:
//!
//! ```
//! use emu6502_pc::{Key, Name, Pc};
//!
//! // Wait for a key, and draw a dot in its color: MOV AX,13; INT 10; XOR AX,AX; INT 16;
//! // MOV AH,0C; XOR CX,CX; XOR DX,DX; INT 10; JMP to itself
//! let program = b"\xB8\x13\0\xCD\x10\x31\xC0\xCD\x16\xB4\x0C\x31\xC9\x31\xD2\xCD\x10\xEB\xFE";
//! let mut pc = Pc::default();
//! pc.keyboard.is_live = true;
//! pc.load(Name::parse("dot.com").unwrap(), program, "")?;
//! pc.run(pc.ticks_per_second);
//! pc.press(Key::A);
//! pc.run(pc.ticks_per_second / 10);
//! let picture = pc.picture();
//! assert_eq!((picture.width, picture.height), (320, 200));
//! assert_eq!(picture.dots[0], b'a');
//! # Ok::<(), emu6502_pc::LoadError>(())
//! ```
//!
//! This crate is `no_std` on purpose: it cannot open files, read a clock, or start threads. Apps
//! do those things and hand the data in. So the same start always gives the same result.
#![no_std]

extern crate alloc;

mod address;
mod ahead;
mod around;
mod bios;
mod board;
mod clock;
mod condition;
mod debugger;
mod dos;
mod drive;
mod history;
mod interrupts;
mod keyboard;
mod load;
mod memory;
mod pages;
mod pc;
mod remembered;
mod request;
pub mod text;
mod timer;
pub mod video;
mod wide;

pub use address::Address;
pub use ahead::Ahead;
pub use around::Row;
pub use bios::Bios;
pub use clock::DateTime;
pub use condition::{Comparison, Condition, ConditionError, Subject};
pub use debugger::{
    Asked, Breakpoint, Call, CallKind, Cause, Debugger, Goal, Pause, Ran, Touch, When, MOST_RAN,
};
pub use dos::{Dos, DosError, Kind, OpenFile, Piece};
pub use drive::{Drive, File, Name};
pub use emu6502_x86 as x86;
pub use history::{History, Moment};
pub use interrupts::{Interrupts, Setup};
pub use keyboard::{Key, Keyboard};
pub use load::{LoadError, Loaded};
pub use memory::{Access, Memory, MEMORY};
pub use pages::Pages;
pub use pc::{Event, Pc, Region, Stop, BIOS_SEGMENT};
pub use request::Request;
pub use timer::{Channel, Timer, COUNTS_PER_SECOND};
pub use video::{Picture, Video};
pub use wide::{is_32_bit, WideStart};
