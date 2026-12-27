//! The system software this project is allowed to ship.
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
#![no_std]

use emu6502_c64::Roms;

/// The Open ROMs KERNAL: the routines programs call for input and output.
pub static KERNAL: &[u8; 0x2000] = include_bytes!("../open-roms/kernal_generic.rom");
/// The Open ROMs BASIC. It cannot do much yet, but the KERNAL needs it.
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
