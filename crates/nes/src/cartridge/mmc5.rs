//! Nintendo's MMC5, in Castlevania III and some twenty others.

use super::KB;

/// How many of the processor's cycles the picture has to be quiet for, before the chip takes it
/// that no picture is being drawn.
const QUIET_CYCLES: u8 = 3;
/// How many lines a picture has.
const LINES: u8 = 240;

/// The MMC5, the largest chip that Nintendo put in cartridges. It has banks in four sizes, 1 KB of
/// memory of its own, and a multiplier. It knows which line is being drawn.
///
/// Nobody tells it about the picture. It listens to what the video chip reads, and works the rest
/// out: where a line begins, and whether a shape is for a sprite. It also overhears what a program
/// writes to `$2000` and `$2001`, which pass the cartridge on their way to the video chip.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mmc5 {
    /// How the program is divided up (`$5100`). 0 is one piece of 32 KB, 1 is two of 16 KB, 2 is
    /// one of 16 KB and two of 8 KB, and 3 is four of 8 KB.
    pub program_mode: u8,
    /// How large the pieces of shapes are (`$5101`), from 8 KB for 0 to 1 KB for 3.
    pub picture_mode: u8,
    /// The program's memory ignores writes unless these are 2 and 1 (`$5102` and `$5103`).
    pub protect: [u8; 2],
    /// What its own memory is for (`$5104`). 0 is a screen, 1 is colors and shapes for each tile, 2 is
    /// data, and 3 is data that can't change.
    pub extra_mode: u8,
    /// What shows in each of the four places for screens, two bits for each (`$5105`). 0 and 1 are
    /// the console's screens, 2 is its own memory, and 3 is one tile everywhere.
    pub screens: u8,
    /// That one tile (`$5106`).
    pub fill_tile: u8,
    /// Its colors (`$5107`).
    pub fill_colors: u8,
    /// The banks of the program, in pieces of 8 KB (`$5113` to `$5117`). The first is for `$6000`,
    /// and is always memory. In the next three the highest bit chooses between ROM and memory, and the
    /// last is always ROM.
    pub program_banks: [u8; 5],
    /// Where the banks of shapes begin, in pieces of 1 KB (`$5120` to `$512B`). The first eight are for
    /// sprites. The last four are for the background while sprites are tall.
    ///
    /// A program counts banks in the size that is in use. The chip works this out when it is told, so
    /// it stays the same when the size changes.
    pub picture_banks: [u16; 12],
    /// The numbers that a program stored for those.
    pub picture_numbers: [u8; 12],
    /// Whether the last of those that a program chose was one of the last four. That decides which
    /// it sees itself.
    pub background_last: bool,
    /// Two more bits for the next bank of shapes that a program chooses (`$5130`).
    pub high_bits: u8,
    /// The line to interrupt at (`$5203`). With 0 there is none.
    pub target: u8,
    /// Whether it may interrupt (`$5204`).
    pub enabled: bool,
    /// It has reached that line, and a program hasn't read that yet. It interrupts if it may.
    pub interrupting: bool,
    /// The two numbers to multiply (`$5205` and `$5206`).
    pub factors: [u8; 2],

    /// Whether sprites are tall, as it has overheard.
    pub tall: bool,
    /// Whether the video chip shows anything, as it has overheard.
    pub showing: bool,
    /// Whether it thinks that a picture is being drawn.
    pub drawing: bool,
    /// The line it has counted to.
    pub line: u8,
    /// How many reads it has heard since that line began. Reads 128 to 159 are for sprites.
    pub reads: u16,
    /// The address that the video chip read last.
    pub last_address: u16,
    /// How many times running that was the same address in the screens. The third time is where a
    /// line begins. 0 after a rest.
    pub same: u8,
    /// How many of the processor's cycles ago that was.
    pub quiet_for: u8,
}

/// Who asks for a shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reader {
    /// The video chip, for the background.
    Background,
    /// The video chip, for a sprite.
    Sprites,
    /// A program, through `$2007`, while no picture is drawn.
    Program,
}

impl Default for Mmc5 {
    fn default() -> Self {
        Self {
            program_mode: 3,
            picture_mode: 3,
            protect: [1, 2],
            extra_mode: 3,
            screens: 0,
            fill_tile: 0,
            fill_colors: 0,
            program_banks: [0, 0, 0, 0, 0xFF],
            picture_banks: core::array::from_fn(|register| register as u16),
            picture_numbers: core::array::from_fn(|register| register as u8),
            background_last: false,
            high_bits: 0,
            target: 0,
            enabled: false,
            interrupting: false,
            factors: [0xFF; 2],
            tall: false,
            showing: false,
            drawing: false,
            line: 0,
            reads: 0,
            last_address: 0,
            same: 0,
            quiet_for: 0,
        }
    }
}

impl Mmc5 {
    /// Who it thinks is asking, going by how many reads there have been in this line.
    pub fn reader(&self) -> Reader {
        match self.reads {
            _ if !self.drawing => Reader::Program,
            128..=159 => Reader::Sprites,
            _ => Reader::Background,
        }
    }

    /// What the two numbers make.
    pub fn product(&self) -> u16 {
        u16::from(self.factors[0]) * u16::from(self.factors[1])
    }

    /// The reset button. It puts back whatever a program needs to start, and leaves the rest.
    pub(super) fn reset(&mut self) {
        let new = Self::default();
        self.program_mode = new.program_mode;
        self.program_banks[4] = new.program_banks[4];
        self.protect = new.protect;
        self.extra_mode = new.extra_mode;
        self.high_bits = new.high_bits;
        self.enabled = new.enabled;
    }

    /// Whether the program's memory can be written.
    pub(super) fn is_writable(&self) -> bool {
        self.protect == [2, 1]
    }

    /// What is in the piece of 8 KB with a number, counting from `$8000`: whether it is ROM, and its
    /// bank.
    pub(super) fn program_bank(&self, window: usize) -> (bool, usize) {
        let (register, pieces) = match (self.program_mode & 3, window) {
            (0, _) => (4, 4),
            (1 | 2, 0 | 1) => (2, 2),
            (1, _) => (4, 2),
            _ => (window + 1, 1),
        };
        let told = self.program_banks[register];
        let is_rom = register == 4 || told & 0x80 != 0;
        let first = usize::from(told & 0x7F) & !(pieces - 1);
        (is_rom, first | window & (pieces - 1))
    }

    /// Make a bank show from `$A000`, or in the larger piece that is there.
    pub(super) fn show_program_bank(&mut self, bank: usize) {
        let register = if self.program_mode & 3 == 0 { 4 } else { 2 };
        self.program_banks[register] = 0x80 | bank as u8;
    }

    /// The register for 1 KB of shapes, and which bank of 1 KB that leads to.
    fn picture_bank(&self, window: usize, in_background_set: bool) -> usize {
        // A larger piece listens to the last of the registers that it covers.
        let pieces = 8 >> (self.picture_mode & 3);
        let last = window | (pieces - 1);
        let register = if in_background_set {
            8 + last % 4
        } else {
            last
        };
        usize::from(self.picture_banks[register]) & !(pieces - 1) | (window % pieces)
    }

    /// The bank of 1 KB that sprites see.
    pub(super) fn sprites_bank(&self, window: usize) -> usize {
        self.picture_bank(window, false)
    }

    /// The bank of 1 KB that the background sees. It only has its own while sprites are tall.
    /// This is for when the picture is on. The chip only knows that it is if a program said so at
    /// `$2001`, and not at one of the addresses where that repeats.
    pub(super) fn background_bank(&self, window: usize) -> usize {
        self.picture_bank(window, self.tall)
    }

    /// The bank of 1 KB that whoever asks now gets.
    pub(super) fn bank_for_reader(&self, window: usize) -> usize {
        let in_background_set = match self.reader() {
            Reader::Background => self.showing,
            Reader::Sprites => false,
            Reader::Program => self.background_last,
        };
        self.picture_bank(window, self.tall && in_background_set)
    }

    /// Which of the four things shows in one of the places for screens.
    pub(super) fn screen(&self, place: usize) -> u8 {
        self.screens >> (place * 2) & 3
    }

    /// Whether the video chip can see its memory as a screen. While that is for data, it sees zeros.
    pub(super) fn memory_is_for_pictures(&self) -> bool {
        self.extra_mode & 3 < 2
    }

    /// What a byte in its memory becomes when a program writes there. `None` if it stays.
    pub(super) fn memory_takes(&self, value: u8) -> Option<u8> {
        match self.extra_mode & 3 {
            2 => Some(value),
            3 => None,
            // The video chip has to be reading, or else the byte that was there is lost.
            _ => Some(if self.drawing { value } else { 0 }),
        }
    }

    /// What it answers the processor from `$5000` to `$5BFF`.
    pub(super) fn peek(&self, address: u16) -> Option<u8> {
        let [low, high] = self.product().to_le_bytes();
        match address {
            0x5204 => Some(u8::from(self.interrupting) << 7 | u8::from(self.drawing) << 6),
            0x5205 => Some(low),
            0x5206 => Some(high),
            _ => None,
        }
    }

    /// The processor has read an address, which tells the chip something.
    pub(super) fn was_read(&mut self, address: u16) {
        match address {
            0x5204 => self.interrupting = false,
            // The processor reads this when the video chip interrupts, at the end of a picture.
            0xFFFA | 0xFFFB => {
                self.rest();
                self.interrupting = false;
                self.line = 0;
            }
            _ => {}
        }
    }

    /// The processor writes from `$5000` to `$5BFF`.
    pub(super) fn write(&mut self, address: u16, value: u8) {
        match address {
            0x5100 => self.program_mode = value & 3,
            0x5101 => self.picture_mode = value & 3,
            0x5102 => self.protect[0] = value & 3,
            0x5103 => self.protect[1] = value & 3,
            0x5104 => self.extra_mode = value & 3,
            0x5105 => self.screens = value,
            0x5106 => self.fill_tile = value,
            0x5107 => self.fill_colors = value & 3,
            0x5113 => self.program_banks[0] = value & 0x0F,
            0x5114..=0x5117 => self.program_banks[usize::from(address - 0x5113)] = value,
            0x5120..=0x512B => {
                let register = usize::from(address - 0x5120);
                let number = u16::from(self.high_bits & 3) << 8 | u16::from(value);
                // The chip has ten wires for this, so the highest bits are lost in a larger size.
                self.picture_banks[register] = number << (3 - (self.picture_mode & 3)) & 0x3FF;
                self.picture_numbers[register] = value;
                self.background_last = address >= 0x5128;
            }
            0x5130 => self.high_bits = value & 3,
            0x5203 => self.target = value,
            0x5204 => self.enabled = value & 0x80 != 0,
            0x5205 => self.factors[0] = value,
            0x5206 => self.factors[1] = value,
            _ => {}
        }
    }

    /// What a program last told it at an address, as far as it keeps that.
    pub(super) fn register_at(&self, address: u16) -> Option<u8> {
        Some(match address {
            0x5100 => self.program_mode,
            0x5101 => self.picture_mode,
            0x5102 => self.protect[0],
            0x5103 => self.protect[1],
            0x5104 => self.extra_mode,
            0x5105 => self.screens,
            0x5106 => self.fill_tile,
            0x5107 => self.fill_colors,
            0x5113..=0x5117 => self.program_banks[usize::from(address - 0x5113)],
            0x5120..=0x512B => self.picture_numbers[usize::from(address - 0x5120)],
            0x5130 => self.high_bits,
            0x5203 => self.target,
            0x5204 => u8::from(self.enabled) << 7,
            0x5205 => self.factors[0],
            0x5206 => self.factors[1],
            _ => return None,
        })
    }

    /// It overhears what a program tells the video chip. It only knows the real addresses, and not
    /// the others where the video chip answers too.
    pub(super) fn hear_store(&mut self, address: u16, value: u8) {
        match address {
            0x2000 => self.tall = value & 0x20 != 0,
            0x2001 => {
                self.showing = value & 0x18 != 0;
                if !self.showing {
                    self.rest();
                }
            }
            _ => {}
        }
    }

    /// The video chip begins to read.
    ///
    /// At the end of a line it reads the next line's first tile twice and throws it away, and then
    /// reads it again to draw it. Nowhere else does it read a screen three times in the same place. So that is
    /// how the chip knows that a line begins. It acts on it at the read after those.
    pub(super) fn picture_read_begins(&mut self, address: u16) {
        self.quiet_for = 0;
        self.reads = self.reads.saturating_add(1);
        if self.same == 3 {
            self.same = 0;
            self.reads = 1;
            self.begin_line();
        }
        let in_screens = address & 0x3000 == 0x2000;
        self.same = match in_screens {
            true if self.last_address == address => self.same.saturating_add(1),
            _ => in_screens.into(),
        };
        if self.same == 3 {
            // This one is the first of the new line.
            self.reads = 0;
        }
        self.last_address = address;
    }

    fn begin_line(&mut self) {
        if !self.drawing {
            self.drawing = true;
            self.line = 0;
            // One from the last picture that nobody answered is over.
            self.interrupting = false;
            return;
        }
        self.line = self.line.saturating_add(1);
        // No picture has that many, unless something else reads like one.
        if self.line >= LINES {
            self.drawing = false;
            self.line = 0;
            self.interrupting = false;
        } else if self.line == self.target {
            self.interrupting = true;
        }
    }

    /// One of the processor's cycles goes by.
    pub(super) fn tick(&mut self) {
        self.quiet_for = self.quiet_for.saturating_add(1);
        if self.quiet_for >= QUIET_CYCLES {
            self.rest();
        }
    }

    /// No picture is being drawn.
    ///
    /// It starts counting the same reads over. The next picture can begin where this one ended, and
    /// then the first line would seem to begin too early.
    fn rest(&mut self) {
        self.drawing = false;
        self.same = 0;
    }
}

/// Which piece of 8 KB of the cartridge's memory a program gets by a number, if there is one.
///
/// Two of its bits choose a piece of a chip, and the next chooses between two chips. Boards have
/// one chip or two, of 8 or 32 KB.
pub(super) fn memory_page(number: usize, size: usize) -> Option<usize> {
    let (chip, page) = (number >> 2 & 1, number & 3);
    match size.div_ceil(8 * KB) {
        0 => None,
        1 => (chip == 0).then_some(0),
        2 => Some(chip),
        pages @ 3..=4 => (chip == 0).then_some(page % pages),
        // A file can ask for 40 KB: one chip of each size.
        5 => Some(if chip == 0 { page } else { 4 }),
        pages @ 6..=15 => Some((number & 7) % pages),
        // No game had this much. The chip has one more wire for it.
        _ => Some(number & 15),
    }
}
