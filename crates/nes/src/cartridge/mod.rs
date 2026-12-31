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
mod mmc3;
mod namco108;

use alloc::collections::VecDeque;
use alloc::sync::Arc;
use alloc::vec::Vec;

pub use file::FileError;
pub use mmc1::Mmc1;
pub use mmc3::Mmc3;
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
}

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
            Board::Axrom { .. } => 7,
            Board::Gxrom { .. } => 66,
            Board::ColorDreams { .. } => 11,
            Board::Bnrom { .. } | Board::Nina001 { .. } => 34,
            Board::Camerica { .. } => 71,
            Board::Dxrom(_) => 206,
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
            Board::Axrom { .. } => "AxROM",
            Board::Gxrom { .. } => "GxROM",
            Board::ColorDreams { .. } => "Color Dreams",
            Board::Bnrom { .. } => "BNROM",
            Board::Nina001 { .. } => "NINA-001",
            Board::Camerica { .. } => "Camerica",
            Board::Dxrom(_) => "DxROM",
        }
    }

    /// The size of its program banks, in bytes.
    pub fn program_bank_size(&self) -> usize {
        match self {
            Board::Mmc3(_) | Board::Dxrom(_) => 8 * KB,
            Board::Axrom { .. }
            | Board::Gxrom { .. }
            | Board::ColorDreams { .. }
            | Board::Bnrom { .. }
            | Board::Nina001 { .. } => 32 * KB,
            _ => 16 * KB,
        }
    }

    /// The size of its picture banks, in bytes.
    pub fn picture_bank_size(&self) -> usize {
        match self {
            Board::Mmc1(_) | Board::Nina001 { .. } => 4 * KB,
            Board::Mmc3(_) | Board::Dxrom(_) => KB,
            _ => 8 * KB,
        }
    }

    /// The bank in the program window with a number, counting from `$8000`, and
    /// whether that window is fixed. A bank past the last one starts over.
    fn program_bank(&self, window: usize, banks: usize) -> (usize, bool) {
        match self {
            Board::Nrom | Board::Cnrom { .. } => (window, true),
            Board::Mmc1(chip) => chip.program_bank(window, banks),
            Board::Uxrom { bank } | Board::Camerica { bank, .. } => match window {
                0 => (*bank as usize, false),
                _ => (banks - 1, true),
            },
            Board::Mmc3(chip) => chip.program_bank(window, banks),
            Board::Axrom { bank, .. } | Board::Bnrom { bank } => (*bank as usize, false),
            Board::Gxrom { program_bank, .. }
            | Board::ColorDreams { program_bank, .. }
            | Board::Nina001 { program_bank, .. } => (*program_bank as usize, false),
            Board::Dxrom(chip) => chip.program_bank(window, banks),
        }
    }

    /// The same for the video chip's windows, counting from 0.
    fn picture_bank(&self, window: usize) -> (usize, bool) {
        match self {
            Board::Mmc1(chip) => (chip.picture_bank(window), false),
            Board::Cnrom { bank } => (*bank as usize, false),
            Board::Mmc3(chip) => (chip.picture_bank(window), false),
            Board::Gxrom { picture_bank, .. } | Board::ColorDreams { picture_bank, .. } => {
                (*picture_bank as usize, false)
            }
            Board::Nina001 { picture_banks, .. } => (picture_banks[window] as usize, false),
            Board::Dxrom(chip) => (chip.picture_bank(window), false),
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
    /// The shapes, or empty if the cartridge has memory for them instead.
    pub chr_rom: Arc<Vec<u8>>,
    /// Memory for shapes, or empty.
    pub chr_ram: Vec<u8>,
    /// Whether a battery keeps `prg_ram` while the console is off.
    pub battery: bool,
    /// How the screens are arranged by the board's own wires. Some boards can
    /// change it; see [`Cartridge::mirroring`].
    pub wiring: Mirroring,
    /// Memory for two more screens, or empty.
    pub extra_screens: Vec<u8>,
    /// The switching chip.
    pub board: Board,
    /// The latest switches, oldest first.
    pub switches: VecDeque<Switch>,
    /// How many switches to keep.
    pub most_switches: usize,
}

impl Cartridge {
    /// A cartridge with no extra memory. If there are no shapes, it gets 8 KB of
    /// memory for them.
    pub fn new(board: Board, prg_rom: Vec<u8>, chr_rom: Vec<u8>, wiring: Mirroring) -> Self {
        Self {
            prg_rom: Arc::new(prg_rom),
            prg_ram: Vec::new(),
            chr_ram: if chr_rom.is_empty() {
                alloc::vec![0; 8 * KB]
            } else {
                Vec::new()
            },
            chr_rom: Arc::new(chr_rom),
            battery: false,
            wiring,
            extra_screens: match wiring {
                Mirroring::FourScreens => alloc::vec![0; 2 * KB],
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
        windows.extend((0..32 * KB / size).map(|window| {
            let (bank, fixed) = self.board.program_bank(window, banks);
            let bank = bank % banks;
            Window {
                start: 0x8000 + (window * size) as u16,
                size,
                chip: Chip::ProgramRom,
                bank,
                offset: bank * size % self.prg_rom.len().max(1),
                fixed: fixed || banks == 1,
            }
        }));
        windows
    }

    /// What the video chip can see of the cartridge, in address order.
    pub fn picture_windows(&self) -> Vec<Window> {
        let size = self.board.picture_bank_size();
        let (chip, bytes) = self.shapes();
        let banks = (bytes.len() / size).max(1);
        (0..8 * KB / size)
            .map(|window| {
                let (bank, fixed) = self.board.picture_bank(window);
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
            Board::Mmc3(chip) => chip.banks[7] = bank as u8,
            Board::Gxrom { program_bank, .. }
            | Board::ColorDreams { program_bank, .. }
            | Board::Nina001 { program_bank, .. } => *program_bank = bank as u8,
            Board::Dxrom(chip) => chip.banks[7] = bank as u8,
        }
        showing(self)
    }

    /// How the screens are arranged now.
    pub fn mirroring(&self) -> Mirroring {
        if self.wiring == Mirroring::FourScreens {
            return self.wiring;
        }
        match &self.board {
            Board::Mmc1(chip) => chip.mirroring(),
            Board::Mmc3(chip) => chip.mirroring.unwrap_or(self.wiring),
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
        matches!(&self.board, Board::Mmc3(chip) if chip.interrupting)
    }

    /// What the processor sees at an address, or `None` if nothing answers.
    pub fn peek(&self, address: u16) -> Option<u8> {
        if address < 0x8000 {
            let offset = self.ram_offset(address)?;
            return self.prg_ram.get(offset).copied();
        }
        self.prg_rom.get(self.program_offset(address)?).copied()
    }

    /// The processor writes. In the program's addresses that can't change the
    /// program, so it is how most boards are told what to do. `cycle` is the
    /// current clock cycle.
    ///
    /// Returns the windows that changed, each with the bank it showed before.
    pub fn write(&mut self, address: u16, value: u8, cycle: u64) -> Vec<(usize, Window)> {
        if address < 0x8000 {
            let offset = self.ram_offset(address);
            let writable = !matches!(&self.board, Board::Mmc3(chip) if chip.ram_protected);
            if let Some(byte) = offset.and_then(|offset| self.prg_ram.get_mut(offset)) {
                if writable {
                    *byte = value;
                }
            }
            if !matches!(&self.board, Board::Nina001 { .. }) {
                return Vec::new();
            }
        }
        let before = self.board.clone();
        match &mut self.board {
            Board::Nrom => {}
            Board::Mmc1(chip) => chip.write(address, value, cycle),
            Board::Uxrom { bank } | Board::Cnrom { bank } => *bank = value,
            Board::Mmc3(chip) => chip.write(address, value),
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
        }
        if self.board == before {
            return Vec::new();
        }
        let after = [self.program_windows(), self.picture_windows()].concat();
        let board = core::mem::replace(&mut self.board, before);
        let earlier = [self.program_windows(), self.picture_windows()].concat();
        self.board = board;
        // Banks are only told apart by their place on the chip. When a board
        // changes how it divides things up, a window can stay as it was.
        after
            .into_iter()
            .filter_map(|now| {
                let was = earlier
                    .iter()
                    .find(|was| was.start == now.start && was.size == now.size);
                let was = was.filter(|was| was.chip == now.chip)?;
                (was.offset != now.offset).then_some((was.bank, now))
            })
            .collect()
    }

    /// Change a byte directly, ROM included. Returns whether there is one there.
    pub fn poke(&mut self, address: u16, value: u8) -> bool {
        if address < 0x8000 {
            let offset = self.ram_offset(address);
            let byte = offset.and_then(|offset| self.prg_ram.get_mut(offset));
            return byte.map(|byte| *byte = value).is_some();
        }
        let Some(offset) = self.program_offset(address) else {
            return false;
        };
        let byte = Arc::make_mut(&mut self.prg_rom).get_mut(offset);
        byte.map(|byte| *byte = value).is_some()
    }

    /// What the video chip sees at an address below `$2000`.
    pub fn picture_byte(&self, address: u16) -> u8 {
        let (_, bytes) = self.shapes();
        let offset = self.picture_offset(address) % bytes.len().max(1);
        bytes.get(offset).copied().unwrap_or(0)
    }

    /// The video chip writes, which only memory takes notice of.
    pub fn write_picture(&mut self, address: u16, value: u8) {
        if self.chr_ram.is_empty() {
            return;
        }
        let offset = self.picture_offset(address) % self.chr_ram.len();
        self.chr_ram[offset] = value;
    }

    /// The video chip has put an address on its wires. `dots` is how many dots
    /// it has drawn. Some boards count the picture's lines by listening to this.
    pub fn hear_picture_address(&mut self, address: u16, dots: u64) {
        if let Board::Mmc3(chip) = &mut self.board {
            chip.hear_picture_address(address, dots);
        }
    }

    /// The chip with the shapes, and its contents.
    fn shapes(&self) -> (Chip, &[u8]) {
        if self.chr_ram.is_empty() {
            (Chip::PictureRom, &self.chr_rom)
        } else {
            (Chip::PictureRam, &self.chr_ram)
        }
    }

    /// Which program window an address is in, and how far into it.
    fn program_window(&self, address: u16) -> Option<(usize, usize)> {
        let from_start = address.checked_sub(0x8000)? as usize;
        let size = self.board.program_bank_size();
        Some((from_start / size, from_start % size))
    }

    fn program_offset(&self, address: u16) -> Option<usize> {
        let (window, within) = self.program_window(address)?;
        let banks = self.program_banks();
        let bank = self.board.program_bank(window, banks).0 % banks;
        let size = self.board.program_bank_size();
        Some((bank * size + within) % self.prg_rom.len().max(1))
    }

    fn picture_offset(&self, address: u16) -> usize {
        let size = self.board.picture_bank_size();
        let address = address as usize & (8 * KB - 1);
        self.board.picture_bank(address / size).0 * size + address % size
    }

    /// Where on the extra memory an address is, if it shows there.
    fn ram_offset(&self, address: u16) -> Option<usize> {
        if address < 0x6000 || self.prg_ram.is_empty() {
            return None;
        }
        let bank = match &self.board {
            Board::Mmc1(chip) => chip.ram_bank(self.prg_ram.len(), self.chr_ram.len())?,
            Board::Mmc3(chip) if !chip.ram_enabled => return None,
            _ => 0,
        };
        Some((bank * 8 * KB + (address as usize - 0x6000)) % self.prg_ram.len())
    }
}
