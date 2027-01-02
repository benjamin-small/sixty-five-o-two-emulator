//! Cartridges, and the hardware inside them.
//!
//! The processor can see 64 KB at once, and the NES leaves only half of that for
//! the game. Bigger games have a chip in the cartridge that chooses which part of
//! the game is in view, and programs change its mind as they go. The video chip's
//! view of the shapes it draws works the same way.
//!
//! Each stretch of addresses that such a chip controls is a [`Window`], and each
//! piece of the game that fits one is a bank. [`Cartridge::program_windows`] and
//! [`Cartridge::picture_windows`] say what is where right now, and
//! [`Cartridge::switches`] what changed lately.

mod file;
mod mmc1;
mod mmc2;
mod mmc3;
mod mmc5;
mod namco108;

use alloc::boxed::Box;
use alloc::collections::VecDeque;
use alloc::sync::Arc;
use alloc::vec::Vec;

pub use file::FileError;
pub use mmc1::Mmc1;
pub use mmc2::Mmc2;
pub use mmc3::Mmc3;
pub use mmc5::{Mmc5, Reader};
pub use namco108::Namco108;

const KB: usize = 0x400;

/// Which of the cartridge's chips something is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Chip {
    /// The program, which can't change.
    ProgramRom,
    /// Extra memory for the program. With a battery, saved games live here.
    ProgramRam,
    /// The shapes the video chip draws with, which can't change.
    PictureRom,
    /// Memory for shapes, which the program fills in.
    PictureRam,
}

/// A stretch of addresses, and what is showing there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Window {
    /// Its first address, as the processor or the video chip sees it.
    pub start: u16,
    /// How many bytes it shows.
    pub size: usize,
    /// The chip it shows part of.
    pub chip: Chip,
    /// Which piece of that chip, counting in pieces of this size from 0.
    pub bank: usize,
    /// Where that piece starts within the chip.
    pub offset: usize,
    /// Whether the board always shows this piece here, as it is set up now.
    pub fixed: bool,
}

impl Window {
    /// Whether an address is in this window.
    pub fn contains(&self, address: u16) -> bool {
        (self.start as usize..self.start as usize + self.size).contains(&(address as usize))
    }
}

/// A time when a window changed to show something else.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Switch {
    /// The clock cycle it happened in.
    pub cycle: u64,
    /// Where the instruction that did it is.
    pub instruction: u16,
    /// The bank that instruction is in, if there are several.
    pub instruction_bank: Option<u16>,
    /// The address it wrote to.
    pub address: u16,
    /// What it wrote there.
    pub value: u8,
    /// The bank that was showing before.
    pub from: usize,
    /// The chip that bank is on. Only on TQROM can it differ from the window's.
    pub from_chip: Chip,
    /// The window as it is now.
    pub window: Window,
}

/// How the console's 2 KB of screen memory is arranged. It holds two screens of
/// background, and the video chip has room for four, so each shows twice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mirroring {
    /// Two screens one above the other, for games that scroll up and down.
    Horizontal,
    /// Two screens side by side, for games that scroll left and right.
    Vertical,
    /// The first screen everywhere.
    FirstOnly,
    /// The second screen everywhere.
    SecondOnly,
    /// Four different screens. The cartridge has memory for the other two.
    FourScreens,
    /// The program chooses one of the two screens for each of the four places.
    /// See [`Cartridge::screens`].
    Chosen,
}

impl Mirroring {
    /// Which screen shows in each of the four places: the two on top, then the
    /// two below them.
    fn screens(self) -> [u8; 4] {
        match self {
            Mirroring::Horizontal => [0, 0, 1, 1],
            // A board has to say what was chosen. If none does, it is as if
            // nothing had been.
            Mirroring::Vertical | Mirroring::Chosen => [0, 1, 0, 1],
            Mirroring::FirstOnly => [0; 4],
            Mirroring::SecondOnly => [1; 4],
            Mirroring::FourScreens => [0, 1, 2, 3],
        }
    }
}

/// The circuit board: which chips are on it, and how they are set up now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Board {
    /// No switching at all. (NROM, mapper 0)
    Nrom,
    /// Nintendo's first switching chip, told what to do one bit at a time.
    /// (SxROM, mapper 1)
    Mmc1(Mmc1),
    /// One simple chip that switches half of the program. (UxROM, mapper 2)
    Uxrom {
        /// The bank at `$8000`.
        bank: u8,
    },
    /// One simple chip that switches all of the shapes. (CNROM, mapper 3)
    Cnrom {
        /// The bank of shapes.
        bank: u8,
    },
    /// Nintendo's third switching chip, with small banks and a counter of the
    /// picture's lines. (TxROM, mapper 4)
    Mmc3(Mmc3),
    /// Switches the whole program at once, and which screen shows. (AxROM,
    /// mapper 7)
    Axrom {
        /// The bank at `$8000`.
        bank: u8,
        /// Whether the second screen is the one showing.
        second_screen: bool,
    },
    /// Switches the whole program and all of the shapes, with one write. (GxROM,
    /// mapper 66)
    Gxrom {
        /// The bank at `$8000`.
        program_bank: u8,
        /// The bank of shapes.
        picture_bank: u8,
    },
    /// The same, but told in another way, and with more shapes. Color Dreams made
    /// it without Nintendo's permission. (Mapper 11)
    ColorDreams {
        /// The bank at `$8000`.
        program_bank: u8,
        /// The bank of shapes.
        picture_bank: u8,
    },
    /// Switches the whole program at once. (BNROM, mapper 34)
    Bnrom {
        /// The bank at `$8000`.
        bank: u8,
    },
    /// Switches the whole program, and each half of the shapes. It is told by
    /// writes to the last three bytes of its extra memory, which keeps them too.
    /// It has nothing to do with BNROM, but files give both the same number.
    /// (NINA-001, mapper 34)
    Nina001 {
        /// The bank at `$8000`.
        program_bank: u8,
        /// The bank of shapes in each half.
        picture_banks: [u8; 2],
    },
    /// Camerica's version of UxROM, told what to do from `$C000` up. (Mapper 71)
    Camerica {
        /// The bank at `$8000`.
        bank: u8,
        /// Whether the second screen is the one showing, once a program has
        /// said. Only Fire Hawk does. Until then the wiring decides.
        second_screen: Option<bool>,
    },
    /// A smaller chip that came before the MMC3, with the same banks. (DxROM,
    /// mapper 206)
    Dxrom(Namco108),
    /// Lets the picture switch its own shapes. (PxROM, mapper 9)
    Mmc2(Mmc2),
    /// The same, with larger program banks. (FxROM, mapper 10)
    Mmc4(Mmc2),
    /// An MMC3 with one wire moved. The highest bit of each bank of shapes picks
    /// a screen instead. (Mapper 118)
    Txsrom(Mmc3),
    /// An MMC3 with shapes in ROM and in memory. The second highest bit of each
    /// bank number picks which. (Mapper 119)
    Tqrom(Mmc3),
    /// Nintendo's largest, which also changes what the video chip sees of its
    /// screens. It is in a box of its own, as it is far larger than the others
    /// and copies of the machine would all pay for that. (ExROM, mapper 5)
    Mmc5(Box<Mmc5>),
}

/// The number that [`Cartridge::screens`] gives a place that shows one tile
/// everywhere, as the MMC5 can.
const FILLED: u8 = 4;

/// The addresses that NINA-001 listens to.
const NINA_PROGRAM: u16 = 0x7FFD;
const NINA_PICTURES: [u16; 2] = [0x7FFE, 0x7FFF];

impl Board {
    /// The board with a mapper number, set up as when it is switched on. For 34,
    /// which is two boards, this is BNROM.
    pub fn new(mapper: u16) -> Option<Self> {
        Some(match mapper {
            0 => Board::Nrom,
            1 => Board::Mmc1(Mmc1::default()),
            2 => Board::Uxrom { bank: 0 },
            3 => Board::Cnrom { bank: 0 },
            4 => Board::Mmc3(Mmc3::default()),
            5 => Board::Mmc5(Box::default()),
            7 => Board::Axrom {
                bank: 0,
                second_screen: false,
            },
            66 => Board::Gxrom {
                program_bank: 0,
                picture_bank: 0,
            },
            11 => Board::ColorDreams {
                program_bank: 0,
                picture_bank: 0,
            },
            34 => Board::Bnrom { bank: 0 },
            71 => Board::Camerica {
                bank: 0,
                second_screen: None,
            },
            206 => Board::Dxrom(Namco108::default()),
            9 => Board::Mmc2(Mmc2::default()),
            10 => Board::Mmc4(Mmc2::default()),
            118 => Board::Txsrom(Mmc3::default()),
            119 => Board::Tqrom(Mmc3::default()),
            _ => return None,
        })
    }

    /// A NINA-001, set up as when it is switched on.
    pub fn nina_001() -> Self {
        Board::Nina001 {
            program_bank: 0,
            picture_banks: [0; 2],
        }
    }

    /// The same board, set up as when it is switched on.
    pub fn switched_on(&self) -> Self {
        match self {
            Board::Nina001 { .. } => Self::nina_001(),
            _ => Self::new(self.mapper()).expect("every board has a number"),
        }
    }

    /// Its mapper number, which is how files name it.
    pub fn mapper(&self) -> u16 {
        match self {
            Board::Nrom => 0,
            Board::Mmc1(_) => 1,
            Board::Uxrom { .. } => 2,
            Board::Cnrom { .. } => 3,
            Board::Mmc3(_) => 4,
            Board::Mmc5(_) => 5,
            Board::Axrom { .. } => 7,
            Board::Gxrom { .. } => 66,
            Board::ColorDreams { .. } => 11,
            Board::Bnrom { .. } | Board::Nina001 { .. } => 34,
            Board::Camerica { .. } => 71,
            Board::Dxrom(_) => 206,
            Board::Mmc2(_) => 9,
            Board::Mmc4(_) => 10,
            Board::Txsrom(_) => 118,
            Board::Tqrom(_) => 119,
        }
    }

    /// Its name, for showing to people.
    pub fn name(&self) -> &'static str {
        match self {
            Board::Nrom => "NROM",
            Board::Mmc1(_) => "MMC1",
            Board::Uxrom { .. } => "UxROM",
            Board::Cnrom { .. } => "CNROM",
            Board::Mmc3(_) => "MMC3",
            Board::Mmc5(_) => "MMC5",
            Board::Axrom { .. } => "AxROM",
            Board::Gxrom { .. } => "GxROM",
            Board::ColorDreams { .. } => "Color Dreams",
            Board::Bnrom { .. } => "BNROM",
            Board::Nina001 { .. } => "NINA-001",
            Board::Camerica { .. } => "Camerica",
            Board::Dxrom(_) => "DxROM",
            Board::Mmc2(_) => "MMC2",
            Board::Mmc4(_) => "MMC4",
            Board::Txsrom(_) => "TxSROM",
            Board::Tqrom(_) => "TQROM",
        }
    }

    /// The MMC3 on it, if it has one. Three boards do.
    pub fn mmc3(&self) -> Option<&Mmc3> {
        match self {
            Board::Mmc3(chip) | Board::Txsrom(chip) | Board::Tqrom(chip) => Some(chip),
            _ => None,
        }
    }

    /// What the register holds that hears a store to an address: those bits of
    /// what a program last told it that the board keeps. `None` if nothing there
    /// keeps any, or if a program hasn't told it anything yet and that matters.
    ///
    /// The processor can't read these, except for three of the MMC5's, which then
    /// say something else. Looking at one changes nothing.
    pub fn register_at(&self, address: u16) -> Option<u8> {
        let program = address >= 0x8000;
        match self {
            Board::Nrom => None,
            Board::Mmc1(chip) if program => Some(chip.register_at(address)),
            Board::Uxrom { bank } | Board::Cnrom { bank } | Board::Bnrom { bank } if program => {
                Some(*bank)
            }
            Board::Mmc3(chip) | Board::Txsrom(chip) | Board::Tqrom(chip) if program => {
                chip.register_at(address)
            }
            Board::Mmc2(chip) | Board::Mmc4(chip) if program => chip.register_at(address),
            Board::Axrom {
                bank,
                second_screen,
            } if program => Some(bank | u8::from(*second_screen) << 4),
            Board::Gxrom {
                program_bank,
                picture_bank,
            } if program => Some(program_bank << 4 | picture_bank),
            Board::ColorDreams {
                program_bank,
                picture_bank,
            } if program => Some(program_bank | picture_bank << 4),
            Board::Nina001 {
                program_bank,
                picture_banks,
            } => match address {
                NINA_PROGRAM => Some(*program_bank),
                _ => {
                    let half = NINA_PICTURES.iter().position(|&at| at == address)?;
                    Some(picture_banks[half])
                }
            },
            Board::Camerica {
                bank,
                second_screen,
            } => match address {
                0x9000..=0x9FFF => second_screen.map(|it| u8::from(it) << 4),
                0xC000.. => Some(*bank),
                _ => None,
            },
            Board::Dxrom(chip) if program => chip.register_at(address),
            Board::Mmc5(chip) => chip.register_at(address),
            _ => None,
        }
    }

    /// The size of its program banks, in bytes. The MMC5 has several sizes, and
    /// this is the smallest. Its banks are always counted in that, so that each
    /// keeps its number when a program changes the size.
    pub fn program_bank_size(&self) -> usize {
        match self {
            Board::Mmc3(_)
            | Board::Txsrom(_)
            | Board::Tqrom(_)
            | Board::Dxrom(_)
            | Board::Mmc2(_)
            | Board::Mmc5(_) => 8 * KB,
            Board::Axrom { .. }
            | Board::Gxrom { .. }
            | Board::ColorDreams { .. }
            | Board::Bnrom { .. }
            | Board::Nina001 { .. } => 32 * KB,
            _ => 16 * KB,
        }
    }

    /// The size of its picture banks, in bytes. For the MMC5 this is the smallest
    /// too.
    pub fn picture_bank_size(&self) -> usize {
        match self {
            Board::Mmc1(_) | Board::Nina001 { .. } | Board::Mmc2(_) | Board::Mmc4(_) => 4 * KB,
            Board::Mmc3(_)
            | Board::Txsrom(_)
            | Board::Tqrom(_)
            | Board::Dxrom(_)
            | Board::Mmc5(_) => KB,
            _ => 8 * KB,
        }
    }

    /// The bank in the program window with a number, counting from `$8000`, and
    /// whether that window is fixed. A bank past the last one starts over. On the
    /// MMC5 it may be a bank of memory instead: see [`Cartridge::program_place`].
    fn program_bank(&self, window: usize, banks: usize) -> (usize, bool) {
        match self {
            Board::Nrom | Board::Cnrom { .. } => (window, true),
            Board::Mmc1(chip) => chip.program_bank(window, banks),
            Board::Uxrom { bank } | Board::Camerica { bank, .. } => match window {
                0 => (*bank as usize, false),
                _ => (banks - 1, true),
            },
            Board::Mmc3(chip) | Board::Txsrom(chip) | Board::Tqrom(chip) => {
                chip.program_bank(window, banks)
            }
            Board::Mmc2(chip) => match window {
                0 => (chip.program_bank as usize, false),
                _ => ((banks + window).saturating_sub(4), true),
            },
            Board::Mmc4(chip) => match window {
                0 => (chip.program_bank as usize, false),
                _ => (banks - 1, true),
            },
            Board::Axrom { bank, .. } | Board::Bnrom { bank } => (*bank as usize, false),
            Board::Gxrom { program_bank, .. }
            | Board::ColorDreams { program_bank, .. }
            | Board::Nina001 { program_bank, .. } => (*program_bank as usize, false),
            Board::Dxrom(chip) => chip.program_bank(window, banks),
            Board::Mmc5(chip) => (chip.program_bank(window).1, false),
        }
    }

    /// The same for the video chip's windows, counting from 0.
    fn picture_bank(&self, window: usize) -> (usize, bool) {
        match self {
            Board::Mmc1(chip) => (chip.picture_bank(window), false),
            Board::Cnrom { bank } => (*bank as usize, false),
            Board::Mmc3(chip) => (chip.picture_bank(window), false),
            Board::Txsrom(chip) => (chip.picture_bank(window) & 0x7F, false),
            Board::Tqrom(chip) => (chip.picture_bank(window) & 0x3F, false),
            Board::Mmc2(chip) | Board::Mmc4(chip) => (chip.picture_bank(window), false),
            Board::Gxrom { picture_bank, .. } | Board::ColorDreams { picture_bank, .. } => {
                (*picture_bank as usize, false)
            }
            Board::Nina001 { picture_banks, .. } => (picture_banks[window] as usize, false),
            Board::Dxrom(chip) => (chip.picture_bank(window), false),
            Board::Mmc5(chip) => (chip.sprites_bank(window), false),
            _ => (window, true),
        }
    }
}

/// A cartridge: its chips, and how they are set up now.
///
/// Its ROMs are shared between copies of the machine, so saving many of those
/// stays cheap. To change one, use [`Arc::make_mut`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cartridge {
    /// The program.
    pub prg_rom: Arc<Vec<u8>>,
    /// Extra memory for the program, or empty.
    pub prg_ram: Vec<u8>,
    /// The shapes, or empty if the cartridge has memory for them instead. One
    /// board, TQROM, has both.
    pub chr_rom: Arc<Vec<u8>>,
    /// Memory for shapes, or empty.
    pub chr_ram: Vec<u8>,
    /// Whether a battery keeps `prg_ram` while the console is off.
    pub battery: bool,
    /// How the screens are arranged by the board's own wires. Some boards can
    /// change it; see [`Cartridge::mirroring`].
    pub wiring: Mirroring,
    /// Memory for two more screens, or empty. On the MMC5 this is the chip's own
    /// 1 KB, which can be for other things too.
    pub extra_screens: Vec<u8>,
    /// The switching chip.
    pub board: Board,
    /// The latest switches, oldest first.
    pub switches: VecDeque<Switch>,
    /// How many switches to keep.
    pub most_switches: usize,
}

impl Cartridge {
    /// A cartridge with no extra memory. If there are no shapes, or the board
    /// has both kinds, it gets 8 KB of memory for them.
    pub fn new(board: Board, prg_rom: Vec<u8>, chr_rom: Vec<u8>, wiring: Mirroring) -> Self {
        Self {
            prg_rom: Arc::new(prg_rom),
            prg_ram: Vec::new(),
            chr_ram: if chr_rom.is_empty() || matches!(board, Board::Tqrom(_)) {
                alloc::vec![0; 8 * KB]
            } else {
                Vec::new()
            },
            chr_rom: Arc::new(chr_rom),
            battery: false,
            wiring,
            extra_screens: match (&board, wiring) {
                (Board::Mmc5(_), _) => alloc::vec![0; KB],
                (_, Mirroring::FourScreens) => alloc::vec![0; 2 * KB],
                _ => Vec::new(),
            },
            board,
            switches: VecDeque::new(),
            most_switches: 64,
        }
    }

    /// What the processor can see of the cartridge, in address order.
    pub fn program_windows(&self) -> Vec<Window> {
        let mut windows = Vec::new();
        if let Some(offset) = self.ram_offset(0x6000) {
            let size = self.prg_ram.len().min(8 * KB);
            windows.push(Window {
                start: 0x6000,
                size,
                chip: Chip::ProgramRam,
                bank: offset / size,
                offset,
                fixed: self.prg_ram.len() <= 8 * KB,
            });
        }
        let size = self.board.program_bank_size();
        let banks = self.program_banks();
        windows.extend((0..32 * KB / size).filter_map(|window| {
            let (chip, bank) = self.program_piece(window)?;
            let fixed = self.board.program_bank(window, banks).1;
            let length = match chip {
                Chip::ProgramRam => self.prg_ram.len(),
                _ => self.prg_rom.len(),
            };
            Some(Window {
                start: 0x8000 + (window * size) as u16,
                size,
                chip,
                bank,
                offset: bank * size % length.max(1),
                fixed: fixed || banks == 1,
            })
        }));
        windows
    }

    /// What the video chip can see of the cartridge, in address order. On the
    /// MMC5 this is what sprites see. The background can have its own: see
    /// [`Cartridge::background_windows`].
    pub fn picture_windows(&self) -> Vec<Window> {
        self.picture_windows_of(|window| self.board.picture_bank(window))
    }

    /// The same for the background. Only the MMC5 can make that different, while
    /// sprites are tall.
    pub fn background_windows(&self) -> Vec<Window> {
        match &self.board {
            Board::Mmc5(chip) => {
                self.picture_windows_of(|window| (chip.background_bank(window), false))
            }
            _ => self.picture_windows(),
        }
    }

    fn picture_windows_of(&self, bank_of: impl Fn(usize) -> (usize, bool)) -> Vec<Window> {
        let size = self.board.picture_bank_size();
        (0..8 * KB / size)
            .map(|window| {
                let (chip, bytes) = self.shapes(window);
                let banks = (bytes.len() / size).max(1);
                let (bank, fixed) = bank_of(window);
                let bank = bank % banks;
                Window {
                    start: (window * size) as u16,
                    size,
                    chip,
                    bank,
                    offset: bank * size,
                    fixed: fixed || banks == 1,
                }
            })
            .collect()
    }

    /// How many banks the program has.
    pub fn program_banks(&self) -> usize {
        self.prg_rom
            .len()
            .div_ceil(self.board.program_bank_size())
            .max(1)
    }

    /// Which bank of the program an address shows, or `None` if it isn't in the
    /// program or there is only ever one thing there.
    pub fn bank_at(&self, address: u16) -> Option<u16> {
        let (window, _) = self.program_window(address)?;
        let banks = self.program_banks();
        if self.program_piece(window)?.0 != Chip::ProgramRom {
            return None;
        }
        if banks == 1 || matches!(&self.board, Board::Nrom | Board::Cnrom { .. }) {
            return None;
        }
        Some((self.board.program_bank(window, banks).0 % banks) as u16)
    }

    /// Set the board up so that a bank of the program is in view, as the program
    /// could have done itself. Returns the window it is in, or `None` if there is
    /// no such bank. If it is in view already, nothing changes.
    pub fn show_bank(&mut self, bank: u16) -> Option<Window> {
        let bank = bank as usize;
        if bank >= self.program_banks() {
            return None;
        }
        let showing = |cartridge: &Self| {
            cartridge
                .program_windows()
                .into_iter()
                .find(|window| window.chip == Chip::ProgramRom && window.bank == bank)
        };
        if let Some(window) = showing(self) {
            return Some(window);
        }
        match &mut self.board {
            Board::Nrom | Board::Cnrom { .. } => {}
            Board::Mmc1(chip) => chip.show_program_bank(bank),
            Board::Uxrom { bank: register }
            | Board::Axrom { bank: register, .. }
            | Board::Bnrom { bank: register }
            | Board::Camerica { bank: register, .. } => *register = bank as u8,
            Board::Mmc3(chip) | Board::Txsrom(chip) | Board::Tqrom(chip) => {
                chip.banks[7] = bank as u8;
            }
            Board::Mmc2(chip) | Board::Mmc4(chip) => chip.program_bank = bank as u8,
            Board::Gxrom { program_bank, .. }
            | Board::ColorDreams { program_bank, .. }
            | Board::Nina001 { program_bank, .. } => *program_bank = bank as u8,
            Board::Dxrom(chip) => chip.banks[7] = bank as u8,
            Board::Mmc5(chip) => chip.show_program_bank(bank),
        }
        showing(self)
    }

    /// How the screens are arranged now.
    pub fn mirroring(&self) -> Mirroring {
        if self.wiring == Mirroring::FourScreens && !matches!(self.board, Board::Mmc5(_)) {
            return self.wiring;
        }
        match &self.board {
            Board::Mmc1(chip) => chip.mirroring(),
            Board::Mmc3(chip) | Board::Tqrom(chip) => chip.mirroring.unwrap_or(self.wiring),
            Board::Mmc2(chip) | Board::Mmc4(chip) => chip.mirroring.unwrap_or(self.wiring),
            Board::Txsrom(_) | Board::Mmc5(_) => {
                let screens = self.screens();
                [
                    Mirroring::Horizontal,
                    Mirroring::Vertical,
                    Mirroring::FirstOnly,
                    Mirroring::SecondOnly,
                ]
                .into_iter()
                .find(|it| it.screens() == screens)
                .unwrap_or(Mirroring::Chosen)
            }
            Board::Axrom { second_screen, .. }
            | Board::Camerica {
                second_screen: Some(second_screen),
                ..
            } => match second_screen {
                true => Mirroring::SecondOnly,
                false => Mirroring::FirstOnly,
            },
            _ => self.wiring,
        }
    }

    /// Which screen shows in each of the four places: the two on top, then the
    /// two below them. The console has screens 0 and 1, and a cartridge can have
    /// memory for 2 and 3. On the MMC5, 2 is the chip's own memory, and 4 is one
    /// tile everywhere.
    pub fn screens(&self) -> [u8; 4] {
        core::array::from_fn(|place| self.screen_at(0x2000 + place as u16 * 0x400))
    }

    /// Which screen an address shows, from `$2000` to `$3EFF`. The four places
    /// repeat from `$3000`, and only on TxSROM can they differ there.
    pub fn screen_at(&self, address: u16) -> u8 {
        let place = address as usize >> 10;
        match &self.board {
            Board::Txsrom(chip) if self.wiring != Mirroring::FourScreens => {
                // The video chip asks for screens as it does for shapes, so the
                // MMC3 answers with the bank of one of its eight windows.
                (chip.picture_bank(place & 7) >> 7) as u8
            }
            Board::Mmc5(chip) => match chip.screen(place & 3) {
                3 => FILLED,
                screen => screen,
            },
            _ => self.mirroring().screens()[place & 3],
        }
    }

    /// What the cartridge shows at an address in the screens. `None` if it is one
    /// of the console's two.
    pub fn screen_byte(&self, address: u16) -> Option<u8> {
        let within = address as usize & 0x03FF;
        match (&self.board, self.screen_at(address)) {
            (_, 0 | 1) => None,
            (Board::Mmc5(chip), FILLED) => Some(match within {
                // Below the tiles each byte has the colors for four squares.
                0x3C0.. => (chip.fill_colors & 3) * 0b0101_0101,
                _ => chip.fill_tile,
            }),
            (Board::Mmc5(chip), _) if !chip.memory_is_for_pictures() => Some(0),
            (_, screen) => {
                let at = (screen as usize & 1) << 10 | within;
                Some(self.extra_screens.get(at).copied().unwrap_or(0))
            }
        }
    }

    /// Change what the cartridge shows there, if it has memory for it. Returns
    /// whether that place is the cartridge's.
    pub fn write_screen(&mut self, address: u16, value: u8) -> bool {
        let screen = self.screen_at(address);
        let has_memory = match &self.board {
            Board::Mmc5(chip) => screen != FILLED && chip.memory_is_for_pictures(),
            _ => true,
        };
        let at = (screen as usize & 1) << 10 | address as usize & 0x03FF;
        match self.extra_screens.get_mut(at) {
            Some(byte) if screen >= 2 && has_memory => *byte = value,
            _ => {}
        }
        screen >= 2
    }

    /// Forget everything a battery doesn't keep, as when the console is switched
    /// off.
    pub fn switch_off(&mut self) {
        self.board = self.board.switched_on();
        if !self.battery {
            self.prg_ram.fill(0);
        }
        self.chr_ram.fill(0);
        self.extra_screens.fill(0);
        self.switches.clear();
    }

    /// Someone presses the reset button. Only the MMC5 has a way to notice.
    pub fn reset(&mut self) {
        if let Board::Mmc5(chip) = &mut self.board {
            chip.reset();
        }
    }

    /// Note a switch, and forget the oldest one if there are too many.
    pub fn remember(&mut self, switch: Switch) {
        self.switches.push_back(switch);
        while self.switches.len() > self.most_switches {
            self.switches.pop_front();
        }
    }

    /// The memory a battery keeps, if there is one. Save this to keep a game.
    pub fn saved_memory(&self) -> Option<&[u8]> {
        self.battery.then_some(&self.prg_ram[..])
    }

    /// Put back what [`Cartridge::saved_memory`] gave. Returns whether it fits.
    pub fn restore_memory(&mut self, saved: &[u8]) -> bool {
        let fits = self.battery && saved.len() == self.prg_ram.len();
        if fits {
            self.prg_ram.copy_from_slice(saved);
        }
        fits
    }

    /// Whether the board is asking to interrupt the processor.
    pub fn interrupting(&self) -> bool {
        match &self.board {
            Board::Mmc5(chip) => chip.is_interrupting(),
            board => board.mmc3().is_some_and(|chip| chip.interrupting),
        }
    }

    /// What the processor sees at an address, or `None` if nothing answers.
    pub fn peek(&self, address: u16) -> Option<u8> {
        match (&self.board, address) {
            (Board::Mmc5(chip), 0x5000..=0x5BFF) => return chip.peek(address),
            (Board::Mmc5(chip), 0x5C00..=0x5FFF) => {
                let byte = self.extra_screens.get(address as usize & 0x03FF);
                return byte.filter(|_| !chip.memory_is_for_pictures()).copied();
            }
            _ => {}
        }
        match self.program_place(address)? {
            (Chip::ProgramRam, offset) => self.prg_ram.get(offset).copied(),
            (_, offset) => self.prg_rom.get(offset).copied(),
        }
    }

    /// The processor reads, which the MMC5 takes notice of. `bus` is what was last on the wires,
    /// which is what it gets if nothing answers.
    pub fn read(&mut self, address: u16, bus: u8) -> u8 {
        let value = self.peek(address).unwrap_or(bus);
        if let Board::Mmc5(chip) = &mut self.board {
            chip.was_read(address, value);
        }
        value
    }

    /// One of the processor's cycles goes by. The MMC5 uses this to notice that
    /// the picture has ended, and to play.
    pub fn tick(&mut self) {
        if let Board::Mmc5(chip) = &mut self.board {
            chip.tick();
        }
    }

    /// The processor writes to a chip of the console. Those writes pass the
    /// cartridge, and the MMC5 listens for two of them.
    pub fn hear_store(&mut self, address: u16, value: u8) {
        if let Board::Mmc5(chip) = &mut self.board {
            chip.hear_store(address, value);
        }
    }

    /// The processor writes. In the program's addresses that can't change the
    /// program, so it is how most boards are told what to do. `cycle` is the
    /// current clock cycle.
    ///
    /// Returns the windows that changed, each as it was before and as it is now. On
    /// the MMC5 that is for sprites and for the background, if each has its own.
    pub fn write(&mut self, address: u16, value: u8, cycle: u64) -> Vec<(Window, Window)> {
        if let Some((Chip::ProgramRam, offset)) = self.program_place(address) {
            let writable = match &self.board {
                Board::Mmc5(chip) => chip.is_writable(),
                board => !board.mmc3().is_some_and(|chip| chip.ram_protected),
            };
            if let Some(byte) = self.prg_ram.get_mut(offset) {
                if writable {
                    *byte = value;
                }
            }
        }
        let listens = match &self.board {
            Board::Mmc5(_) => return self.write_mmc5(address, value),
            Board::Nina001 { .. } => true,
            _ => address >= 0x8000,
        };
        if !listens {
            return Vec::new();
        }
        let before = self.board.clone();
        match &mut self.board {
            Board::Nrom => {}
            Board::Mmc1(chip) => chip.write(address, value, cycle),
            Board::Uxrom { bank } | Board::Cnrom { bank } => *bank = value,
            Board::Mmc3(chip) | Board::Txsrom(chip) | Board::Tqrom(chip) => {
                chip.write(address, value);
            }
            Board::Mmc2(chip) | Board::Mmc4(chip) => chip.write(address, value),
            Board::Axrom {
                bank,
                second_screen,
            } => {
                *bank = value & 0x07;
                *second_screen = value & 0x10 != 0;
            }
            Board::Gxrom {
                program_bank,
                picture_bank,
            } => {
                *program_bank = value >> 4 & 0x03;
                *picture_bank = value & 0x03;
            }
            Board::ColorDreams {
                program_bank,
                picture_bank,
            } => {
                *program_bank = value & 0x03;
                *picture_bank = value >> 4;
            }
            Board::Bnrom { bank } => *bank = value,
            Board::Nina001 {
                program_bank,
                picture_banks,
            } => {
                if address == NINA_PROGRAM {
                    *program_bank = value & 0x01;
                } else if let Some(half) = NINA_PICTURES.iter().position(|&at| at == address) {
                    picture_banks[half] = value & 0x0F;
                }
            }
            Board::Camerica {
                bank,
                second_screen,
            } => match address {
                0x9000..=0x9FFF => *second_screen = Some(value & 0x10 != 0),
                0xC000.. => *bank = value & 0x0F,
                _ => {}
            },
            Board::Dxrom(chip) => chip.write(address, value),
            Board::Mmc5(_) => {}
        }
        if self.board == before {
            return Vec::new();
        }
        let after = self.views();
        let board = core::mem::replace(&mut self.board, before);
        let earlier = self.views();
        self.board = board;
        Self::changes(earlier, after)
    }

    /// The same for the MMC5, which hears writes from `$5000` to `$5FFF`.
    fn write_mmc5(&mut self, address: u16, value: u8) -> Vec<(Window, Window)> {
        let Board::Mmc5(chip) = &mut self.board else {
            return Vec::new();
        };
        match address {
            // Only these choose what shows where.
            0x5100 | 0x5101 | 0x5113..=0x5117 | 0x5120..=0x512B => {
                let before = self.views();
                if let Board::Mmc5(chip) = &mut self.board {
                    chip.write(address, value);
                }
                return Self::changes(before, self.views());
            }
            0x5000..=0x5BFF => chip.write(address, value),
            0x5C00..=0x5FFF => {
                let byte = self.extra_screens.get_mut(address as usize & 0x03FF);
                if let (Some(byte), Some(value)) = (byte, chip.memory_takes(value)) {
                    *byte = value;
                }
            }
            _ => {}
        }
        Vec::new()
    }

    /// What the processor sees, then sprites, and then the background if it has
    /// its own.
    fn views(&self) -> [Vec<Window>; 3] {
        let background = match &self.board {
            Board::Mmc5(chip) if chip.tall => self.background_windows(),
            _ => Vec::new(),
        };
        [self.program_windows(), self.picture_windows(), background]
    }

    /// The windows that show something else than before.
    fn changes(before: [Vec<Window>; 3], after: [Vec<Window>; 3]) -> Vec<(Window, Window)> {
        // Banks are only told apart by their place on the chip. When a board
        // changes how it divides things up, a window can stay as it was.
        let views = before.iter().zip(after);
        let changes = views.flat_map(|(before, after)| {
            after.into_iter().filter_map(|now| {
                let was = before
                    .iter()
                    .find(|was| was.start == now.start && was.size == now.size);
                let was = *was?;
                ((was.chip, was.offset) != (now.chip, now.offset)).then_some((was, now))
            })
        });
        changes.collect()
    }

    /// Change a byte directly, ROM included, or one of the MMC5's registers. That can't start or stop
    /// a note. Returns whether there is anything there.
    pub fn poke(&mut self, address: u16, value: u8) -> bool {
        let byte = match (&mut self.board, address) {
            (Board::Mmc5(chip), 0x5000..=0x5BFF) => {
                chip.poke(address, value);
                return chip.register_at(address).is_some();
            }
            (Board::Mmc5(_), 0x5C00..=0x5FFF) => {
                self.extra_screens.get_mut(address as usize & 0x03FF)
            }
            _ => match self.program_place(address) {
                Some((Chip::ProgramRam, offset)) => self.prg_ram.get_mut(offset),
                Some((_, offset)) => Arc::make_mut(&mut self.prg_rom).get_mut(offset),
                None => None,
            },
        };
        byte.map(|byte| *byte = value).is_some()
    }

    /// What the cartridge gives the video chip for a tile of the picture that it is drawing, if that is
    /// something else than what is in view there. Only the MMC5 does this: it can give each tile its
    /// own colors and shapes, or answer with another picture.
    pub fn own_answer(&self, address: u16) -> Option<u8> {
        let Board::Mmc5(chip) = &self.board else {
            return None;
        };
        if address >= 0x2000 {
            return chip.own_screen(&self.extra_screens);
        }
        let offset = chip.own_shape(address, &self.extra_screens)?;
        let (_, bytes) = self.shapes(0);
        bytes.get(offset % bytes.len().max(1)).copied()
    }

    /// What the video chip sees at an address below `$2000`. On the MMC5 that goes
    /// by what it is reading now: see [`Mmc5::reader`].
    pub fn picture_byte(&self, address: u16) -> u8 {
        let (window, offset) = self.picture_offset(address);
        let (_, bytes) = self.shapes(window);
        bytes.get(offset % bytes.len().max(1)).copied().unwrap_or(0)
    }

    /// The video chip writes, which only memory takes notice of.
    pub fn write_picture(&mut self, address: u16, value: u8) {
        let (window, offset) = self.picture_offset(address);
        if self.shapes(window).0 == Chip::PictureRam && !self.chr_ram.is_empty() {
            let offset = offset % self.chr_ram.len();
            self.chr_ram[offset] = value;
        }
    }

    /// The video chip has put an address on its wires. `dots` is how many dots
    /// it has drawn. Some boards count the picture's lines by listening to this.
    pub fn hear_picture_address(&mut self, address: u16, dots: u64) {
        if let Board::Mmc3(chip) | Board::Txsrom(chip) | Board::Tqrom(chip) = &mut self.board {
            chip.hear_picture_address(address, dots);
        }
    }

    /// The video chip begins to read an address, and hasn't only put it on its
    /// wires. The MMC5 works out from this where the picture is.
    pub fn picture_read_begins(&mut self, address: u16) {
        if let Board::Mmc5(chip) = &mut self.board {
            chip.picture_read_begins(address);
        }
    }

    /// The video chip has finished reading an address. On the MMC2 and MMC4 that
    /// can switch the shapes. No instruction did it, so it doesn't go in
    /// `switches`.
    pub fn picture_was_read(&mut self, address: u16) {
        if address >= 0x2000 {
            return;
        }
        match &mut self.board {
            Board::Mmc2(chip) => chip.picture_was_read(address, 0x0FFF),
            Board::Mmc4(chip) => chip.picture_was_read(address, 0x0FF8),
            _ => {}
        }
    }

    /// The chip that a picture window shows part of, and its contents.
    fn shapes(&self, window: usize) -> (Chip, &[u8]) {
        let in_memory = match &self.board {
            Board::Tqrom(chip) => chip.picture_bank(window) & 0x40 != 0,
            _ => !self.chr_ram.is_empty(),
        };
        if in_memory {
            (Chip::PictureRam, &self.chr_ram)
        } else {
            (Chip::PictureRom, &self.chr_rom)
        }
    }

    /// Which program window an address is in, and how far into it.
    fn program_window(&self, address: u16) -> Option<(usize, usize)> {
        let from_start = address.checked_sub(0x8000)? as usize;
        let size = self.board.program_bank_size();
        Some((from_start / size, from_start % size))
    }

    /// What shows in a program window, counting from `$8000`: the chip, and which
    /// bank of it. `None` if the board has nothing there.
    fn program_piece(&self, window: usize) -> Option<(Chip, usize)> {
        let banks = self.program_banks();
        if let Board::Mmc5(chip) = &self.board {
            let (is_rom, bank) = chip.program_bank(window);
            if !is_rom {
                let page = mmc5::memory_page(bank, self.prg_ram.len())?;
                return Some((Chip::ProgramRam, page));
            }
        }
        let (bank, _) = self.board.program_bank(window, banks);
        Some((Chip::ProgramRom, bank % banks))
    }

    /// The chip that answers the processor at an address, and how far into it.
    fn program_place(&self, address: u16) -> Option<(Chip, usize)> {
        if address < 0x8000 {
            return Some((Chip::ProgramRam, self.ram_offset(address)?));
        }
        let (window, within) = self.program_window(address)?;
        let (chip, bank) = self.program_piece(window)?;
        let length = match chip {
            Chip::ProgramRam => self.prg_ram.len(),
            _ => self.prg_rom.len(),
        };
        let offset = bank * self.board.program_bank_size() + within;
        Some((chip, offset % length.max(1)))
    }

    /// Which picture window an address is in, and how far into its chip that is.
    fn picture_offset(&self, address: u16) -> (usize, usize) {
        let size = self.board.picture_bank_size();
        let address = address as usize & (8 * KB - 1);
        let window = address / size;
        let bank = match &self.board {
            Board::Mmc5(chip) => chip.bank_for_reader(window),
            board => board.picture_bank(window).0,
        };
        let offset = bank * size + address % size;
        (window, offset)
    }

    /// Where on the extra memory an address is, if it shows there.
    pub(crate) fn ram_offset(&self, address: u16) -> Option<usize> {
        if address < 0x6000 || self.prg_ram.is_empty() {
            return None;
        }
        let bank = match &self.board {
            Board::Mmc1(chip) => chip.ram_bank(self.prg_ram.len(), self.chr_ram.len())?,
            Board::Mmc5(chip) => {
                mmc5::memory_page(chip.program_banks[0].into(), self.prg_ram.len())?
            }
            board if board.mmc3().is_some_and(|chip| !chip.ram_enabled) => return None,
            _ => 0,
        };
        Some((bank * 8 * KB + (address as usize - 0x6000)) % self.prg_ram.len())
    }
}
