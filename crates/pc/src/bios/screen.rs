//! What the BIOS does with the screen.

use super::modes::{Kind, Mode};
use super::note;
use crate::dos::{Answer, Otherwise};
use crate::video::PLANE;
use crate::{Address, Pc, Stop, BIOS_SEGMENT};

/// The shapes of a PC's 256 characters, 8 dots wide, a byte for each line. `scripts/make-font.sh`
/// makes them.
const LETTERS_8: &[u8; 0x800] = include_bytes!("../../font/8x8.bin");
const LETTERS_16: &[u8; 0x1000] = include_bytes!("../../font/8x16.bin");

/// Where the fonts are in the BIOS. The first half of the smallest is where programs have looked
/// for it since the first PC.
const FONT_16: u16 = 0x2000;
const FONT_14: u16 = 0x3000;
const FONT_8: u16 = 0x4000;
const OLD_FONT_8: u16 = 0xFA6E;

/// The interrupts whose entries are addresses of fonts: for all of a graphics mode's
/// characters, and for the upper half in the oldest modes.
const FONT_ENTRY: u32 = 0x43 * 4;
const UPPER_FONT_ENTRY: u32 = 0x1F * 4;

/// A place for a character on a page.
#[derive(Clone, Copy)]
struct Place {
    page: u8,
    row: u8,
    column: u8,
}

/// The lines of the 16-line shapes that make 14 of them: all but the first and one near the
/// bottom, where letters are straight.
fn is_in_14(line: usize) -> bool {
    line != 0 && line != 11
}

fn font_14() -> impl Iterator<Item = u8> {
    let lines = LETTERS_16.iter().enumerate();
    lines
        .filter(|(at, _)| is_in_14(at % 16))
        .map(|(_, &line)| line)
}

impl Pc {
    pub(super) fn write_fonts(&mut self) {
        let bios = BIOS_SEGMENT as u32 * 16;
        self.poke_all(bios + FONT_16 as u32, LETTERS_16);
        for (at, line) in font_14().enumerate() {
            self.poke(bios + FONT_14 as u32 + at as u32, line);
        }
        self.poke_all(bios + FONT_8 as u32, LETTERS_8);
        self.poke_all(bios + OLD_FONT_8 as u32, &LETTERS_8[..0x400]);
    }

    /// Where a font with so many lines is.
    fn font(lines: u8) -> Address {
        Address {
            segment: BIOS_SEGMENT,
            offset: match lines {
                16 => FONT_16,
                14 => FONT_14,
                _ => FONT_8,
            },
        }
    }

    fn set_entry(&mut self, entry: u32, to: Address) {
        self.bus_write_word(entry, to.offset);
        self.bus_write_word(entry + 2, to.segment);
    }

    fn entry(&self, entry: u32) -> Address {
        Address {
            offset: self.peek_word(entry),
            segment: self.peek_word(entry + 2),
        }
    }

    /// Copy a font's shapes to where the card looks for them in text. `first` is the first
    /// character that it has.
    fn load_font(&mut self, from: Address, lines: u8, block: u8, first: u16, count: u16) {
        let block = ((block as usize & 3) << 14) + ((block as usize >> 2 & 1) << 13);
        for letter in 0..count {
            for line in 0..lines as u16 {
                let shape = self.peek(from.plus(letter * lines as u16 + line).linear());
                let place = block + ((first + letter) as usize & 0xFF) * 32 + line as usize;
                self.video.planes.set(place * 4 + 2, shape);
            }
        }
    }

    /// The mode that the screen is in, as far as the BIOS knows.
    fn mode(&self) -> &'static Mode {
        let number = self.peek(note::MODE);
        Mode::numbered(number).unwrap_or_else(|| Mode::numbered(3).expect("that is the text mode"))
    }

    /// Switch the screen to one of the BIOS's modes and clear it, as `INT 10h` does for a program.
    /// Returns whether there is one with this number.
    pub fn show_mode(&mut self, number: u8) -> bool {
        self.set_mode(number, true)
    }

    pub(super) fn set_mode(&mut self, number: u8, clears: bool) -> bool {
        let Some(mode) = Mode::numbered(number) else {
            return false;
        };
        mode.choose(&mut self.video);
        if self.peek(note::CARD_MORE) & 8 == 0 {
            self.video.colors = mode.colors();
        }
        if clears {
            self.video.planes = crate::Pages::zeros(PLANE * 4);
        }
        let entry = Self::font(mode.letter);
        self.set_entry(FONT_ENTRY, entry);
        let upper = Self::font(8).plus(0x400);
        self.set_entry(UPPER_FONT_ENTRY, upper);
        if mode.kind == Kind::Text {
            self.load_font(entry, mode.letter, 0, 0, 256);
            if clears {
                for offset in 0..0x4000 {
                    self.poke_word(0xB_8000 + offset * 2, 0x0720);
                }
            }
        }
        self.bus_write(note::MODE, number);
        self.bus_write_word(note::COLUMNS, mode.columns);
        self.bus_write_word(note::PAGE_SIZE, mode.page_size);
        self.bus_write_word(note::PAGE_START, 0);
        for page in 0..8 {
            self.bus_write_word(note::CURSORS + page * 2, 0);
        }
        self.bus_write_word(note::CURSOR_SHAPE, 0x0607);
        self.bus_write(note::PAGE, 0);
        self.bus_write(note::LAST_ROW, mode.rows - 1);
        self.bus_write_word(note::LETTER, mode.letter as u16);
        let old_modes = [0x2C, 0x28, 0x2D, 0x29, 0x2A, 0x2E, 0x1E];
        if let Some(&old) = old_modes.get(number as usize) {
            self.bus_write(note::CARD_MODE, old);
            self.bus_write(note::CARD_COLORS, if number == 6 { 0x3F } else { 0x30 });
        }
        let card = self.peek(note::CARD);
        self.bus_write(note::CARD, card & 0x7F | (!clears as u8) << 7);
        true
    }

    fn cursor(&self, page: u8) -> Place {
        let at = note::CURSORS + (page as u32 & 7) * 2;
        Place {
            page,
            row: self.peek(at + 1),
            column: self.peek(at),
        }
    }

    /// Move the cursor, and what the card shows of it if that is the page on the screen.
    fn move_cursor(&mut self, to: Place) {
        let at = note::CURSORS + (to.page as u32 & 7) * 2;
        self.bus_write(at, to.column);
        self.bus_write(at + 1, to.row);
        if to.page == self.peek(note::PAGE) {
            let start = self.peek_word(note::PAGE_START) / 2;
            let place = start
                .wrapping_add((to.row as u16).wrapping_mul(self.peek_word(note::COLUMNS)))
                .wrapping_add(to.column as u16);
            let [high, low] = place.to_be_bytes();
            self.video.controller[14] = high;
            self.video.controller[15] = low;
        }
    }

    fn show_page(&mut self, page: u8) {
        let mode = self.mode();
        let page = page % mode.pages;
        let start = (page as u16).wrapping_mul(self.peek_word(note::PAGE_SIZE));
        self.bus_write(note::PAGE, page);
        self.bus_write_word(note::PAGE_START, start);
        let start = if mode.kind == Kind::Text {
            start / 2
        } else {
            start
        };
        let [high, low] = start.to_be_bytes();
        self.video.controller[12] = high;
        self.video.controller[13] = low;
        let cursor = self.cursor(page);
        self.move_cursor(cursor);
    }

    /// Where a character of a text mode is in the PC's memory. Its color is after it.
    fn cell(&self, place: Place) -> u32 {
        let start = place.page as u32 * self.peek_word(note::PAGE_SIZE) as u32;
        let count = place.row as u32 * self.peek_word(note::COLUMNS) as u32 + place.column as u32;
        0xB_8000 + ((start + count * 2) & 0x7FFF)
    }

    /// The offset in the planes, and the plane or the bits there, for a dot of a graphics mode.
    fn dot_place(&self, mode: &Mode, page: u8, x: usize, y: usize) -> (usize, usize) {
        let start = page as usize * self.peek_word(note::PAGE_SIZE) as usize;
        let row = mode.columns as usize;
        let (offset, part) = match mode.kind {
            Kind::Bytes => ((y * 320 + x) & 0xFFFC, x & 3),
            // Two bytes hold eight dots, and even and odd lines are apart.
            Kind::Pairs => {
                let byte = y / 2 * 80 + x / 4;
                ((y & 1) << 13 | byte & !1, (byte & 1) << 2 | x & 3)
            }
            _ if mode.number == 6 => (((y & 1) << 13) | (y / 2 * 80 + x / 8), x & 7),
            _ => (start + y * row + x / 8, x & 7),
        };
        (offset & 0xFFFF, part)
    }

    fn dot(&self, mode: &Mode, page: u8, x: usize, y: usize) -> u8 {
        let (offset, part) = self.dot_place(mode, page, x, y);
        let byte = |plane| self.video.planes.get(offset * 4 + plane).unwrap_or(0);
        match mode.kind {
            Kind::Bytes => byte(part),
            Kind::Pairs => byte(part >> 2) >> (6 - (part & 3) * 2) & 3,
            _ => (0..4)
                .filter(|plane| mode.planes() >> plane & 1 != 0)
                .map(|plane| (byte(plane) >> (7 - part) & 1) << plane)
                .sum(),
        }
    }

    fn set_dot(&mut self, mode: &Mode, page: u8, x: usize, y: usize, color: u8) {
        let (offset, part) = self.dot_place(mode, page, x, y);
        let mut change = |plane: usize, mask: u8, bits: u8| {
            let at = offset * 4 + plane;
            let old = self.video.planes.get(at).unwrap_or(0);
            self.video.planes.set(at, old & !mask | bits & mask);
        };
        match mode.kind {
            Kind::Bytes => change(part, 0xFF, color),
            Kind::Pairs => {
                let shift = 6 - (part & 3) * 2;
                change(part >> 2, 3 << shift, color << shift);
            }
            _ => {
                for plane in (0..4).filter(|plane| mode.planes() >> plane & 1 != 0) {
                    let bits = if color >> plane & 1 != 0 { 0xFF } else { 0 };
                    change(plane, 0x80 >> part, bits);
                }
            }
        }
    }

    /// The shape of a character in a graphics mode, from the font that a program may have set.
    fn shape(&self, mode: &Mode, letter: u8) -> impl Iterator<Item = u8> + '_ {
        let lines = self.peek(note::LETTER) as u16;
        let font = if mode.number <= 6 && letter >= 0x80 {
            let upper = self.entry(UPPER_FONT_ENTRY);
            upper.plus((letter as u16 - 0x80) * lines)
        } else {
            self.entry(FONT_ENTRY).plus(letter as u16 * lines)
        };
        (0..lines).map(move |line| self.peek(font.plus(line).linear()))
    }

    /// Put a character somewhere. `color` is `None` to leave a text mode's as it is. In graphics,
    /// its highest bit mixes it with what is there.
    fn put_letter(&mut self, place: Place, letter: u8, color: Option<u8>) {
        let mode = self.mode();
        if mode.kind == Kind::Text {
            let cell = self.cell(place);
            self.bus_write(cell, letter);
            if let Some(color) = color {
                self.bus_write(cell + 1, color);
            }
            return;
        }
        let color = color.unwrap_or(7);
        let mixes = color & 0x80 != 0 && mode.kind != Kind::Bytes;
        let lines = self.peek(note::LETTER) as usize;
        let shape: alloc::vec::Vec<u8> = self.shape(mode, letter).collect();
        for (line, bits) in shape.into_iter().enumerate() {
            let y = place.row as usize * lines + line;
            for bit in 0..8 {
                let x = place.column as usize * 8 + bit;
                let is_set = bits << bit & 0x80 != 0;
                if mixes {
                    if is_set {
                        let old = self.dot(mode, place.page, x, y);
                        self.set_dot(mode, place.page, x, y, old ^ color & 0x7F);
                    }
                } else {
                    self.set_dot(mode, place.page, x, y, color * is_set as u8);
                }
            }
        }
    }

    /// The character somewhere, and its color in a text mode.
    fn letter(&self, place: Place) -> (u8, u8) {
        let mode = self.mode();
        if mode.kind == Kind::Text {
            let [letter, color] = self.peek_word(self.cell(place)).to_le_bytes();
            return (letter, color);
        }
        // Go by its shape.
        let lines = self.peek(note::LETTER) as usize;
        let row = |line: usize| {
            let y = place.row as usize * lines + line;
            (0..8).fold(0, |bits: u8, bit| {
                let dot = self.dot(mode, place.page, place.column as usize * 8 + bit, y);
                bits << 1 | (dot != 0) as u8
            })
        };
        let seen: alloc::vec::Vec<u8> = (0..lines).map(row).collect();
        let mut all = 0..=255;
        let found = all.find(|&letter| self.shape(mode, letter).eq(seen.iter().copied()));
        (found.unwrap_or(0), 0)
    }

    /// Move part of a page up, or down with a negative count, and clear what comes free. `corners`
    /// are its first and last row and column.
    fn scroll(&mut self, page: u8, count: i16, corners: [(u8, u8); 2], color: u8) {
        let mode = self.mode();
        let [(top, left), (bottom, right)] = corners;
        let last_column = (self.peek_word(note::COLUMNS) as u8).wrapping_sub(1);
        let (bottom, right) = (
            bottom.min(self.peek(note::LAST_ROW)),
            right.min(last_column),
        );
        if top > bottom || left > right {
            return;
        }
        let rows = (bottom - top + 1) as i16;
        let count = if count == 0 || count.abs() > rows {
            rows
        } else {
            count
        };
        let lines = self.peek(note::LETTER) as usize;
        for index in 0..rows {
            // Rows are read before they are written over.
            let row = if count > 0 { index } else { rows - 1 - index };
            let from = row + count;
            let is_free = !(0..rows).contains(&from);
            let (row, from) = (top + row as u8, (top as i16 + from) as u8);
            for column in left..=right {
                let place = |row| Place { page, row, column };
                if mode.kind == Kind::Text {
                    let (letter, color) = if is_free {
                        (b' ', color)
                    } else {
                        self.letter(place(from))
                    };
                    self.put_letter(place(row), letter, Some(color));
                    continue;
                }
                for line in 0..lines {
                    for bit in 0..8 {
                        let x = column as usize * 8 + bit;
                        let dot = if is_free {
                            color
                        } else {
                            self.dot(mode, page, x, from as usize * lines + line)
                        };
                        self.set_dot(mode, page, x, row as usize * lines + line, dot);
                    }
                }
            }
        }
    }

    /// Print a character at the cursor, and go on to the next place.
    fn type_letter(&mut self, page: u8, letter: u8, color: Option<u8>) {
        let mut place = self.cursor(page);
        let columns = self.peek_word(note::COLUMNS) as u8;
        match letter {
            7 => return,
            8 => place.column = place.column.saturating_sub(1),
            b'\r' => place.column = 0,
            b'\n' => place.row = place.row.wrapping_add(1),
            _ => {
                self.put_letter(place, letter, color);
                place.column += 1;
                if place.column >= columns {
                    place.column = 0;
                    place.row = place.row.wrapping_add(1);
                }
            }
        }
        let last = self.peek(note::LAST_ROW);
        if place.row > last {
            place.row = last;
            // The new row gets the color of the one before.
            let color = match self.mode().kind {
                Kind::Text => self.letter(Place { column: 0, ..place }).1,
                _ => 0,
            };
            self.scroll(page, 1, [(0, 0), (last, columns - 1)], color);
        }
        self.move_cursor(place);
    }

    /// Print on the screen what a program prints through DOS.
    pub(crate) fn show_on_screen(&mut self, bytes: &[u8]) {
        let page = self.peek(note::PAGE);
        for &byte in bytes {
            if byte == b'\t' {
                // DOS goes on to the next column that 8 divides.
                loop {
                    self.type_letter(page, b' ', None);
                    if self.cursor(page).column & 7 == 0 {
                        break;
                    }
                }
            } else {
                self.type_letter(page, byte, None);
            }
        }
    }

    /// Have text use another font, with as many rows as that gives.
    fn use_letters_of(&mut self, lines: u8) {
        let seen = match self.peek(note::CARD_MORE) & 0x90 {
            0x80 => 200,
            0 => 350,
            _ => 400,
        };
        let rows = seen / lines as u16;
        let end = rows * lines as u16 - 1;
        let controller = &mut self.video.controller;
        controller[9] = controller[9] & 0xE0 | (lines - 1);
        controller[10] = lines - 2;
        controller[11] = lines - 1;
        controller[18] = end as u8;
        controller[7] = controller[7] & !0x42 | ((end >> 8 & 1) as u8 * 2);
        let columns = self.peek_word(note::COLUMNS);
        self.bus_write(note::LAST_ROW, rows as u8 - 1);
        self.bus_write_word(note::LETTER, lines as u16);
        self.bus_write_word(note::PAGE_SIZE, rows * columns * 2 + 0x100);
    }

    pub(super) fn use_screen(&mut self, number: u8) -> Answer {
        let (al, bh, bl) = (self.cpu.al(), self.cpu.bh(), self.cpu.bl());
        let here = Place {
            page: bh,
            ..self.cursor(bh)
        };
        match number {
            0x00 => {
                if !self.set_mode(al & 0x7F, al & 0x80 == 0) {
                    let (mode, at) = (al & 0x7F, self.asked_from());
                    return Err(Otherwise::Stops(Stop::NoMode { mode, at }));
                }
            }
            0x01 => self.shape_cursor(),
            0x02 => self.move_cursor(Place {
                page: bh,
                row: self.cpu.dh(),
                column: self.cpu.dl(),
            }),
            0x03 => {
                self.cpu.set_dh(here.row);
                self.cpu.set_dl(here.column);
                self.cpu.set_cx(self.peek_word(note::CURSOR_SHAPE));
            }
            // There is no light pen.
            0x04 => self.cpu.set_ax(0),
            0x05 => self.show_page(al),
            0x06 | 0x07 => {
                let (cx, dx) = (self.cpu.cx().to_be_bytes(), self.cpu.dx().to_be_bytes());
                let count = if number == 6 { al as i16 } else { -(al as i16) };
                let page = self.peek(note::PAGE);
                self.scroll(page, count, [cx.into(), dx.into()], bh);
            }
            0x08 => {
                let (letter, color) = self.letter(here);
                self.cpu.set_ax(u16::from_le_bytes([letter, color]));
            }
            0x09 | 0x0A => {
                let is_text = self.mode().kind == Kind::Text;
                let color = (number == 9 || !is_text).then_some(bl);
                let columns = self.peek_word(note::COLUMNS);
                let count = self.cpu.cx();
                let mut place = here;
                for _ in 0..count {
                    self.put_letter(place, al, color);
                    place.column += 1;
                    if place.column as u16 >= columns {
                        place.column = 0;
                        place.row = place.row.wrapping_add(1);
                        if !is_text && place.row > self.peek(note::LAST_ROW) {
                            break;
                        }
                    }
                }
            }
            0x0B => self.choose_four(bh, bl),
            0x0C | 0x0D => {
                let mode = self.mode();
                let (x, y) = (self.cpu.cx() as usize, self.cpu.dx() as usize);
                if mode.kind == Kind::Text {
                    return Ok(());
                }
                let page = bh % mode.pages;
                let old = self.dot(mode, page, x, y);
                if number == 0x0D {
                    self.cpu.set_al(old);
                } else if al & 0x80 != 0 && mode.kind != Kind::Bytes {
                    self.set_dot(mode, page, x, y, old ^ al & 0x7F);
                } else {
                    self.set_dot(mode, page, x, y, al);
                }
            }
            0x0E => {
                let is_text = self.mode().kind == Kind::Text;
                if is_text {
                    let end = self.printed.len();
                    self.printed.write(end, &[al]);
                }
                let page = self.peek(note::PAGE);
                self.type_letter(page, al, (!is_text).then_some(bl));
            }
            0x0F => {
                let keeps = self.peek(note::CARD) & 0x80;
                self.cpu.set_al(self.peek(note::MODE) | keeps);
                self.cpu.set_ah(self.peek(note::COLUMNS));
                self.cpu.set_bh(self.peek(note::PAGE));
            }
            0x10 => return self.use_colors(al),
            0x11 => return self.use_fonts(al),
            0x12 => return self.use_card(bl),
            0x13 => self.write_text(here),
            0x1A => {
                if al == 0 {
                    // A VGA card with a color screen, and no other.
                    self.cpu.set_bx(8);
                }
                self.cpu.set_ax(0x1A);
            }
            // For larger pictures, and for a copy of the screen in windows. Nothing changes,
            // and that says no.
            0x4F | 0xFE | 0xFF => {}
            _ => return Err(Otherwise::Unknown),
        }
        Ok(())
    }

    /// Print a text, which can have a color for each letter.
    fn write_text(&mut self, here: Place) {
        let (how, color) = (self.cpu.al(), self.cpu.bl());
        let mut from = Address {
            segment: self.cpu.es(),
            offset: self.cpu.bp(),
        };
        self.move_cursor(Place {
            page: here.page,
            row: self.cpu.dh(),
            column: self.cpu.dl(),
        });
        for _ in 0..self.cpu.cx() {
            let letter = self.bus_read(from.linear());
            from = from.plus(1);
            let mut color = color;
            if how & 2 != 0 {
                color = self.bus_read(from.linear());
                from = from.plus(1);
            }
            self.type_letter(here.page, letter, Some(color));
        }
        if how & 1 == 0 {
            self.move_cursor(here);
        }
    }

    fn shape_cursor(&mut self) {
        let [first, last] = [self.cpu.ch(), self.cpu.cl()];
        self.bus_write_word(note::CURSOR_SHAPE, self.cpu.cx());
        let lines = self.peek(note::LETTER);
        let (from, to) = (first & 0x1F, last & 0x1F);
        // Programs count in eight lines, as the first color card did. With taller letters, the
        // BIOS goes by what the cursor looks like.
        let (first, last) = match first & 0x60 {
            0x20 => (0x1E, 0), // Hidden, as no letter is that tall.
            0 if lines > 8 => match (from, to) {
                _ if to < from => (to, lines - 1),
                (_, 0..=3) => (from, to),
                // A thin line goes below the letters, however thick it is.
                _ if to - from <= 2 => (lines - 2 - (to - from), lines - 2),
                (0..=2, _) => (from, lines - 1),
                _ => (lines / 2, lines - 1),
            },
            _ => (first, last),
        };
        self.video.controller[10] = first;
        self.video.controller[11] = last;
    }

    /// Choose the background, or one of the two sets of colors, of modes 4 and 5.
    fn choose_four(&mut self, what: u8, value: u8) {
        let mode = self.mode();
        if mode.kind == Kind::Text {
            if what == 0 {
                self.video.attributes[17] = value & 7 | (value & 8) << 1;
            }
            return;
        }
        let colors = self.peek(note::CARD_COLORS);
        let attributes = &mut self.video.attributes;
        if what == 0 {
            let color = value & 7 | (value & 8) << 1;
            attributes[17] = color;
            attributes[0] = color;
            for color in &mut attributes[1..4] {
                *color = *color & !0x10 | value & 0x10;
            }
            self.bus_write(note::CARD_COLORS, colors & !0x1F | value & 0x1F);
        } else {
            for color in &mut attributes[1..4] {
                *color = *color & !1 | value & 1;
            }
            self.bus_write(note::CARD_COLORS, colors & !0x20 | (value & 1) << 5);
        }
    }

    fn use_colors(&mut self, number: u8) -> Answer {
        let (bl, bh) = (self.cpu.bl(), self.cpu.bh());
        let mut at = Address {
            segment: self.cpu.es(),
            offset: self.cpu.dx(),
        };
        // How many colors from which on.
        let several = self.cpu.bx() as usize..self.cpu.bx() as usize + self.cpu.cx() as usize;
        let several = several.map(|index| index & 0xFF);
        match number {
            0x00 if bl < 21 => self.video.attributes[bl as usize] = bh,
            0x01 => self.video.attributes[17] = bh,
            0x02 => {
                for index in (0..16).chain([17]) {
                    self.video.attributes[index] = self.bus_read(at.linear());
                    at = at.plus(1);
                }
            }
            0x03 => {
                let how = &mut self.video.attributes[16];
                *how = *how & !8 | (bl & 1) << 3;
            }
            0x07 if bl < 21 => self.cpu.set_bh(self.video.attributes[bl as usize]),
            0x08 => self.cpu.set_bh(self.video.attributes[17]),
            0x09 => {
                for index in (0..16).chain([17]) {
                    self.bus_write(at.linear(), self.video.attributes[index]);
                    at = at.plus(1);
                }
            }
            0x00 | 0x07 => {}
            0x10 => {
                let color = [self.cpu.dh(), self.cpu.ch(), self.cpu.cl()];
                self.video.colors[bl as usize] = color.map(|part| part & 0x3F);
            }
            0x12 => {
                for index in several {
                    for part in 0..3 {
                        let value = self.bus_read(at.linear());
                        self.video.colors[index][part] = value & 0x3F;
                        at = at.plus(1);
                    }
                }
            }
            0x13 => {
                let how = &mut self.video.attributes;
                if bl == 0 {
                    how[16] = how[16] & 0x7F | bh << 7;
                } else {
                    how[20] = if how[16] & 0x80 == 0 { bh << 2 } else { bh } & 15;
                }
            }
            0x15 => {
                let [red, green, blue] = self.video.colors[bl as usize];
                self.cpu.set_dh(red);
                self.cpu.set_ch(green);
                self.cpu.set_cl(blue);
            }
            0x17 => {
                for index in several {
                    for part in 0..3 {
                        self.bus_write(at.linear(), self.video.colors[index][part]);
                        at = at.plus(1);
                    }
                }
            }
            0x18 => self.video.color_mask = bl,
            0x19 => self.cpu.set_bl(self.video.color_mask),
            0x1A => {
                let how = &self.video.attributes;
                let is_in_16 = how[16] >> 7;
                self.cpu.set_bl(is_in_16);
                self.cpu.set_bh(how[20] >> (2 * (1 - is_in_16)));
            }
            0x1B => {
                for index in several {
                    let [red, green, blue] = self.video.colors[index].map(|part| part as u16);
                    let gray = (red * 77 + green * 151 + blue * 28 + 128) >> 8;
                    self.video.colors[index] = [gray as u8; 3];
                }
            }
            _ => return Err(Otherwise::Unknown),
        }
        Ok(())
    }

    fn use_fonts(&mut self, number: u8) -> Answer {
        let (bl, bh) = (self.cpu.bl(), self.cpu.bh());
        let given = Address {
            segment: self.cpu.es(),
            offset: self.cpu.bp(),
        };
        let lines_of = |number: u8| match number & 15 {
            1 => 14,
            2 => 8,
            _ => 16,
        };
        match number {
            0x00 | 0x10 => {
                self.load_font(given, bh, bl, self.cpu.dx(), self.cpu.cx());
                if number == 0x10 && bh > 1 {
                    self.use_letters_of(bh);
                }
            }
            0x01 | 0x02 | 0x04 | 0x11 | 0x12 | 0x14 => {
                let lines = lines_of(number);
                self.load_font(Self::font(lines), lines, bl, 0, 256);
                if number >= 0x10 {
                    self.use_letters_of(lines);
                }
            }
            0x03 => self.video.sequencer[3] = bl,
            0x20 => self.set_entry(UPPER_FONT_ENTRY, given),
            0x21..=0x24 => {
                let lines = match number {
                    0x21 => self.cpu.cx(),
                    0x22 => 14,
                    0x23 => 8,
                    _ => 16,
                };
                let font = if number == 0x21 {
                    given
                } else {
                    Self::font(lines as u8)
                };
                self.set_entry(FONT_ENTRY, font);
                let rows = match bl {
                    0 => self.cpu.dl(),
                    1 => 14,
                    3 => 43,
                    _ => 25,
                };
                self.bus_write_word(note::LETTER, lines);
                self.bus_write(note::LAST_ROW, rows.wrapping_sub(1));
            }
            0x30 => {
                let font = match bh {
                    0 => self.entry(UPPER_FONT_ENTRY),
                    1 => self.entry(FONT_ENTRY),
                    2 | 5 => Self::font(14),
                    3 => Self::font(8),
                    4 => Self::font(8).plus(0x400),
                    _ => Self::font(16),
                };
                self.cpu.set_segment(0, font.segment);
                self.cpu.set_bp(font.offset);
                self.cpu.set_cx(self.peek_word(note::LETTER));
                self.cpu.set_dl(self.peek(note::LAST_ROW));
            }
            _ => return Err(Otherwise::Unknown),
        }
        Ok(())
    }

    /// Ask about the card, or change how the BIOS uses it.
    fn use_card(&mut self, number: u8) -> Answer {
        let al = self.cpu.al();
        match number {
            0x10 => {
                // Colors, 256 KB, and how its switches are set.
                self.cpu.set_bx(3);
                self.cpu.set_ch(0);
                self.cpu.set_cl(self.peek(note::CARD_SWITCHES) & 15);
                return Ok(());
            }
            // How many lines text will have from the next mode on.
            0x30 => {
                let bits = [0x80, 0, 0x10][al.min(2) as usize];
                let old = self.peek(note::CARD_MORE);
                self.bus_write(note::CARD_MORE, old & !0x90 | bits);
            }
            // Whether a mode brings its own colors.
            0x31 => {
                let old = self.peek(note::CARD_MORE);
                self.bus_write(note::CARD_MORE, old & !8 | (al & 1) << 3);
            }
            // Printing the screen, the card's memory, grays, and the shape of the cursor stay as
            // they are.
            0x20 | 0x32 | 0x33 | 0x34 => {}
            0x36 => {
                let first = &mut self.video.sequencer[1];
                *first = *first & !0x20 | (al & 1) << 5;
            }
            _ => return Err(Otherwise::Unknown),
        }
        self.cpu.set_al(0x12);
        Ok(())
    }
}

impl Mode {
    /// Which planes a dot's color uses.
    fn planes(&self) -> u8 {
        match self.number {
            6 | 0x11 => 1,
            _ => 15,
        }
    }
}
