//! Reading `.nes` files.

use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt;

use super::{Board, Cartridge, Mirroring, KB};

const HEADER: usize = 16;
const TRAINER: usize = 512;
const TOO_BIG: FileError = FileError::ImpossibleSize;

/// Why a file can't be used as a cartridge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileError {
    /// It doesn't start the way every `.nes` file does.
    NotACartridge,
    /// It ends before everything it promises.
    TooShort {
        /// How many bytes it should have.
        expected: usize,
        /// How many it has.
        actual: usize,
    },
    /// It has no program in it.
    NoProgram,
    /// It claims to be larger than any computer could hold, so it is damaged.
    ImpossibleSize,
    /// It is for a board that isn't emulated.
    UnknownBoard {
        /// The board's mapper number.
        mapper: u16,
    },
}

impl fmt::Display for FileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FileError::NotACartridge => write!(f, "it is not an NES cartridge file"),
            FileError::TooShort { expected, actual } => write!(
                f,
                "it is cut short: it should have {expected} bytes and has {actual}"
            ),
            FileError::NoProgram => write!(f, "it has no program in it"),
            FileError::ImpossibleSize => write!(
                f,
                "it is damaged: it claims to be larger than any computer could hold"
            ),
            FileError::UnknownBoard { mapper } => write!(
                f,
                "its cartridge has a board that isn't emulated yet (mapper {mapper})"
            ),
        }
    }
}

impl core::error::Error for FileError {}

impl Cartridge {
    /// Read the contents of a `.nes` file, in the original format or NES 2.0.
    pub fn from_file(file: &[u8]) -> Result<Self, FileError> {
        let Some((header, contents)) = file.split_at_checked(HEADER) else {
            return Err(FileError::NotACartridge);
        };
        if &header[..4] != b"NES\x1A" {
            return Err(FileError::NotACartridge);
        }
        let is_2_0 = header[7] & 0x0C == 0x08;
        // Old tools wrote their names over the end of the header, including
        // half of the board's number.
        let has_junk = !is_2_0 && header[12..].iter().any(|&byte| byte != 0);

        let mut mapper = header[6] as u16 >> 4;
        if !has_junk {
            mapper |= header[7] as u16 & 0xF0;
        }
        let (mut prg_len, mut chr_len) =
            (header[4] as usize * 16 * KB, header[5] as usize * 8 * KB);
        let (prg_ram, chr_ram);
        let mut submapper = 0;
        if is_2_0 {
            submapper = header[8] >> 4;
            mapper |= (header[8] as u16 & 0x0F) << 8;
            prg_len = rom_size(header[4], header[9] & 0x0F, 16 * KB).ok_or(TOO_BIG)?;
            chr_len = rom_size(header[5], header[9] >> 4, 8 * KB).ok_or(TOO_BIG)?;
            // One number is for memory with a battery, the other for without.
            prg_ram = ram_size(header[10] >> 4) + ram_size(header[10] & 0x0F);
            chr_ram = ram_size(header[11] >> 4) + ram_size(header[11] & 0x0F);
        } else {
            // The old format is vague about memory, and games were seldom
            // harmed by having some that wasn't there.
            let banks = if has_junk { 1 } else { header[8].max(1) };
            prg_ram = match mapper {
                // Some games have more, and this is the most that any had.
                5 => 64 * KB,
                _ => banks as usize * 8 * KB,
            };
            chr_ram = if chr_len == 0 { 8 * KB } else { 0 };
        }
        if prg_len == 0 {
            return Err(FileError::NoProgram);
        }
        let mut board = Board::new(mapper).ok_or(FileError::UnknownBoard { mapper })?;
        // Two boards share a number. If the file doesn't say which, one of them
        // has no way to switch shapes.
        if mapper == 34 && (submapper == 1 || submapper != 2 && chr_len > 8 * KB) {
            board = Board::nina_001();
        }

        // A few files have a patch for old copying machines first.
        let trainer = if header[6] & 0x04 != 0 { TRAINER } else { 0 };
        let expected = (HEADER + trainer)
            .checked_add(prg_len)
            .and_then(|size| size.checked_add(chr_len))
            .ok_or(TOO_BIG)?;
        let too_short = FileError::TooShort {
            expected,
            actual: file.len(),
        };
        let roms = contents.get(trainer..).ok_or(too_short)?;
        let (prg_rom, rest) = roms.split_at_checked(prg_len).ok_or(too_short)?;
        let chr_rom = rest.get(..chr_len).ok_or(too_short)?;

        let wiring = match (header[6] & 0x08 != 0, header[6] & 0x01 != 0) {
            (true, _) => Mirroring::FourScreens,
            (_, true) => Mirroring::Vertical,
            _ => Mirroring::Horizontal,
        };
        let mut cartridge = Cartridge::new(board, prg_rom.to_vec(), Vec::new(), wiring);
        cartridge.chr_rom = Arc::new(chr_rom.to_vec());
        // Something has to answer the video chip. One board has shapes in memory
        // beside its ROM, which the original format has no way to say.
        let has_both = matches!(cartridge.board, Board::Tqrom(_));
        let chr_ram = if chr_len == 0 || has_both {
            chr_ram.max(8 * KB)
        } else {
            0
        };
        cartridge.chr_ram = vec![0; chr_ram];
        cartridge.prg_ram = vec![0; prg_ram];
        cartridge.battery = header[6] & 0x02 != 0 && prg_ram > 0;
        Ok(cartridge)
    }
}

/// NES 2.0 sizes: a count of banks in 12 bits, or an exponent and a multiplier
/// for odd sizes. None if it is more than a computer can count.
fn rom_size(low: u8, high: u8, bank: usize) -> Option<usize> {
    if high == 0x0F {
        let multiplier = (low as usize & 0b11) * 2 + 1;
        1usize.checked_shl(low as u32 >> 2)?.checked_mul(multiplier)
    } else {
        Some(((high as usize) << 8 | low as usize) * bank)
    }
}

fn ram_size(shift: u8) -> usize {
    match shift {
        0 => 0,
        _ => 64 << shift,
    }
}
