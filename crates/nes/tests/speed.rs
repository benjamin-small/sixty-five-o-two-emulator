//! How fast it runs. Only a measurement, so it is left out unless asked for:
//!
//! ```sh
//! cargo test --release -p emu6502-nes --test speed -- --ignored --nocapture
//! ```

use std::time::Instant;

use emu6502_nes::cartridge::{Board, Cartridge, Mirroring};
use emu6502_nes::machine::Machine;
use emu6502_nes::{Nes, CYCLES_PER_SECOND};

/// Four voices at ordinary pitches.
const TUNE: [(u16, u8); 13] = [
    (0x4015, 0x0F),
    (0x4000, 0xBF),
    (0x4002, 0xFD),
    (0x4003, 0x00),
    (0x4004, 0x7F),
    (0x4006, 0x7C),
    (0x4007, 0x01),
    (0x4008, 0xFF),
    (0x400A, 0x80),
    (0x400B, 0x01),
    (0x400C, 0x35),
    (0x400E, 0x03),
    (0x400F, 0x00),
];

/// The same at the highest pitches there are, so that the level changes on
/// nearly every cycle.
const WORST: [(u16, u8); 10] = [
    (0x4001, 0x08),
    (0x4005, 0x08),
    (0x4002, 8),
    (0x4003, 0),
    (0x4006, 8),
    (0x4007, 0),
    (0x400A, 0),
    (0x400B, 0),
    (0x400C, 0x3F),
    (0x400E, 0),
];

#[test]
#[ignore = "a measurement"]
fn seconds_of_nes_time_in_a_second() {
    // Turn everything on, then go round in a loop. Every board starts with its last 8 KB in view,
    // at $E000.
    let mut program = vec![0; 0x8000];
    let code = [
        0x2C, 0x02, 0x20, 0x10, 0xFB, // BIT $2002, until the picture ends
        0x2C, 0x02, 0x20, 0x10, 0xFB, // and again
        0xA9, 0x1E, 0x8D, 0x01, 0x20, // LDA #$1E, STA $2001
        0xE6, 0x10, 0x9D, 0x00, 0x03, 0x4C, 0x0F, 0xE0, // INC, STA, JMP
    ];
    program[0x6000..][..code.len()].copy_from_slice(&code);
    program[0x7FFC..0x7FFE].copy_from_slice(&[0x00, 0xE0]);
    for (name, board) in [("NROM", 0), ("MMC1", 1), ("MMC3", 4), ("MMC5", 5)] {
        let board = Board::new(board).unwrap();
        let mut nes = Nes::new(Cartridge::new(
            board,
            program.clone(),
            vec![0x5A; 0x2000],
            Mirroring::Vertical,
        ));
        nes.run_cycles(CYCLES_PER_SECOND / 10);
        assert!(nes.ppu.is_showing());
        let measure = |nes: &mut Nes, what: &str| {
            let start = Instant::now();
            nes.run_cycles(CYCLES_PER_SECOND * 5);
            let speed = 5.0 / start.elapsed().as_secs_f64();
            println!("{name}, {what}: {speed:.1} times real time");
        };
        let write = |nes: &mut Nes, writes: &[(u16, u8)]| {
            for &(address, value) in writes {
                nes.bus_write(address, value);
            }
        };
        measure(&mut nes, "sound off");
        write(&mut nes, &TUNE);
        nes.sound.enabled = true;
        measure(&mut nes, "four voices");
        write(&mut nes, &WORST);
        measure(&mut nes, "the worst there is");
    }
}
