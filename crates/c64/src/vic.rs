//! The VIC-II video chip, model 6569, as in European C64s.
//!
//! It draws 8 pixels on every clock cycle. It shares memory with the
//! processor: they take turns within each cycle, but on every eighth line the
//! chip needs more time to fetch the next row of characters, and pauses the
//! processor to get it. Those are called bad lines. It also pauses it to fetch
//! sprites, which are in `sprites.rs`.
//!
//! The rules here come from Christian Bauer's article "The MOS 6567/6569
//! video controller (VIC-II) and its application in the Commodore 64", and
//! the names of the counters follow it where they can.

use alloc::vec;
use alloc::vec::Vec;

use crate::records::{LineCycle, Purpose, SpriteShown, VideoRead};
use crate::sprites::Sprite;

/// Clock cycles in one line.
pub const CYCLES_PER_LINE: u8 = 63;
/// Lines in one frame, including the ones above and below the picture.
pub const LINES: u16 = 312;
/// Pixels across the picture, border included.
pub const WIDTH: usize = 384;
/// Pixels down the picture, border included.
pub const HEIGHT: usize = 272;

/// The line that is drawn at the top of the picture.
pub(crate) const FIRST_VISIBLE_LINE: u16 = 16;
/// The cycle that draws the leftmost 8 pixels of the picture.
const FIRST_VISIBLE_CYCLE: u8 = 14;
/// Where the chip reads when it has nothing to fetch.
pub(crate) const IDLE_ADDRESS: u16 = 0x3FFF;
/// How far into the picture the text area starts.
const TEXT_LEFT: usize = 32;

/// The red, green and blue of the 16 colors, as measured by Philip "Pepto"
/// Timmermann.
pub static PALETTE: [[u8; 3]; 16] = [
    [0x00, 0x00, 0x00], // Black
    [0xFF, 0xFF, 0xFF], // White
    [0x68, 0x37, 0x2B], // Red
    [0x70, 0xA4, 0xB2], // Cyan
    [0x6F, 0x3D, 0x86], // Purple
    [0x58, 0x8D, 0x43], // Green
    [0x35, 0x28, 0x79], // Blue
    [0xB8, 0xC7, 0x6F], // Yellow
    [0x6F, 0x4F, 0x25], // Orange
    [0x43, 0x39, 0x00], // Brown
    [0x9A, 0x67, 0x59], // Light red
    [0x44, 0x44, 0x44], // Dark gray
    [0x6C, 0x6C, 0x6C], // Medium gray
    [0x9A, 0xD2, 0x84], // Light green
    [0x6C, 0x5E, 0xB5], // Light blue
    [0x95, 0x95, 0x95], // Light gray
];

/// What the video chip can see: 16K of the C64's memory at a time, the
/// character shapes, and color memory.
#[derive(Debug, Clone, Copy)]
pub struct VideoMemory<'a> {
    /// All of the C64's memory.
    pub ram: &'a [u8; 0x10000],
    /// The character ROM, if there is one. It appears at `$1000` in the first
    /// and third 16K.
    pub characters: Option<&'a [u8]>,
    /// One color for each place on the screen.
    pub colors: &'a [u8; 0x0400],
    /// Where the 16K starts.
    pub bank: u16,
}

impl VideoMemory<'_> {
    /// What is there if the character ROM hides the RAM from the chip.
    pub(crate) fn rom_byte(&self, address: u16) -> Option<u8> {
        let has_rom = self.bank & 0x4000 == 0 && address & 0x3000 == 0x1000;
        let rom = self.characters.filter(|_| has_rom)?;
        rom.get(address as usize & 0x0FFF).copied()
    }
}

/// Eight pixels' worth of a character or a bitmap, on its way to the screen.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Cell {
    /// The pixels: one bit each, or two bits for each pair of pixels.
    pub pixels: u8,
    /// What the chip read from screen memory: the character's number, or two
    /// colors for a bitmap.
    pub character: u8,
    /// What it read from color memory.
    pub color: u8,
}

/// The video chip.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vic {
    /// The registers at `$D000`, as programs last wrote them. The ones that
    /// read back differently are described below.
    pub registers: [u8; 64],
    /// The line being drawn, from 0 to 311. The text area starts at line 51.
    pub line: u16,
    /// The clock cycle within the line, from 1 to 63.
    pub cycle: u8,
    /// How many frames have been finished.
    pub frame: u64,
    /// The value of `frame` when characters were last drawn where the border
    /// didn't cover them.
    pub last_text_frame: Option<u64>,
    /// The same for a bitmap.
    pub last_bitmap_frame: Option<u64>,
    /// Which of the 25 rows were a bitmap when they were last drawn.
    pub bitmap_rows: [bool; 25],
    /// Interrupts that have happened and not been cleared. Bit 0 is for
    /// reaching the chosen line, bit 1 for a sprite touching the picture and
    /// bit 2 for sprites touching each other. Bit 3 needs a light pen.
    pub interrupts: u8,
    /// Whether this is the line the program asked to be interrupted at.
    pub line_matched: bool,
    /// Whether the screen was switched on during line 48. If not, no
    /// characters are fetched for the whole frame.
    pub screen_enabled: bool,
    /// Whether this line fetches a new row of characters.
    pub bad_line: bool,
    /// How many cycles in a row the chip has been asking for the bus. It gets
    /// it after three, by which time the processor has finished any writes.
    pub bus_requested: u8,
    /// Whether there are characters to draw. If not, the chip draws from one
    /// fixed address.
    pub displaying: bool,
    /// Which of the 1,000 places on the screen is being drawn ("VC").
    pub position: u16,
    /// The place where the current row starts ("VCBASE").
    pub row_start: u16,
    /// Which of the 8 lines of the row is being drawn ("RC").
    pub character_line: u8,
    /// How far along the row the chip is ("VMLI").
    pub column: u8,
    /// The row of characters fetched on the last bad line.
    pub row_characters: [u8; 40],
    /// Their colors.
    pub row_colors: [u8; 40],
    /// The column whose color the chip has just tried to fetch without having
    /// the bus. It gets whatever the processor puts on the wires instead.
    pub missed_color: Option<u8>,
    /// Pixels on their way to being drawn. The last ones start as soon as the
    /// horizontal scroll says so.
    pub fetched: [Option<Cell>; 2],
    /// How many pixels to the right the picture is scrolled, 0 to 7. The chip
    /// only takes this from its register while it is fetching pixels.
    pub scroll_right: u8,
    /// The pixels being drawn. They move along one bit at a time, so the next
    /// one is always the top bit.
    pub drawing: Cell,
    /// Two bits that choose the color. In multicolor they come from a pair of
    /// pixels and last for two; otherwise one pixel sets the upper one.
    pub color_bits: u8,
    /// Whether the next pixel is the second of a pair.
    pub second_of_pair: bool,
    /// Whether the border covers what is being drawn.
    pub border: bool,
    /// Whether the line is above or below the text area.
    pub vertical_border: bool,
    /// Whether the chip has reached the bottom of the text area. The border
    /// covers the picture from the next line, or from the left edge of the text
    /// area if the chip hasn't got there yet on this one.
    pub bottom_reached: bool,
    /// The eight sprites.
    pub sprites: [Sprite; 8],
    /// The sprite, and which of its three bytes, that the chip has just tried to
    /// fetch without having the bus. If the processor is reading or writing one
    /// of the chip's own registers, it gets that instead.
    pub missed_byte: Option<(u8, u8)>,
    /// Which sprites have touched another one, with a bit for each. A program
    /// clears this by reading it at `$D01E`; looking at it here doesn't.
    pub touched_sprites: u8,
    /// Which sprites have touched the picture, not counting its background. A
    /// program clears this by reading it at `$D01F`.
    pub touched_picture: u8,
    /// The registers as they were one cycle ago. A change takes a moment to
    /// reach the pixels being drawn; see `draw` in the source.
    pub last_registers: [u8; 64],
    /// Memory forgets what isn't read for a while, so the chip reads five more
    /// places on every line to remind it. This is the next one, from `$3F00`.
    pub refresh: u8,
    /// The last byte the chip read. Reads from addresses where nothing is
    /// connected pick this up.
    pub last_read: u8,
    /// The picture: one color number per pixel, row by row.
    pub picture: Vec<u8>,
    /// What the chip did on each of the 63 cycles of a line, for people to look
    /// at. Like the picture, it is part this line and part the one before: cycles
    /// after `cycle` haven't been reached yet.
    pub line_cycles: [LineCycle; CYCLES_PER_LINE as usize],
    /// Each time a sprite has started so far in this frame, in order. This is for
    /// people to look at too. A program can use a sprite again further down, so
    /// `sprites` alone doesn't say where they all were.
    pub sprites_shown: Vec<SpriteShown>,
    /// The same for the last whole frame.
    pub last_sprites_shown: Vec<SpriteShown>,
}

impl Default for Vic {
    fn default() -> Self {
        Self {
            registers: [0; 64],
            line: 0,
            cycle: 0,
            frame: 0,
            last_text_frame: None,
            last_bitmap_frame: None,
            bitmap_rows: [false; 25],
            interrupts: 0,
            line_matched: false,
            screen_enabled: false,
            bad_line: false,
            bus_requested: 0,
            displaying: false,
            position: 0,
            row_start: 0,
            character_line: 0,
            column: 0,
            row_characters: [0; 40],
            row_colors: [0; 40],
            missed_color: None,
            fetched: [None; 2],
            scroll_right: 0,
            drawing: Cell::default(),
            color_bits: 0,
            second_of_pair: false,
            border: true,
            vertical_border: true,
            bottom_reached: true,
            sprites: [Sprite::default(); 8],
            missed_byte: None,
            touched_sprites: 0,
            touched_picture: 0,
            last_registers: [0; 64],
            refresh: 0,
            last_read: 0,
            picture: vec![0; WIDTH * HEIGHT],
            line_cycles: [LineCycle::default(); CYCLES_PER_LINE as usize],
            sprites_shown: Vec::new(),
            last_sprites_shown: Vec::new(),
        }
    }
}

impl Vic {
    const CONTROL_1: usize = 0x11;
    const LINE: usize = 0x12;
    const CONTROL_2: usize = 0x16;
    const MEMORY: usize = 0x18;
    const INTERRUPTS: usize = 0x19;
    const INTERRUPTS_ENABLED: usize = 0x1A;
    const TOUCHED_SPRITES: usize = 0x1E;
    const TOUCHED_PICTURE: usize = 0x1F;
    const BORDER_COLOR: usize = 0x20;
    const BACKGROUND: usize = 0x21;

    fn control_1(&self, bit: u8) -> bool {
        self.registers[Self::CONTROL_1] & bit != 0
    }

    /// Where the screen's characters are, within the 16K the chip sees.
    pub fn screen_memory(&self) -> u16 {
        (self.registers[Self::MEMORY] as u16 & 0xF0) << 6
    }

    /// Where the character shapes are, within the 16K the chip sees.
    pub fn character_memory(&self) -> u16 {
        (self.registers[Self::MEMORY] as u16 & 0x0E) << 10
    }

    /// Where the dots of a bitmap are, within the 16K the chip sees.
    pub fn bitmap_memory(&self) -> u16 {
        (self.registers[Self::MEMORY] as u16 & 0x08) << 10
    }

    /// The line to interrupt at.
    pub fn interrupt_line(&self) -> u16 {
        (self.registers[Self::CONTROL_1] as u16 & 0x80) << 1 | self.registers[Self::LINE] as u16
    }

    /// The line number programs see. The change from 311 to 0 shows up one
    /// cycle late.
    pub fn shown_line(&self) -> u16 {
        if self.line == 0 && self.cycle == 1 {
            LINES - 1
        } else {
            self.line
        }
    }

    /// Whether the chip is asking for an interrupt.
    pub fn interrupting(&self) -> bool {
        self.interrupts & self.registers[Self::INTERRUPTS_ENABLED] & 0x0F != 0
    }

    /// Whether the chip is asking the processor to stay off the bus.
    pub fn wants_bus(&self) -> bool {
        self.bus_requested > 0
    }

    /// Whether the chip has the bus, which cuts the processor off from
    /// everything else.
    pub fn has_bus(&self) -> bool {
        self.bus_requested > 3
    }

    /// Whether the picture has characters in it, from this frame or the one
    /// before. It has none if the program has switched the screen off.
    pub fn shows_text(&self) -> bool {
        self.is_recent(self.last_text_frame)
    }

    /// Whether any of the picture is a bitmap, from this frame or the one before.
    pub fn shows_bitmap(&self) -> bool {
        self.is_recent(self.last_bitmap_frame)
    }

    fn is_recent(&self, frame: Option<u64>) -> bool {
        frame.is_some_and(|frame| frame >= self.frame.saturating_sub(1))
    }

    /// Where in the picture the next pixels will appear, as the x and y of the first
    /// of 8 pixels. `None` while the beam is outside the picture.
    pub fn beam(&self) -> Option<(usize, usize)> {
        let y = self.line.checked_sub(FIRST_VISIBLE_LINE)? as usize;
        let x = self.cycle.checked_sub(FIRST_VISIBLE_CYCLE)? as usize * 8;
        (x < WIDTH && y < HEIGHT).then_some((x, y))
    }

    /// Run one clock cycle.
    pub fn tick(&mut self, memory: &VideoMemory) {
        self.cycle += 1;
        if self.cycle > CYCLES_PER_LINE {
            self.cycle = 1;
            self.line += 1;
            if self.line >= LINES {
                self.line = 0;
                self.screen_enabled = false;
                self.row_start = 0;
                self.refresh = 0xFF;
            }
        }

        let matched = self.shown_line() == self.interrupt_line();
        if matched && !self.line_matched {
            self.interrupts |= 0x01;
        }
        self.line_matched = matched;

        let screen_on = self.control_1(0x10);
        let scroll_down = self.registers[Self::CONTROL_1] & 0b111;
        self.screen_enabled |= self.line == 0x30 && screen_on;
        self.bad_line = self.screen_enabled
            && (0x30..=0xF7).contains(&self.line)
            && self.line as u8 & 0b111 == scroll_down;

        self.find_text_area();
        if self.cycle == 1 {
            self.vertical_border |= self.bottom_reached;
        }
        self.draw();
        self.last_registers = self.registers;
        let mut first = if (16..=55).contains(&self.cycle) {
            self.scroll_right = self.registers[Self::CONTROL_2] & 0b111;
            self.fetch_pixels(memory)
        } else {
            let (mut address, mut purpose) = (IDLE_ADDRESS, Purpose::Nothing);
            if (11..=15).contains(&self.cycle) {
                (address, purpose) = (0x3F00 | self.refresh as u16, Purpose::Refresh);
                self.refresh = self.refresh.wrapping_sub(1);
            }
            memory.look(address, purpose, None)
        };
        // Only now: when a row starts partway along a line, the chip fetches its
        // first character at once, but its first pixels a cycle later.
        self.displaying |= self.bad_line;

        match self.cycle {
            14 => {
                self.position = self.row_start;
                self.column = 0;
                if self.bad_line {
                    self.character_line = 0;
                }
            }
            58 => {
                if self.character_line == 7 {
                    self.row_start = self.position;
                    self.displaying = self.bad_line;
                }
                if self.displaying {
                    self.character_line = (self.character_line + 1) & 0b111;
                }
            }
            CYCLES_PER_LINE if self.line == LINES - 1 => {
                self.frame += 1;
                self.finish_sprites_shown();
            }
            _ => {}
        }

        self.count_sprite_rows();
        let wants_row = self.bad_line && (12..=54).contains(&self.cycle);
        if wants_row || self.wants_sprite() {
            self.bus_requested = self.bus_requested.saturating_add(1);
        } else {
            self.bus_requested = 0;
        }
        let mut second = None;
        if wants_row && self.cycle >= 15 {
            second = self.fetch_character(memory);
        }
        if let Some(for_sprite) = self.fetch_sprite(memory) {
            (first, second) = for_sprite;
        }
        self.last_read = first.value;
        self.note_cycle(LineCycle {
            first,
            second,
            asked_to_wait: self.wants_bus(),
            waited: false,
        });
    }

    /// Fetch the next character of the row, and its color. Returns what it read, if
    /// it had the bus.
    fn fetch_character(&mut self, memory: &VideoMemory) -> Option<VideoRead> {
        let column = self.column as usize % 40;
        if !self.has_bus() {
            // The processor still has the bus, so the chip sees nothing. The
            // wires to color memory are different; see `overhear`.
            self.row_characters[column] = 0xFF;
            self.missed_color = Some(column as u8);
            return None;
        }
        let address = self.screen_memory() | self.position;
        let purpose = if self.control_1(0x20) {
            Purpose::BitmapColors
        } else {
            Purpose::Character
        };
        let read = memory.look(address, purpose, None);
        self.row_characters[column] = read.value;
        self.row_colors[column] = memory.colors[self.position as usize & 0x03FF] & 0x0F;
        Some(read)
    }

    /// Tell the chip what the processor has just read or written, and whether
    /// that was one of the chip's own registers. If the chip was after a color or
    /// part of a sprite and didn't have the bus, this is what it gets.
    pub fn overhear(&mut self, value: u8, own_register: bool) {
        if let Some(column) = self.missed_color.take() {
            self.row_colors[column as usize % 40] = value & 0x0F;
        }
        if let Some((number, byte)) = self.missed_byte.take() {
            if own_register {
                self.sprites[number as usize % 8].fetched[byte as usize % 3] = value;
            }
        }
    }

    /// Fetch one line of one character, or 8 dots of a bitmap.
    fn fetch_pixels(&mut self, memory: &VideoMemory) -> VideoRead {
        let (extended, bitmap) = (self.control_1(0x40), self.control_1(0x20));
        let mut cell = Cell::default();
        let (address, purpose) = if self.displaying {
            let column = self.column as usize % 40;
            cell.character = self.row_characters[column];
            cell.color = self.row_colors[column];
            let place = if bitmap {
                self.bitmap_memory() | self.position << 3
            } else {
                self.character_memory() | (cell.character as u16) << 3
            };
            if !self.vertical_border {
                let last_frame = if bitmap {
                    &mut self.last_bitmap_frame
                } else {
                    &mut self.last_text_frame
                };
                *last_frame = Some(self.frame);
            }
            if let Some(row) = self.bitmap_rows.get_mut(self.position as usize / 40) {
                *row = bitmap;
            }
            self.position = (self.position + 1) & 0x03FF;
            self.column += 1;
            (place | self.character_line as u16, Purpose::Dots)
        } else {
            (IDLE_ADDRESS, Purpose::Nothing)
        };
        let address = if extended { address & !0x0600 } else { address };
        let read = memory.look(address, purpose, None);
        cell.pixels = read.value;
        self.fetched[0] = Some(cell);
        read
    }

    /// Draw 8 pixels.
    ///
    /// The processor may have just changed a register. Colors are looked up
    /// last, so a new one shows from the second of the 8 pixels. Multicolor
    /// changes which colors are used from the fifth, but only groups the
    /// pixels into pairs from the eighth. Extended color starts at the fifth
    /// and stops at the seventh. The scroll waits for the next 8.
    fn draw(&mut self) {
        let mut cell = self.fetched[1].take();
        self.fetched[1] = self.fetched[0].take();
        let x = self.cycle.checked_sub(FIRST_VISIBLE_CYCLE);
        let x = x.map(|x| x as usize * 8).filter(|&x| x < WIDTH);
        let Some(x) = x else {
            // Nobody can see this, but sprites can still touch here.
            self.draw_sprites(&mut [0; 8], &[false; 8], &[true; 8]);
            return;
        };
        let (before, now) = (self.last_registers, self.registers);
        let modes = |registers: &[u8; 64]| {
            let multicolor = registers[Self::CONTROL_2] & 0x10;
            (registers[Self::CONTROL_1] & 0x60, multicolor)
        };
        let (mode_before, multicolor_before) = modes(&before);
        let (mode_now, multicolor_now) = modes(&now);

        let edges = |registers: &[u8; 64]| {
            let wide = registers[Self::CONTROL_2] & 0x08 != 0;
            let (left, right) = if wide { (0, 320) } else { (7, 311) };
            (TEXT_LEFT + left, TEXT_LEFT + right)
        };

        let mut pixels = [0; 8];
        let (mut drawn, mut border) = ([false; 8], [false; 8]);
        for (offset, pixel) in pixels.iter_mut().enumerate() {
            let (left, right) = edges(if offset < 7 { &before } else { &now });
            if x + offset == right {
                self.border = true;
            } else if x + offset == left {
                self.vertical_border |= self.bottom_reached;
                if !self.vertical_border {
                    self.border = false;
                }
            }
            if offset == self.scroll_right as usize {
                if let Some(cell) = cell.take() {
                    if self.vertical_border {
                        self.drawing.pixels = 0;
                    } else {
                        self.drawing = cell;
                    }
                    self.second_of_pair = false;
                }
            }
            let multicolor = if offset < 7 {
                multicolor_before
            } else {
                multicolor_now
            };
            let colors = if offset == 0 { &before } else { &now };
            let mode = match offset {
                0..=3 => mode_before | multicolor_before,
                4..=5 => mode_before | mode_now | multicolor_now,
                _ => mode_now | multicolor_now,
            };
            self.next_color_bits(multicolor != 0, mode & 0x20 != 0);
            let color = if self.border {
                colors[Self::BORDER_COLOR]
            } else {
                self.text_color(mode, |number| colors[Self::BACKGROUND + number as usize])
            };
            *pixel = color & 0x0F;
            drawn[offset] = !self.vertical_border && self.color_bits & 0b10 != 0;
            border[offset] = self.border;
        }
        self.draw_sprites(&mut pixels, &drawn, &border);

        let row = self.line.checked_sub(FIRST_VISIBLE_LINE);
        let start = row.map(|y| y as usize * WIDTH + x);
        if let Some(target) = start.and_then(|start| self.picture.get_mut(start..start + 8)) {
            target.copy_from_slice(&pixels);
        }
    }

    /// Take the next pixel from the ones being drawn. In multicolor, each
    /// character's color says whether its pixels go in pairs. A bitmap's all do.
    fn next_color_bits(&mut self, multicolor: bool, bitmap: bool) {
        let pixels = self.drawing.pixels;
        if multicolor && (bitmap || self.drawing.color & 0x08 != 0) {
            if !self.second_of_pair {
                self.color_bits = pixels >> 6;
            }
            self.second_of_pair = !self.second_of_pair;
        } else {
            self.color_bits = pixels >> 6 & 0b10;
            self.second_of_pair = true;
        }
        self.drawing.pixels = pixels << 1;
    }

    /// The color of a pixel of the text area. The mode has bit 6 set for
    /// extended color, bit 5 for bitmap and bit 4 for multicolor.
    fn text_color(&self, mode: u8, background: impl Fn(u8) -> u8) -> u8 {
        let Cell {
            character, color, ..
        } = self.drawing;
        let foreground = self.color_bits & 0b10 != 0;
        match mode {
            0x00 if foreground => color,
            0x00 => background(0),
            0x10 if color & 0x08 != 0 => match self.color_bits {
                0b11 => color & 0x07,
                pair => background(pair),
            },
            0x10 if foreground => color & 0x07,
            0x10 => background(0),
            0x20 if foreground => character >> 4,
            0x20 => character & 0x0F,
            0x30 => match self.color_bits {
                0b00 => background(0),
                0b01 => character >> 4,
                0b10 => character & 0x0F,
                _ => color,
            },
            0x40 if foreground => color,
            0x40 => background(character >> 6),
            // The chip has no use for the other combinations, and shows black.
            _ => 0,
        }
    }

    /// Look for the top and bottom of the text area. The chip does this on
    /// every cycle, so switching between 24 and 25 rows for a moment, anywhere
    /// along the right line, is enough to open or close the border.
    fn find_text_area(&mut self) {
        let tall = self.control_1(0x08);
        let (top, bottom) = if tall { (51, 251) } else { (55, 247) };
        if self.line == bottom {
            self.bottom_reached = true;
        } else if self.line == top && self.control_1(0x10) {
            self.bottom_reached = false;
            self.vertical_border = false;
        }
    }

    /// Look at a register without changing anything.
    pub fn peek(&self, register: u8) -> u8 {
        let register = register as usize & 0x3F;
        let stored = self.registers[register];
        match register {
            Self::CONTROL_1 => stored & 0x7F | (self.shown_line() >> 1) as u8 & 0x80,
            Self::LINE => self.shown_line() as u8,
            // Where the light pen is.
            0x13 | 0x14 => 0,
            // Bits that aren't connected read as 1.
            Self::CONTROL_2 => stored | 0xC0,
            Self::MEMORY => stored | 0x01,
            Self::INTERRUPTS => self.interrupts | 0x70 | (self.interrupting() as u8) << 7,
            Self::INTERRUPTS_ENABLED => stored | 0xF0,
            Self::TOUCHED_SPRITES => self.touched_sprites,
            Self::TOUCHED_PICTURE => self.touched_picture,
            0x20..=0x2E => stored | 0xF0,
            0x2F..=0x3F => 0xFF,
            _ => stored,
        }
    }

    /// Read a register as a program does. That clears the records of what sprites
    /// have touched.
    pub fn read(&mut self, register: u8) -> u8 {
        let value = self.peek(register);
        match register as usize & 0x3F {
            Self::TOUCHED_SPRITES => self.touched_sprites = 0,
            Self::TOUCHED_PICTURE => self.touched_picture = 0,
            _ => {}
        }
        value
    }

    /// Write a register as a program does.
    pub fn write(&mut self, register: u8, value: u8) {
        let register = register as usize & 0x3F;
        self.registers[register] = value;
        if register == Self::INTERRUPTS {
            // Writing a 1 clears that interrupt.
            self.interrupts &= !value;
        }
        if register == Self::TALL {
            self.choose_tall(value);
        }
    }
}
