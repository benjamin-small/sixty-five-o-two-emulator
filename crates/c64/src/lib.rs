//! An emulated Commodore 64, stepped one clock cycle at a time.
//!
//! [`C64`] is a [`Machine`], so everything that works on the flat machine
//! works here: stepping, breakpoints, `peek` and `poke`, saving with
//! `clone()`. On top of that it has a screen, a keyboard and two joysticks,
//! and every chip is a public field you can read and change.
//!
//! Run a program and look at the picture:
//!
//! ```
//! use emu6502_c64::{Machine, Roms, C64};
//!
//! // Loads at $C000: INC $D020 (the border color), then JMP to itself
//! let program = [0x00, 0xC0, 0xEE, 0x20, 0xD0, 0x4C, 0x03, 0xC0];
//!
//! // This program needs no ROMs. For ones that do, see `emu6502_roms`.
//! let mut c64 = C64::new(Roms::default());
//! c64.load_program(&program)?;
//! c64.run_frame(|_| false);
//! c64.run_frame(|_| false);
//!
//! let screen = c64.screen().unwrap();
//! let top_left = screen.pixels[0];
//! assert_eq!(top_left, 1);
//! assert_eq!(screen.palette[top_left as usize], [255, 255, 255]);
//! # Ok::<(), emu6502_c64::ProgramError>(())
//! ```
//!
//! Hold a key down for a frame, or push a joystick:
//!
//! ```
//! # use emu6502_c64::{Key, Machine, Roms, C64};
//! # let mut c64 = C64::new(Roms::default());
//! c64.keyboard.press(Key::Space);
//! c64.run_frame(|_| false);
//! c64.keyboard.release(Key::Space);
//! c64.joystick2.left = true;
//! ```
//!
//! Sound is not emulated yet. Programs that use it still run, and
//! [`C64::unsupported`] says that they tried to.
#![no_std]

extern crate alloc;

mod c64;
mod cia;
mod keyboard;
mod memory;
mod program;
mod records;
mod sprites;
mod text;
mod vic;

pub use c64::{Sid, Unsupported, C64, CYCLES_PER_SECOND};
pub use cia::{Cia, Clock, Time, Timer, TimerInput};
pub use emu6502_machine as machine;
pub use emu6502_machine::{Machine, Screen, Stop};
pub use keyboard::{Joystick, Key, Keyboard};
pub use memory::{ProcessorPort, Roms, Shown};
pub use program::ProgramError;
pub use records::{LineCycle, Purpose, SpriteShown, VideoRead};
pub use sprites::Sprite;
pub use text::character;
pub use vic::{Cell, Vic, VideoMemory, CYCLES_PER_LINE, HEIGHT, LINES, PALETTE, WIDTH};
