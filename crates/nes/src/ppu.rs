//! The video chip, which Nintendo calls the PPU.
//!
//! It draws one dot at a time, three for every cycle of the processor: 341 dots
//! in a line and 262 lines in a picture, of which 256 by 240 can be seen. As it
//! goes it reads the background and the shapes from the console's screen memory
//! and the cartridge. Between pictures it rests, and programs use that time to
//! change what it will read.

use alloc::boxed::Box;
use alloc::vec;

use crate::cartridge::Cartridge;

/// The width of the picture in pixels.
pub const WIDTH: usize = 256;
/// The height of the picture in pixels.
pub const HEIGHT: usize = 240;
/// Dots in a line, counting the ones nobody sees.
pub const LINE_DOTS: u16 = 341;
/// Lines in a picture, counting the ones nobody sees.
pub const LINES: u16 = 262;

/// The line in which programs are told that the picture is finished.
const VBLANK_LINE: u16 = 241;
/// The line before the first one that shows. The chip gets ready in it.
const PREPARE_LINE: u16 = LINES - 1;

/// How many dots it takes to notice, for the length of a line, that it was told to
/// show something.
const SHOWING_DELAY: u8 = 1;

/// How long a value stays on the chip's wires, in dots: about 600 milliseconds.
const FADE_DOTS: u64 = 3_220_000;

/// The sprites that show in the line being drawn.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LineSprite {
    /// How far from the left it starts.
    pub x: u8,
    /// Its colors, flipping and whether it is behind the background, as in the
    /// third byte of a sprite.
    pub attributes: u8,
    /// The low bit of each of its eight pixels in this line, leftmost highest.
    pub low: u8,
    /// The high bit of each of them.
    pub high: u8,
}

/// The piece of background being read, and the ones waiting to be drawn.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Background {
    /// Which shape comes next.
    pub tile: u8,
    /// Which of the four sets of colors it uses.
    pub colors: u8,
    /// The low bits of its pixels in this line.
    pub low: u8,
    /// The high bits.
    pub high: u8,
    /// The low bits of the next 16 pixels, the first of them highest.
    pub low_pixels: u16,
    /// Their high bits.
    pub high_pixels: u16,
    /// The low bit of the colors each uses.
    pub low_colors: u16,
    /// The high bit.
    pub high_colors: u16,
}

/// The search for the sprites in the next line, which goes on while this one is
/// drawn.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SpriteSearch {
    /// The byte last read, which programs can see.
    pub latch: u8,
    /// How many bytes it has copied to `line_sprites`.
    pub copied: u8,
    /// How many more bytes to copy of the sprite it has found.
    pub left: u8,
    /// Whether it has been through them all.
    pub done: bool,
    /// Whether the first sprite is one of those it found.
    pub has_first: bool,
}

/// The video chip.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ppu {
    /// The register at `$2000`: where it finds things, the size of sprites, and
    /// whether to interrupt when a picture is finished.
    pub control: u8,
    /// The register at `$2001`: what it shows.
    pub mask: u8,
    /// The picture is finished, and nobody has asked about it yet.
    pub vblank: bool,
    /// The first sprite has touched the background in this picture.
    pub sprite_zero_hit: bool,
    /// It has seen more than eight sprites in a line. How it looks for a ninth
    /// is faulty, so this is sometimes wrong, as on the real chip.
    pub sprite_overflow: bool,

    /// Where in `sprites` it reads or writes next.
    pub sprite_address: u8,
    /// Its memory for sprites: 64 of them, four bytes each. Those are the line
    /// above it, its shape, its attributes, and how far from the left it is.
    pub sprites: [u8; 256],
    /// The sprites it has found for the next line.
    pub line_sprites: [u8; 32],
    /// How it is getting on with finding them.
    pub search: SpriteSearch,
    /// The sprites in the line being drawn.
    pub loaded: [LineSprite; 8],
    /// How many of those there are.
    pub loaded_count: u8,
    /// Whether the first of them is the first of all.
    pub loaded_first: bool,

    /// Where it reads next, or where the program does. While it draws, this is
    /// also how it keeps its place: which screen, row and column. (Known as v)
    pub address: u16,
    /// Where the next picture starts, or an address half written. (Known as t)
    pub next_address: u16,
    /// How many pixels to skip in the first column. (Known as x)
    pub fine_x: u8,
    /// The next write to `$2005` or `$2006` is the second of two. (Known as w)
    pub second_write: bool,
    /// What a program's last read from `$2007` found, which its next one gets.
    pub read_buffer: u8,
    /// The dot at which a program last read `$2007`. The chip misses a second
    /// read right after.
    pub last_data_read: u64,
    /// The background being drawn.
    pub background: Background,

    /// The console's memory for backgrounds: two screens of 1 KB each.
    pub screens: Box<[u8; 0x800]>,
    /// The colors in use: four sets for backgrounds, then four for sprites.
    pub palette: [u8; 32],

    /// The line being drawn. The picture is 0 to 239.
    pub line: u16,
    /// The dot within that line. The picture is 1 to 256.
    pub dot: u16,
    /// Dots since it was switched on.
    pub dots: u64,
    /// This picture is an odd one, which is one dot shorter.
    pub odd_frame: bool,
    /// Whether it has warmed up. It ignores some of its registers before that.
    pub ready: bool,
    /// Whether it showed anything in each of the last few dots, latest lowest.
    pub was_showing: u8,
    /// Someone asked about the end of the picture just before it, and the chip
    /// then forgets to mark it.
    pub missed_vblank: bool,

    /// The value last on its wires, seen in bits nothing else sets.
    pub bus: u8,
    /// The dot at which each bit of `bus` fades to zero.
    pub bus_fades: [u64; 8],

    /// The picture: one color number from 0 to 63 for each pixel.
    pub picture: Box<[u8; WIDTH * HEIGHT]>,
    /// For each row, which colors were emphasized: red 1, green 2, blue 4.
    pub tints: [u8; HEIGHT],
    /// How many pictures it has finished.
    pub frame: u64,
}

impl Default for Ppu {
    fn default() -> Self {
        Self {
            control: 0,
            mask: 0,
            vblank: false,
            sprite_zero_hit: false,
            sprite_overflow: false,
            sprite_address: 0,
            sprites: [0xFF; 256],
            line_sprites: [0xFF; 32],
            search: SpriteSearch::default(),
            loaded: [LineSprite::default(); 8],
            loaded_count: 0,
            loaded_first: false,
            address: 0,
            next_address: 0,
            fine_x: 0,
            second_write: false,
            read_buffer: 0,
            last_data_read: 0,
            background: Background::default(),
            screens: boxed(0),
            palette: [0x0F; 32],
            line: 0,
            dot: 0,
            dots: 0,
            odd_frame: false,
            ready: false,
            was_showing: 0,
            missed_vblank: false,
            bus: 0,
            bus_fades: [0; 8],
            picture: boxed(0x0F),
            tints: [0; HEIGHT],
            frame: 0,
        }
    }
}

fn boxed<const N: usize>(value: u8) -> Box<[u8; N]> {
    let bytes: Box<[u8]> = vec![value; N].into_boxed_slice();
    bytes.try_into().expect("the length matches")
}

impl Ppu {
    /// Press the reset button. What it remembers stays.
    pub fn reset(&mut self) {
        self.control = 0;
        self.mask = 0;
        self.second_write = false;
        self.fine_x = 0;
        self.next_address = 0;
        self.read_buffer = 0;
        self.odd_frame = false;
        self.ready = false;
    }

    /// Where in the four screens of background the next picture starts: how many dots across, from 0
    /// to 511, and how many down. Programs set this with `$2005` and the lowest two bits of `$2000`.
    pub fn starts_at(&self) -> (u16, u16) {
        let place = self.next_address;
        let across = (place & 0x001F) * 8 + u16::from(self.fine_x);
        let down = (place >> 5 & 0x001F) * 8 + (place >> 12 & 0x07);
        let right = if place & 0x0400 != 0 { 256 } else { 0 };
        let below = if place & 0x0800 != 0 { 240 } else { 0 };
        (right + across, below + down)
    }

    /// Whether it is asking to interrupt the processor.
    pub fn interrupting(&self) -> bool {
        self.vblank && self.control & 0x80 != 0
    }

    /// Whether it shows backgrounds or sprites. If not, it rests.
    pub fn is_showing(&self) -> bool {
        self.mask & 0x18 != 0
    }

    /// Whether it is reading what it draws right now.
    pub fn is_drawing(&self) -> bool {
        self.is_showing() && (self.line < HEIGHT as u16 || self.line == PREPARE_LINE)
    }

    /// The height of sprites: 8 or 16.
    pub fn sprite_height(&self) -> u8 {
        if self.control & 0x20 != 0 {
            16
        } else {
            8
        }
    }

    /// Where in the picture the next dot goes, from the top left. `None` while
    /// that is outside it.
    pub fn beam(&self) -> Option<(usize, usize)> {
        let (x, y) = (self.dot as usize, self.line as usize);
        (x < WIDTH && y < HEIGHT).then_some((x, y))
    }

    /// Draw one dot.
    pub fn tick(&mut self, cartridge: &mut Cartridge) {
        self.dots = self.dots.wrapping_add(1);
        self.dot = self.dot.saturating_add(1);
        let is_shorter = self.odd_frame
            && self.line == PREPARE_LINE
            && self.was_showing >> SHOWING_DELAY & 1 != 0;
        self.was_showing = self.was_showing << 1 | self.is_showing() as u8;
        if is_shorter && self.dot == LINE_DOTS - 1 && self.is_drawing() {
            // This dot is left out, but the read that would end at it isn't.
            self.read_for_nothing(cartridge);
        }
        if self.dot >= LINE_DOTS || is_shorter && self.dot == LINE_DOTS - 1 {
            self.dot = 0;
            self.line = self.line.saturating_add(1);
            if self.line >= LINES {
                self.line = 0;
                self.odd_frame = !self.odd_frame;
            }
            if self.line == HEIGHT as u16 {
                self.frame = self.frame.wrapping_add(1);
            }
        }
        match (self.line, self.dot) {
            (VBLANK_LINE, 1) => {
                self.vblank = !self.missed_vblank;
                self.missed_vblank = false;
            }
            (PREPARE_LINE, 1) => {
                self.vblank = false;
                self.sprite_zero_hit = false;
                self.sprite_overflow = false;
                self.ready = true;
            }
            _ => {}
        }

        if self.line < HEIGHT as u16 && (1..=WIDTH as u16).contains(&self.dot) {
            self.draw_pixel();
        }
        if self.is_drawing() {
            self.fetch(cartridge);
            if self.line < HEIGHT as u16 && (1..=WIDTH as u16).contains(&self.dot) {
                self.search_sprites();
            }
        }
    }

    fn draw_pixel(&mut self) {
        let x = self.dot as usize - 1;
        let row = self.line as usize;
        if x == 0 {
            self.tints[row] = self.mask >> 5;
        }
        // Both can be left out of the first column.
        let shows =
            |bit: u8, edge_bit: u8| self.mask & bit != 0 && (x >= 8 || self.mask & edge_bit != 0);
        let background = if shows(0x08, 0x02) {
            self.background_pixel()
        } else {
            0
        };
        let sprite = if shows(0x10, 0x04) {
            self.sprite_pixel(x)
        } else {
            None
        };
        let mut entry = background;
        if let Some((number, pixel, is_behind)) = sprite {
            if number == 0 && self.loaded_first && background != 0 && x != 255 {
                self.sprite_zero_hit = true;
            }
            if background == 0 || !is_behind {
                entry = pixel;
            }
        }
        if !self.is_showing() && self.address & 0x3F00 == 0x3F00 {
            // While it rests, it shows the color a program is pointing at.
            entry = self.address as u8 & 0x1F;
        }
        self.picture[row * WIDTH + x] = self.color(entry);
    }

    /// The background's place in the palette, or 0 where it is see-through.
    fn background_pixel(&self) -> u8 {
        let bit = 15 - (self.fine_x & 7);
        let pick = |bits: u16| (bits >> bit & 1) as u8;
        let it = &self.background;
        match pick(it.low_pixels) | pick(it.high_pixels) << 1 {
            0 => 0,
            pixel => pixel | pick(it.low_colors) << 2 | pick(it.high_colors) << 3,
        }
    }

    /// The first sprite that shows here: which one it is, its place in the
    /// palette, and whether it is behind the background.
    fn sprite_pixel(&self, x: usize) -> Option<(usize, u8, bool)> {
        let sprites = &self.loaded[..self.loaded_count.min(8) as usize];
        sprites.iter().enumerate().find_map(|(number, sprite)| {
            let across = x.checked_sub(sprite.x as usize).filter(|&it| it < 8)?;
            let bit = 7 - across;
            let pixel = sprite.low >> bit & 1 | (sprite.high >> bit & 1) << 1;
            let colors = 0x10 | (sprite.attributes & 0b11) << 2;
            (pixel != 0).then_some((number, colors | pixel, sprite.attributes & 0x20 != 0))
        })
    }

    /// The color at a place in the palette, as it is shown.
    fn color(&self, entry: u8) -> u8 {
        let color = self.palette[palette_index(entry as u16)];
        if self.mask & 0x01 != 0 {
            // Shades of gray only.
            color & 0x30
        } else {
            color & 0x3F
        }
    }

    /// Read whatever is due at this dot. Each read takes two: one to send the
    /// address, and one for the answer.
    fn fetch(&mut self, cartridge: &mut Cartridge) {
        match self.dot {
            1..=256 | 321..=336 => {
                let it = &mut self.background;
                it.low_pixels <<= 1;
                it.high_pixels <<= 1;
                it.low_colors <<= 1;
                it.high_colors <<= 1;
                self.fetch_background(cartridge);
            }
            257..=320 => {
                self.sprite_address = 0;
                self.fetch_sprite(cartridge);
            }
            // Two reads for nothing. They are for the shape that comes next.
            337 | 339 => self.send(cartridge, 0x2000 | self.address & 0x0FFF),
            338 | 340 => self.read_for_nothing(cartridge),
            _ => {}
        }
        match self.dot {
            256 => self.next_row(),
            257 => {
                // Back to the left edge.
                self.address = self.address & !0x041F | self.next_address & 0x041F;
            }
            280..=304 if self.line == PREPARE_LINE => {
                // Back to the top.
                self.address = self.address & !0x7BE0 | self.next_address & 0x7BE0;
            }
            _ => {}
        }
    }

    fn fetch_background(&mut self, cartridge: &mut Cartridge) {
        let tile_address = 0x2000 | self.address & 0x0FFF;
        let colors_address =
            0x23C0 | self.address & 0x0C00 | self.address >> 4 & 0x38 | self.address >> 2 & 0x07;
        let table = (self.control as u16 & 0x10) << 8;
        let shape_address = table | (self.background.tile as u16) << 4 | self.address >> 12;
        match self.dot % 8 {
            1 => self.send(cartridge, tile_address),
            2 => self.background.tile = self.receive(cartridge, tile_address),
            3 => self.send(cartridge, colors_address),
            4 => {
                // One byte has the colors for a square of four by four shapes,
                // two bits for each quarter.
                let quarter = self.address >> 4 & 0x04 | self.address & 0x02;
                self.background.colors = self.receive(cartridge, colors_address) >> quarter & 0b11;
            }
            5 => self.send(cartridge, shape_address),
            6 => self.background.low = self.receive(cartridge, shape_address),
            7 => self.send(cartridge, shape_address | 8),
            _ => {
                self.background.high = self.receive(cartridge, shape_address | 8);
                let it = &mut self.background;
                it.low_pixels |= it.low as u16;
                it.high_pixels |= it.high as u16;
                it.low_colors |= (it.colors as u16 & 1) * 0xFF;
                it.high_colors |= (it.colors as u16 >> 1) * 0xFF;
                self.next_column();
            }
        }
    }

    fn fetch_sprite(&mut self, cartridge: &mut Cartridge) {
        let from_start = self.dot as usize - 257;
        let (number, step) = (from_start / 8, from_start % 8);
        if from_start == 0 {
            // Nobody looks for sprites in the line before the first.
            let searched = self.line != PREPARE_LINE;
            self.loaded_count = if searched { self.search.copied / 4 } else { 0 };
            self.loaded_first = searched && self.search.has_first;
        }
        let [y, tile, attributes, x] =
            core::array::from_fn(|byte| self.line_sprites[number * 4 + byte]);
        let height = self.sprite_height();
        let mut row = (self.line as u8).wrapping_sub(y) & (height - 1);
        if attributes & 0x80 != 0 {
            row = height - 1 - row;
        }
        let (table, tile) = if height == 16 {
            // Tall ones choose their table themselves, and use two shapes.
            ((tile as u16 & 1) << 12, tile & 0xFE | row >> 3)
        } else {
            ((self.control as u16 & 0x08) << 9, tile)
        };
        let shape_address = table | (tile as u16) << 4 | row as u16 & 7;
        let facing = |bits: u8| {
            if attributes & 0x40 != 0 {
                bits.reverse_bits()
            } else {
                bits
            }
        };
        match step {
            0 | 2 => self.send(cartridge, 0x2000 | self.address & 0x0FFF),
            1 | 3 => self.read_for_nothing(cartridge),
            4 => self.send(cartridge, shape_address),
            5 => self.loaded[number].low = facing(self.receive(cartridge, shape_address)),
            6 => self.send(cartridge, shape_address | 8),
            7 => {
                let high = facing(self.receive(cartridge, shape_address | 8));
                let sprite = &mut self.loaded[number];
                (sprite.high, sprite.x, sprite.attributes) = (high, x, attributes);
            }
            _ => {}
        }
        // The search's wires show the sprite being loaded.
        self.search.latch = self.line_sprites[number * 4 + step.min(3)];
    }

    /// Look for the sprites in the next line, one byte every two dots.
    fn search_sprites(&mut self) {
        let is_reading = self.dot % 2 == 1;
        if self.dot <= 64 {
            if is_reading {
                self.search.latch = 0xFF;
            } else {
                self.line_sprites[self.dot as usize / 2 - 1] = 0xFF;
            }
            return;
        }
        if self.dot == 65 {
            self.search = SpriteSearch::default();
        }
        if is_reading {
            self.search.latch = self.read_sprite_byte();
            return;
        }
        let latch = self.search.latch;
        let below = self.line.wrapping_sub(latch as u16);
        let is_in_line = below < self.sprite_height() as u16;
        let is_full = self.search.copied >= 32;
        if !is_full && !self.search.done {
            self.line_sprites[self.search.copied as usize] = latch;
        }
        let step = if self.search.done {
            4
        } else if self.search.left > 0 {
            self.search.left -= 1;
            self.search.copied += !is_full as u8;
            1
        } else if is_in_line {
            self.search.left = 3;
            if is_full {
                self.sprite_overflow = true;
            } else {
                self.search.copied += 1;
                self.search.has_first |= self.dot == 66;
            }
            1
        } else if is_full {
            // The fault: it moves on a byte as well as a sprite, so it goes on
            // to take shapes and positions for heights.
            let byte = self.sprite_address.wrapping_add(1) & 3;
            self.move_search(4);
            self.sprite_address = self.sprite_address & !3 | byte;
            return;
        } else {
            self.sprite_address &= !3;
            4
        };
        self.move_search(step);
    }

    fn move_search(&mut self, step: u8) {
        let (next, wrapped) = self.sprite_address.overflowing_add(step);
        self.sprite_address = next;
        self.search.done |= wrapped;
    }

    /// The attributes have three bits that don't exist.
    fn read_sprite_byte(&self) -> u8 {
        let byte = self.sprites[self.sprite_address as usize];
        if self.sprite_address & 3 == 2 {
            byte & 0xE3
        } else {
            byte
        }
    }

    /// Move one shape to the right, and into the next screen at the edge.
    fn next_column(&mut self) {
        if self.address & 0x001F == 31 {
            self.address = self.address & !0x001F ^ 0x0400;
        } else {
            self.address += 1;
        }
    }

    /// Move one line down, and into the next screen at the bottom.
    fn next_row(&mut self) {
        if self.address & 0x7000 != 0x7000 {
            self.address += 0x1000;
            return;
        }
        self.address &= !0x7000;
        match self.address >> 5 & 0x1F {
            29 => self.address = self.address & !0x03E0 ^ 0x0800,
            // Below the last row are the colors. Programs can end up there.
            31 => self.address &= !0x03E0,
            _ => self.address += 0x20,
        }
    }

    /// Put an address on the wires to the cartridge.
    fn send(&mut self, cartridge: &mut Cartridge, address: u16) {
        cartridge.hear_picture_address(address & 0x3FFF, self.dots);
    }

    /// Read the byte there, which some boards take notice of.
    fn receive(&mut self, cartridge: &mut Cartridge, address: u16) -> u8 {
        cartridge.picture_read_begins(address & 0x3FFF);
        let byte = match cartridge.own_answer(address & 0x3FFF) {
            Some(byte) => byte,
            None => self.read_memory(cartridge, address),
        };
        cartridge.picture_was_read(address & 0x3FFF);
        byte
    }

    /// Read a screen where it is, and throw the byte away. Boards notice all the same.
    fn read_for_nothing(&self, cartridge: &mut Cartridge) {
        cartridge.picture_read_begins(0x2000 | self.address & 0x0FFF);
    }

    /// What is in its view of memory, below the palette.
    fn read_memory(&self, cartridge: &Cartridge, address: u16) -> u8 {
        let address = address & 0x3FFF;
        if address < 0x2000 {
            return cartridge.picture_byte(address);
        }
        cartridge
            .screen_byte(address)
            .unwrap_or_else(|| self.screens[place_in_screens(cartridge, address)])
    }

    /// What is at an address, as the chip sees it: the cartridge's shapes, the
    /// screens from `$2000`, and the palette from `$3F00`.
    pub fn peek_memory(&self, cartridge: &Cartridge, address: u16) -> u8 {
        if address & 0x3F00 == 0x3F00 {
            self.palette[palette_index(address)]
        } else {
            self.read_memory(cartridge, address)
        }
    }

    /// Change what is at an address, as [`Ppu::peek_memory`] sees it. Shapes
    /// that are in ROM don't change.
    pub fn poke_memory(&mut self, cartridge: &mut Cartridge, address: u16, value: u8) {
        let address = address & 0x3FFF;
        if address < 0x2000 {
            cartridge.write_picture(address, value);
        } else if address >= 0x3F00 {
            self.palette[palette_index(address)] = value & 0x3F;
        } else if !cartridge.write_screen(address, value) {
            self.screens[place_in_screens(cartridge, address)] = value;
        }
    }

    /// What reading a register would give. Changes nothing.
    pub fn peek(&self, cartridge: &Cartridge, register: u16) -> u8 {
        if register & 7 == 7 && self.is_too_soon() {
            return self.faded_bus();
        }
        self.answer(cartridge, register)
    }

    /// Whether `$2007` was read so lately that the chip doesn't notice another read.
    fn is_too_soon(&self) -> bool {
        let since = self.dots.checked_sub(self.last_data_read);
        self.last_data_read > 0 && since.is_some_and(|dots| dots <= 3)
    }

    /// Whether `$2007` leads to the colors.
    pub(crate) fn is_at_colors(&self) -> bool {
        self.address & 0x3F00 == 0x3F00
    }

    fn answer(&self, cartridge: &Cartridge, register: u16) -> u8 {
        let bus = self.faded_bus();
        match register & 7 {
            2 => {
                let marks = (self.vblank as u8) << 7
                    | (self.sprite_zero_hit as u8) << 6
                    | (self.sprite_overflow as u8) << 5;
                marks | bus & 0x1F
            }
            4 if self.is_drawing() => self.search.latch,
            4 => self.read_sprite_byte(),
            7 if self.is_at_colors() => self.color(self.address as u8 & 0x1F) | bus & 0xC0,
            7 => self.read_buffer,
            _ => {
                let _ = cartridge;
                bus
            }
        }
    }

    pub(crate) fn read(&mut self, cartridge: &mut Cartridge, register: u16) -> u8 {
        if register & 7 == 7 {
            if self.is_too_soon() {
                self.last_data_read = 0;
                return self.faded_bus();
            }
            self.last_data_read = self.dots;
        }
        let value = self.answer(cartridge, register);
        match register & 7 {
            2 => {
                self.charge_bus(value, 0xE0);
                self.vblank = false;
                self.second_write = false;
                self.missed_vblank = (self.line, self.dot) == (VBLANK_LINE, 0);
            }
            4 => self.charge_bus(value, 0xFF),
            7 => {
                let is_palette = self.is_at_colors();
                self.charge_bus(value, if is_palette { 0x3F } else { 0xFF });
                // Beneath the palette is more of the screens.
                self.read_buffer = self.receive(cartridge, self.address);
                self.move_address(cartridge);
            }
            _ => {}
        }
        value
    }

    pub(crate) fn write(&mut self, cartridge: &mut Cartridge, register: u16, value: u8) {
        self.charge_bus(value, 0xFF);
        let register = register & 7;
        if !self.ready && matches!(register, 0 | 1 | 5 | 6) {
            return;
        }
        let wide = value as u16;
        match register {
            0 => {
                self.control = value;
                self.next_address = self.next_address & !0x0C00 | (wide & 0b11) << 10;
            }
            1 => self.mask = value,
            3 => self.sprite_address = value,
            // The sprites are busy while it draws, and it only loses its place.
            4 if self.is_drawing() => {
                self.sprite_address = self.sprite_address.wrapping_add(4) & 0xFC;
            }
            4 => {
                self.sprites[self.sprite_address as usize] = value;
                self.sprite_address = self.sprite_address.wrapping_add(1);
            }
            5 if self.second_write => {
                self.next_address =
                    self.next_address & !0x73E0 | (wide & 0x07) << 12 | (wide & 0xF8) << 2;
                self.second_write = false;
            }
            5 => {
                self.next_address = self.next_address & !0x001F | wide >> 3;
                self.fine_x = value & 0x07;
                self.second_write = true;
            }
            6 if self.second_write => {
                self.next_address = self.next_address & 0xFF00 | wide;
                self.address = self.next_address;
                self.second_write = false;
                if !self.is_drawing() {
                    self.send(cartridge, self.address);
                }
            }
            6 => {
                self.next_address = self.next_address & 0x00FF | (wide & 0x3F) << 8;
                self.second_write = true;
            }
            7 => {
                self.poke_memory(cartridge, self.address, value);
                self.move_address(cartridge);
            }
            _ => {}
        }
    }

    /// A program has used `$2007`, which goes on to the next address.
    fn move_address(&mut self, cartridge: &mut Cartridge) {
        if self.is_drawing() {
            // The address is how it keeps its place, and the wires get crossed.
            self.next_column();
            self.next_row();
            return;
        }
        let step = if self.control & 0x04 != 0 { 32 } else { 1 };
        self.address = (self.address + step) & 0x7FFF;
        self.send(cartridge, self.address);
    }

    /// The value left on the wires, less the bits that have faded.
    fn faded_bus(&self) -> u8 {
        (0..8)
            .filter(|&bit| self.bus_fades[bit] > self.dots)
            .fold(0, |bits, bit| bits | self.bus & 1 << bit)
    }

    /// Put a value on the wires. Only the bits in `driven` are new.
    fn charge_bus(&mut self, value: u8, driven: u8) {
        self.bus = self.faded_bus() & !driven | value & driven;
        for bit in (0..8).filter(|bit| driven >> bit & 1 != 0) {
            self.bus_fades[bit] = self.dots + FADE_DOTS;
        }
    }
}

/// The first color of each sprite set is the same one as the background's.
fn palette_index(address: u16) -> usize {
    let index = address as usize & 0x1F;
    if index & 0x13 == 0x10 {
        index & 0x0F
    } else {
        index
    }
}

/// Where a screen address leads in the console's own memory.
fn place_in_screens(cartridge: &Cartridge, address: u16) -> usize {
    (cartridge.screen_at(address) as usize & 1) << 10 | address as usize & 0x03FF
}
