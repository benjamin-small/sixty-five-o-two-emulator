//! An emulated NES, stepped one clock cycle at a time.
//!
//! It has the same processor as a Commodore 64, but for one missing feature, and
//! nearly everything else is different. The picture is made by a chip with its
//! own memory, which the processor can only reach through a small window. And
//! part of the machine comes in the box with each game: see [`cartridge`].
//!
//! ```
//! use emu6502_machine::Machine;
//! use emu6502_nes::cartridge::{Board, Cartridge, Mirroring};
//! use emu6502_nes::Nes;
//!
//! // Two banks of 16 KB. The second is always at $C000, and has the program:
//! // LDA #1, then STA $8000, which asks for bank 1 at $8000 as well.
//! let mut program = vec![0; 0x8000];
//! program[0x4000..0x4005].copy_from_slice(&[0xA9, 0x01, 0x8D, 0x00, 0x80]);
//! program[0x7FFC..0x7FFE].copy_from_slice(&[0x00, 0xC0]);
//! let board = Board::Uxrom { bank: 0 };
//! let mut nes = Nes::new(Cartridge::new(board, program, vec![], Mirroring::Vertical));
//!
//! assert_eq!(nes.program_windows()[0].bank, 0);
//! for _ in 0..3 {
//!     nes.step_instruction(); // the reset, then the two instructions
//! }
//! assert_eq!(nes.program_windows()[0].bank, 1);
//! assert_eq!(nes.cartridge.switches[0].instruction, 0xC002);
//! ```
#![no_std]

extern crate alloc;

pub mod apu;
pub mod cartridge;
mod controller;
mod nes;
mod palette;
pub mod ppu;
mod regions;

pub use controller::{Buttons, Controller};
pub use emu6502_machine as machine;
pub use nes::{Copier, Nes, Unsupported, CYCLES_PER_SECOND};
pub use palette::PALETTE;
