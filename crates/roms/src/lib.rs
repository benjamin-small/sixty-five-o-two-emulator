//! The system software, games and BASIC this project is allowed to ship.
//!
//! The MEGA65 Open ROMs are a free replacement for Commodore's own, which are
//! still under copyright. Their license and exact source are in the
//! `open-roms` folder next to this code. They are kept apart from the emulator
//! so that you can leave them out, or use others.
//!
//! ```
//! use emu6502_c64::C64;
//!
//! let mut c64 = C64::new(emu6502_roms::open_roms());
//! c64.wait_for_prompt();
//! assert!(c64.text().iter().any(|row| row.starts_with("READY.")));
//! ```
//!
//! The games are our own, and [`MICROSOFT_BASIC`] is adapted from Microsoft's, under
//! its MIT license. [`PROGRAMS`] lists them all, ready to load:
//!
//! ```
//! use emu6502_c64::{Machine, Roms, C64};
//! use emu6502_roms::{PELLET_EATER, PROGRAMS};
//!
//! for program in PROGRAMS {
//!     println!("{}: {}", program.name, program.description);
//! }
//!
//! // It brings everything it needs, so it runs without the system ROMs too.
//! let mut c64 = C64::new(Roms::default());
//! c64.load_program(PELLET_EATER.file)?;
//! for _ in 0..100 {
//!     c64.run_frame(|_| false);
//! }
//!
//! // Look at the game's own variables by name.
//! let lives = PELLET_EATER.address_of("lives").unwrap();
//! assert_eq!(c64.peek(lives), 3);
//! # Ok::<(), emu6502_c64::ProgramError>(())
//! ```
//!
//! [`dos`] has programs for a PC with DOS.
//!
//! [`source`] has what each of them was made from, line by line.
#![no_std]

pub mod dos;
mod programs;
pub mod source;

use emu6502_c64::Roms;

pub use programs::{
    Computer, Controls, Name, Program, DEEP_ROOTS, KOI_POND, MICROSOFT_BASIC, NIGHT_TRAIN,
    PELLET_EATER, PROGRAMS, STAINED_GLASS, TURNIP_PATROL,
};

/// The Open ROMs KERNAL: the routines programs call for input and output.
pub static KERNAL: &[u8; 0x2000] = include_bytes!("../open-roms/kernal_generic.rom");
/// The Open ROMs BASIC. It cannot do much yet, but the KERNAL needs it. To write
/// programs, load [`MICROSOFT_BASIC`].
pub static BASIC: &[u8; 0x2000] = include_bytes!("../open-roms/basic_generic.rom");
/// The Open ROMs character set: the shapes of the letters.
pub static CHARACTERS: &[u8; 0x1000] = include_bytes!("../open-roms/chargen_openroms.rom");

/// The whole Open ROMs set, ready to hand to a C64.
pub fn open_roms() -> Roms {
    Roms {
        kernal: Some(KERNAL.to_vec()),
        basic: Some(BASIC.to_vec()),
        characters: Some(CHARACTERS.to_vec()),
    }
}
