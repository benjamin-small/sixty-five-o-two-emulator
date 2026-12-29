//! Small cartridges for tests.
#![allow(dead_code)]

use emu6502_nes::cartridge::{Board, Cartridge, Mirroring};
use emu6502_nes::machine::cpu::Stage;
use emu6502_nes::machine::Machine;
use emu6502_nes::Nes;

/// A cartridge whose program banks each begin with their own number, and whose
/// shape banks are filled with theirs.
pub fn numbered(mapper: u16, program_kb: usize, picture_kb: usize) -> Cartridge {
    let board = Board::new(mapper).expect("a board we have");
    let fill = |kb: usize, size: usize| -> Vec<u8> {
        (0..kb * 1024).map(|at| (at / size) as u8).collect()
    };
    let program = fill(program_kb, board.program_bank_size());
    let shapes = fill(picture_kb, board.picture_bank_size());
    Cartridge::new(board, program, shapes, Mirroring::Vertical)
}

/// An NES that is about to run a program at $8000, which its interrupts leave
/// alone.
pub fn running(program: &[u8]) -> Nes {
    let mut rom = vec![0xEA; 0x8000];
    rom[..program.len()].copy_from_slice(program);
    rom[0x7000] = 0x40; // RTI
    rom[0x7FFA..].copy_from_slice(&[0x00, 0xF0, 0x00, 0x80, 0x00, 0xF0]);
    let board = Board::new(0).expect("a board we have");
    let mut nes = Nes::new(Cartridge::new(
        board,
        rom,
        vec![0; 0x2000],
        Mirroring::Vertical,
    ));
    nes.step_instruction();
    assert_eq!(
        (nes.cpu.pc, nes.cpu.current.stage),
        (0x8000, Stage::FetchOpcode)
    );
    nes
}

/// The banks the processor sees from $8000.
pub fn program_banks(cartridge: &Cartridge) -> Vec<usize> {
    let windows = cartridge.program_windows();
    let program = windows.iter().filter(|window| window.start >= 0x8000);
    program.map(|window| window.bank).collect()
}

/// The banks the video chip sees.
pub fn picture_banks(cartridge: &Cartridge) -> Vec<usize> {
    cartridge
        .picture_windows()
        .iter()
        .map(|window| window.bank)
        .collect()
}
