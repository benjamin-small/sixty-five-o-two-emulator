//! How fast it runs. Only a measurement, so it is left out unless asked for:
//!
//! ```sh
//! cargo test --release -p emu6502-nes --test speed -- --ignored --nocapture
//! ```

use std::time::Instant;

use emu6502_nes::cartridge::{Board, Cartridge, Mirroring};
use emu6502_nes::machine::Machine;
use emu6502_nes::{Nes, CYCLES_PER_SECOND};

#[test]
#[ignore = "a measurement"]
fn seconds_of_nes_time_in_a_second() {
    // Turn everything on, then go round in a loop.
    let mut program = vec![0; 0x8000];
    let code = [
        0x2C, 0x02, 0x20, 0x10, 0xFB, // BIT $2002, until the picture ends
        0x2C, 0x02, 0x20, 0x10, 0xFB, // and again
        0xA9, 0x1E, 0x8D, 0x01, 0x20, // LDA #$1E, STA $2001
        0xE6, 0x10, 0x9D, 0x00, 0x03, 0x4C, 0x0F, 0x80, // INC, STA, JMP
    ];
    program[..code.len()].copy_from_slice(&code);
    program[0x7FFC..0x7FFE].copy_from_slice(&[0x00, 0x80]);
    for (name, board) in [("NROM", 0), ("MMC1", 1), ("MMC3", 4)] {
        let board = Board::new(board).unwrap();
        let mut nes = Nes::new(Cartridge::new(
            board,
            program.clone(),
            vec![0x5A; 0x2000],
            Mirroring::Vertical,
        ));
        nes.run_cycles(CYCLES_PER_SECOND / 10);
        assert!(nes.ppu.is_showing());
        let start = Instant::now();
        nes.run_cycles(CYCLES_PER_SECOND * 5);
        println!(
            "{name}: {:.1} times real time",
            5.0 / start.elapsed().as_secs_f64()
        );
    }
}
