//! What a screen shows.

use alloc::string::String;
use alloc::vec::Vec;

use super::Video;
use crate::text;

/// What a PC's screen shows at one moment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    /// How many dots are in a row.
    pub width: usize,
    /// How many rows there are. A row that the card draws twice, to fill the screen, counts once.
    pub height: usize,
    /// The number of each dot's color, row by row from the top left.
    pub dots: Vec<u8>,
    /// The colors as red, green and blue, each from 0 to 255.
    pub colors: Vec<[u8; 3]>,
}

impl Picture {
    /// The color of a dot.
    pub fn color(&self, x: usize, y: usize) -> [u8; 3] {
        self.colors[self.dots[y * self.width + x] as usize]
    }
}

/// How the card makes dots out of bytes.
#[derive(Clone, Copy, PartialEq)]
enum Look {
    Text,
    /// One bit of each dot in each plane.
    Planes,
    /// Two bits of a dot side by side, as on the first color card.
    Pairs,
    /// A byte for each dot.
    Bytes,
}

impl Video {
    fn look(&self) -> Look {
        if self.shows_text() {
            Look::Text
        } else if self.graphics[5] & 0x40 != 0 {
            Look::Bytes
        } else if self.graphics[5] & 0x20 != 0 {
            Look::Pairs
        } else {
            Look::Planes
        }
    }

    /// How many of the card's lines the picture takes.
    pub(super) fn seen_lines(&self) -> usize {
        let high = self.controller[7] as usize;
        (self.controller[18] as usize | (high >> 1 & 1) << 8 | (high >> 6 & 1) << 9) + 1
    }

    /// How many lines a character has, or a dot in most graphics modes.
    fn row_height(&self) -> usize {
        (self.controller[9] as usize & 0x1F) + 1
    }

    /// How many columns of eight dots there are, or of nine.
    fn columns(&self) -> usize {
        self.controller[1] as usize + 1
    }

    /// The offset in the planes where the picture starts.
    fn start(&self) -> usize {
        u16::from_be_bytes([self.controller[12], self.controller[13]]) as usize
    }

    /// The offset that a count leads to, on a line within a row.
    fn offset(&self, count: usize, line: usize) -> usize {
        let how = self.controller[23];
        let mut offset = if self.controller[20] & 0x40 != 0 {
            count << 2 | count >> 14 & 3
        } else if how & 0x40 == 0 {
            count << 1 | count >> (if how & 0x20 != 0 { 15 } else { 13 }) & 1
        } else {
            count
        };
        // On the first cards, each line of a row was in a part of memory of its own.
        if how & 1 == 0 {
            offset = offset & !0x2000 | (line & 1) << 13;
        }
        if how & 2 == 0 {
            offset = offset & !0x4000 | (line >> 1 & 1) << 14;
        }
        offset & 0xFFFF
    }

    /// What becomes of one of 16 colors, as a number for [`colors`](Self::colors).
    fn color_of(&self, dot: u8) -> u8 {
        let dot = dot & self.attributes[18] & 15;
        let color = self.attributes[dot as usize] & 0x3F;
        let high = self.attributes[20];
        let color = if self.attributes[16] & 0x80 != 0 {
            color & 15 | (high & 15) << 4
        } else {
            color | (high & 12) << 4
        };
        color & self.color_mask
    }

    /// How many lines go by before the card draws something else. Lines that are the same as the
    /// one before, by how the card works, are left out of the picture.
    fn lines_alike(&self) -> usize {
        let is_doubled = self.controller[9] & 0x80 != 0;
        let repeats = if self.shows_text() || self.controller[23] & 3 != 3 {
            1
        } else {
            self.row_height()
        };
        repeats * (1 + is_doubled as usize)
    }

    /// How many dots wide a column is.
    fn column_width(&self) -> usize {
        match self.look() {
            Look::Bytes => 4,
            Look::Text if self.sequencer[1] & 1 == 0 => 9,
            _ => 8,
        }
    }

    /// How many dots wide and high the picture is now.
    pub fn size(&self) -> (usize, usize) {
        let height = self.seen_lines().div_ceil(self.lines_alike());
        (self.columns() * self.column_width(), height)
    }

    /// What the screen shows, after this many pictures. That only decides what blinks.
    pub fn picture(&self, pictures: u64) -> Picture {
        let look = self.look();
        let is_doubled = self.controller[9] & 0x80 != 0;
        let row_height = self.row_height();
        let step = self.lines_alike();
        let (width, height) = self.size();
        let lines = self.seen_lines();

        let mut picture = Picture {
            width,
            height,
            dots: Vec::with_capacity(width * height),
            colors: Vec::with_capacity(256),
        };
        let full = |part: u8| part << 2 | part >> 4;
        picture
            .colors
            .extend(self.colors.iter().map(|color| color.map(full)));

        // Switched off, or partway through a change of colors.
        if self.sequencer[1] & 0x20 != 0 || self.chosen.attribute & 0x20 == 0 {
            picture.dots.resize(width * height, 0);
            picture.colors[0] = [0; 3];
            return picture;
        }

        let colors: [u8; 16] = core::array::from_fn(|dot| self.color_of(dot as u8));
        let high = self.controller[7] as usize;
        let split = self.controller[24] as usize
            | (high >> 4 & 1) << 8
            | (self.controller[9] as usize >> 6 & 1) << 9;
        let row_width = self.controller[19] as usize * 2;
        let mut aside = self.dots_aside(look);
        let mut count = self.start() + (self.controller[8] as usize >> 5 & 3);
        let mut line = self.controller[8] as usize & 0x1F;
        let mut is_second = false;
        let mut row = Vec::with_capacity(width + 9);
        for seen in 0..lines {
            if seen == split + 1 {
                // The lower part always shows the start of memory.
                (count, line, is_second) = (0, 0, false);
                if self.attributes[16] & 0x20 != 0 {
                    aside = 0;
                }
            }
            if seen % step == 0 {
                row.clear();
                // One more, for when the picture is moved aside.
                for column in 0..self.columns() + (aside > 0) as usize {
                    let at = (count + column) & 0xFFFF;
                    let bytes = self.bytes(self.offset(at, line));
                    match look {
                        Look::Text => {
                            self.draw_letter(&mut row, bytes, line, at, pictures, &colors)
                        }
                        Look::Bytes => row.extend(bytes.map(|dot| dot & self.color_mask)),
                        Look::Planes => row.extend((0..8).rev().map(|bit| {
                            let dot = (0..4).map(|plane| (bytes[plane] >> bit & 1) << plane);
                            colors[dot.sum::<u8>() as usize]
                        })),
                        Look::Pairs => row.extend((0..8).map(|dot| {
                            let (plane, shift) = (dot / 4, 6 - dot % 4 * 2);
                            let low = bytes[plane] >> shift & 3;
                            colors[(low | (bytes[plane + 2] >> shift & 3) << 2) as usize]
                        })),
                    }
                }
                picture.dots.extend_from_slice(&row[aside..aside + width]);
            }
            if is_doubled {
                is_second = !is_second;
                if is_second {
                    continue;
                }
            }
            line += 1;
            if line >= row_height {
                line = 0;
                count += row_width;
            }
        }
        picture
    }

    /// How many dots the picture is moved to the left.
    fn dots_aside(&self, look: Look) -> usize {
        let aside = self.attributes[19] as usize & 15;
        match look {
            Look::Bytes => (aside & 7) / 2,
            // With nine dots to a letter, 8 is where it starts.
            Look::Text if self.sequencer[1] & 1 == 0 => match aside {
                0..=7 => aside + 1,
                _ => 0,
            },
            _ => aside & 7,
        }
    }

    /// Draw one line of a letter.
    fn draw_letter(
        &self,
        row: &mut Vec<u8>,
        [letter, color, ..]: [u8; 4],
        line: usize,
        at: usize,
        pictures: u64,
        colors: &[u8; 16],
    ) {
        // The bit that is for bright letters can also choose between two fonts.
        let chosen = self.sequencer[3];
        let font = if color & 8 != 0 {
            chosen >> 2 & 3 | chosen >> 3 & 4
        } else {
            chosen & 3 | chosen >> 2 & 4
        };
        // The fonts are 16 KB apart, and then four more are in between.
        let font = (font as usize & 3) << 14 | (font as usize >> 2) << 13;
        let shape = self.bytes(font + letter as usize * 32 + line)[2];
        let blinks = self.attributes[16] & 8 != 0;
        let mut front = color & 15;
        let mut back = color >> 4;
        if blinks {
            if back & 8 != 0 && pictures & 16 != 0 {
                front = back & 7;
            }
            back &= 7;
        }
        let cursor = u16::from_be_bytes([self.controller[14], self.controller[15]]) as usize;
        let (first, last) = (self.controller[10], self.controller[11] as usize & 0x1F);
        let is_cursor = at == cursor
            && first & 0x20 == 0
            && (first as usize & 0x1F..=last).contains(&line)
            && pictures & 8 == 0;
        let shape = if is_cursor { 0xFF } else { shape };
        let [front, back] = [front, back].map(|color| colors[color as usize]);
        let pick = |is_front: bool| if is_front { front } else { back };
        row.extend((0..8).rev().map(|bit| pick(shape >> bit & 1 != 0)));
        if self.sequencer[1] & 1 == 0 {
            // Lines and corners reach the next letter.
            let joins = (0xC0..=0xDF).contains(&letter) && self.attributes[16] & 4 != 0;
            row.push(pick(is_cursor || joins && shape & 1 != 0));
        }
    }

    /// The text on the screen, a line for each row. `None` in a graphics mode.
    pub fn text(&self) -> Option<Vec<String>> {
        if !self.shows_text() {
            return None;
        }
        let rows = self.seen_lines() / self.row_height();
        let row_width = self.controller[19] as usize * 2;
        let letter = |row, column| {
            let count = self.start() + row * row_width + column;
            text::picture(self.bytes(self.offset(count & 0xFFFF, 0))[0])
        };
        let row = |row| {
            (0..self.columns())
                .map(|column| letter(row, column))
                .collect()
        };
        Some((0..rows).map(row).collect())
    }
}
