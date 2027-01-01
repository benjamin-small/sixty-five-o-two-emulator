//! The video card.

mod picture;

use alloc::vec::Vec;

pub use picture::Picture;

use crate::Pages;

/// Where the card can answer: from here, for 128 KB.
pub const WINDOW: u32 = 0xA_0000;
/// How much of the PC's memory the card can answer for.
pub const WINDOW_SIZE: u32 = 0x2_0000;
/// How much memory each of its four planes has.
pub const PLANE: usize = 0x1_0000;

/// How many lines the card draws in a second, seen or not.
const LINES_PER_SECOND: u64 = 31_469;

/// One of the card's registers, by the port it is behind and its number there. Those that have a
/// port to themselves are number 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Register {
    /// The port that a program writes it through.
    pub port: u16,
    /// Which of the registers there it is.
    pub index: u8,
}

/// A VGA card.
///
/// It has four planes of 64 KB, side by side: one address is a byte in each. Registers say how
/// a program's reads and writes are spread over them, and how the picture is made from them. In
/// text, plane 0 has the characters, plane 1 their colors, and plane 2 their shapes. With 16
/// colors, each plane has one bit of a dot's color. With 256, each has every fourth dot.
///
/// Nothing is kept about modes. A mode is only what the BIOS puts in the registers, and programs
/// mix their own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Video {
    /// The planes. The byte at an offset in a plane is at `offset * 4 + plane`.
    pub planes: Pages,
    /// What the last read found in each plane. Writes can use it.
    pub latches: [u8; 4],
    /// Port 3C2h: which clock it uses, and the shape of the screen.
    pub general: u8,
    /// Which planes are written to, and how addresses are spread over them. Port 3C5h.
    pub sequencer: [u8; 5],
    /// The size of the picture, where it starts, and the cursor. Port 3D5h.
    pub controller: [u8; 25],
    /// How bytes are read and written. Port 3CFh.
    pub graphics: [u8; 9],
    /// What becomes of each of 16 colors. Port 3C0h.
    pub attributes: [u8; 21],
    /// The 256 colors as red, green and blue, each from 0 to 63.
    pub colors: [[u8; 3]; 256],
    /// Which bits of a color's number count. Port 3C6h.
    pub color_mask: u8,
    /// Which registers the program has chosen to write or read next.
    pub chosen: Chosen,
    /// Registers that a program wrote to and that change nothing here. If a picture looks wrong,
    /// this may say why.
    pub ignored: Vec<Register>,
}

/// Which registers a program has chosen. Many share a port, so it says a number first.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Chosen {
    /// Of [`Video::sequencer`]. Port 3C4h.
    pub sequencer: u8,
    /// Of [`Video::controller`]. Port 3D4h.
    pub controller: u8,
    /// Of [`Video::graphics`]. Port 3CEh.
    pub graphics: u8,
    /// Of [`Video::attributes`]. Port 3C0h. Bit 5 shows the picture.
    pub attribute: u8,
    /// Whether the next number at port 3C0h is a register's value.
    pub attribute_comes: bool,
    /// The color that is written next. Port 3C8h.
    pub color_written: u8,
    /// The color that is read next. Port 3C7h.
    pub color_read: u8,
    /// Which of its red, green and blue is next.
    pub color_part: u8,
    /// Whether colors were last chosen for reading.
    pub reads_colors: bool,
}

impl Default for Video {
    fn default() -> Self {
        Self {
            planes: Pages::zeros(PLANE * 4),
            latches: [0; 4],
            general: 0,
            sequencer: [0; 5],
            controller: [0; 25],
            graphics: [0; 9],
            attributes: [0; 21],
            colors: [[0; 3]; 256],
            color_mask: 0xFF,
            chosen: Chosen::default(),
            ignored: Vec::new(),
        }
    }
}

/// How an address leads to the planes.
#[derive(Clone, Copy, PartialEq)]
enum Spread {
    /// All four, by their masks.
    Planes,
    /// The planes take turns, four addresses for each offset. What mode 13h does.
    Four,
    /// Even addresses lead to planes 0 and 2, and odd ones to 1 and 3. What text does.
    Two,
}

impl Video {
    /// Whether the picture is text.
    pub fn shows_text(&self) -> bool {
        self.graphics[6] & 1 == 0
    }

    /// The offset in the card's memory for one of the PC's addresses, if the card answers there.
    #[inline(always)]
    fn place(&self, address: u32) -> Option<usize> {
        let offset = address.wrapping_sub(WINDOW);
        let (start, len) = match self.graphics[6] >> 2 & 3 {
            0 => (0, 0x2_0000),
            1 => (0, 0x1_0000),
            2 => (0x1_0000, 0x8000),
            _ => (0x1_8000, 0x8000),
        };
        let place = offset.wrapping_sub(start);
        (place < len).then_some(place as usize & 0xFFFF)
    }

    #[inline(always)]
    fn spread(&self) -> Spread {
        match self.sequencer[4] & 0xC {
            0 => Spread::Two,
            4 => Spread::Planes,
            _ => Spread::Four,
        }
    }

    #[inline(always)]
    fn bytes(&self, offset: usize) -> [u8; 4] {
        self.planes.row(offset * 4).unwrap_or_default()
    }

    /// Where a read finds its four bytes, and which of them it gives.
    #[inline(always)]
    fn source(&self, place: usize) -> (usize, usize) {
        let chosen = self.graphics[4] as usize & 3;
        match self.spread() {
            Spread::Four => (place & !3, place & 3),
            _ if self.graphics[5] & 0x10 != 0 => (place & !1, chosen & 2 | place & 1),
            _ => (place, chosen),
        }
    }

    /// What a read would give now, without changing anything. Where the card doesn't answer,
    /// every bit is 1.
    pub fn peek(&self, address: u32) -> u8 {
        let Some(place) = self.place(address) else {
            return 0xFF;
        };
        let (offset, plane) = self.source(place);
        self.answer(self.bytes(offset), plane)
    }

    /// Put a byte where [`peek`](Self::peek) finds it, whatever the masks say.
    pub fn poke(&mut self, address: u32, value: u8) {
        if let Some(place) = self.place(address) {
            let (offset, plane) = self.source(place);
            self.planes.set(offset * 4 + plane, value);
        }
    }

    #[inline(always)]
    fn answer(&self, bytes: [u8; 4], plane: usize) -> u8 {
        if self.graphics[5] & 8 == 0 {
            return bytes[plane];
        }
        // Which of the eight dots have the color that the program looks for.
        let differs = (0..4)
            .filter(|plane| self.graphics[7] >> plane & 1 != 0)
            .map(|plane| bytes[plane] ^ all(self.graphics[2] >> plane))
            .fold(0, |all, one| all | one);
        !differs
    }

    /// Answer a program's read.
    #[inline(always)]
    pub fn read(&mut self, address: u32) -> u8 {
        let Some(place) = self.place(address) else {
            return 0xFF;
        };
        let (offset, plane) = self.source(place);
        self.latches = self.bytes(offset);
        self.answer(self.latches, plane)
    }

    /// Accept a program's write.
    #[inline(always)]
    pub fn write(&mut self, address: u32, value: u8) {
        let Some(place) = self.place(address) else {
            return;
        };
        let (offset, planes) = match self.spread() {
            Spread::Planes => (place, 0b1111),
            Spread::Four => (place & !3, 1 << (place & 3)),
            Spread::Two => (place & !1, 0b0101 << (place & 1)),
        };
        let planes = planes & self.sequencer[2];
        let mut bytes = self.bytes(offset);
        let turned = value.rotate_right(self.graphics[3] as u32 & 7);
        for (plane, byte) in bytes.iter_mut().enumerate() {
            if planes >> plane & 1 == 0 {
                continue;
            }
            let latch = self.latches[plane];
            let fixed = all(self.graphics[0] >> plane);
            let (new, mask) = match self.graphics[5] & 3 {
                0 if self.graphics[1] >> plane & 1 != 0 => (fixed, self.graphics[8]),
                0 => (turned, self.graphics[8]),
                1 => (latch, 0),
                2 => (all(value >> plane), self.graphics[8]),
                _ => (fixed, self.graphics[8] & turned),
            };
            let new = match self.graphics[3] >> 3 & 3 {
                0 => new,
                1 => new & latch,
                2 => new | latch,
                _ => new ^ latch,
            };
            *byte = new & mask | latch & !mask;
        }
        self.planes.set_row(offset * 4, bytes);
    }

    /// Write several bytes at once, if they all go straight to memory, as in mode 13h. Returns
    /// whether that was so.
    #[inline(always)]
    pub(crate) fn write_row<const N: usize>(&mut self, address: u32, bytes: [u8; N]) -> bool {
        let is_plain = self.sequencer[4] & 8 != 0
            && self.sequencer[2] & 15 == 15
            && self.graphics[5] & 3 == 0
            && (self.graphics[1], self.graphics[3], self.graphics[8]) == (0, 0, 0xFF);
        match self.place(address) {
            Some(place) if is_plain && place & 3 <= 4 - N => {
                self.planes.set_row((place & !3) * 4 + (place & 3), bytes)
            }
            _ => false,
        }
    }

    /// How many lines the card draws for one picture, with those that nobody sees.
    fn lines(&self) -> u64 {
        let high = self.controller[7] as u64;
        let lines = self.controller[6] as u64 | (high & 1) << 8 | (high >> 5 & 1) << 9;
        lines + 2
    }

    /// How many pictures the card has drawn at a tick.
    pub fn pictures(&self, now: u64, ticks_per_second: u64) -> u64 {
        self.line(now, ticks_per_second).0
    }

    /// The tick at which the card begins another picture, if it goes on as it is at this one.
    pub fn next_picture(&self, now: u64, ticks_per_second: u64) -> u64 {
        let begun = self.pictures(now, ticks_per_second) as u128 + 1;
        let parts = begun * self.lines() as u128 * 100 * ticks_per_second.max(1) as u128;
        let tick = parts.div_ceil(LINES_PER_SECOND as u128 * 100) as u64;
        tick.max(now + 1)
    }

    /// How many pictures were drawn, the line it is drawing now, and how far it is along that
    /// line, in parts of 100.
    fn line(&self, now: u64, ticks_per_second: u64) -> (u64, u64, u64) {
        let hundredths = now as u128 * LINES_PER_SECOND as u128 * 100;
        let hundredths = (hundredths / ticks_per_second.max(1) as u128) as u64;
        let (all_lines, along) = (hundredths / 100, hundredths % 100);
        (all_lines / self.lines(), all_lines % self.lines(), along)
    }

    /// Port 3DAh, which says whether the card is between two pictures.
    fn status(&self, now: u64, ticks_per_second: u64) -> u8 {
        let (_, line, along) = self.line(now, ticks_per_second);
        let high = self.controller[7] as u64;
        let start = self.controller[16] as u64 | (high >> 2 & 1) << 8 | (high >> 7 & 1) << 9;
        // The end only has four bits, so it is the next line with those.
        let len = (self.controller[17] as u64).wrapping_sub(start) & 15;
        let returns = (start..start + len).contains(&line);
        let is_seen = line < self.seen_lines() as u64 && along < 80;
        (returns as u8) << 3 | !is_seen as u8
    }

    /// Read one of the card's ports, from 3C0h to 3DAh. `None` if there is none.
    pub fn input(&mut self, port: u16, now: u64, ticks_per_second: u64) -> Option<u8> {
        let chosen = &mut self.chosen;
        Some(match port {
            0x3C0 => chosen.attribute,
            0x3C1 => entry(&self.attributes, chosen.attribute & 0x1F),
            // Whether a screen is there. It is, and it shows colors.
            0x3C2 => 0x10,
            0x3C4 => chosen.sequencer,
            0x3C5 => entry(&self.sequencer, chosen.sequencer),
            0x3C6 => self.color_mask,
            0x3C7 => chosen.reads_colors as u8 * 3,
            0x3C8 => chosen.color_written,
            0x3C9 => {
                let value = self.colors[chosen.color_read as usize][chosen.color_part as usize % 3];
                chosen.color_part = (chosen.color_part + 1) % 3;
                if chosen.color_part == 0 {
                    chosen.color_read = chosen.color_read.wrapping_add(1);
                }
                value
            }
            0x3CA => 0,
            0x3CC => self.general,
            0x3CE => chosen.graphics,
            0x3CF => entry(&self.graphics, chosen.graphics),
            0x3D4 => chosen.controller,
            0x3D5 => entry(&self.controller, chosen.controller),
            0x3DA => {
                chosen.attribute_comes = false;
                self.status(now, ticks_per_second)
            }
            _ => return None,
        })
    }

    /// Write to one of the card's ports. Returns whether there is one.
    pub fn output(&mut self, port: u16, value: u8) -> bool {
        let chosen = &mut self.chosen;
        match port {
            0x3C0 if chosen.attribute_comes => {
                chosen.attribute_comes = false;
                let index = chosen.attribute & 0x1F;
                self.set(port, index, value);
            }
            0x3C0 => {
                chosen.attribute_comes = true;
                chosen.attribute = value & 0x3F;
            }
            0x3C2 => {
                self.general = value;
                // The color or the monochrome addresses, and its memory on or off. It also
                // chooses a clock, but the registers for lines say enough.
                self.ignore(port, 0);
            }
            0x3C4 => chosen.sequencer = value,
            0x3C5 => self.set(port, self.chosen.sequencer, value),
            0x3C6 => self.color_mask = value,
            0x3C7 => {
                chosen.color_read = value;
                chosen.color_part = 0;
                chosen.reads_colors = true;
            }
            0x3C8 => {
                chosen.color_written = value;
                chosen.color_part = 0;
                chosen.reads_colors = false;
            }
            0x3C9 => {
                let color = &mut self.colors[chosen.color_written as usize];
                color[chosen.color_part as usize % 3] = value & 0x3F;
                chosen.color_part = (chosen.color_part + 1) % 3;
                if chosen.color_part == 0 {
                    chosen.color_written = chosen.color_written.wrapping_add(1);
                }
            }
            0x3CE => chosen.graphics = value,
            0x3CF => self.set(port, self.chosen.graphics, value),
            0x3D4 => chosen.controller = value,
            0x3D5 => self.set(port, self.chosen.controller, value),
            _ => return false,
        }
        true
    }

    /// Change a register that shares its port with others.
    fn set(&mut self, port: u16, index: u8, value: u8) {
        let mut value = value;
        let registers: &mut [u8] = match port {
            0x3C0 => &mut self.attributes,
            0x3C5 => &mut self.sequencer,
            0x3CF => &mut self.graphics,
            _ => {
                // One bit of the 18th locks the first eight. Only the bit that belongs to the
                // line where the picture is split can still be changed.
                if index < 8 && self.controller[17] & 0x80 != 0 {
                    if index != 7 {
                        return;
                    }
                    value = self.controller[7] & !0x10 | value & 0x10;
                }
                &mut self.controller
            }
        };
        if let Some(register) = registers.get_mut(index as usize) {
            *register = value;
        }
        let is_used = match port {
            0x3C0 => index != 0x11 && index < 21,
            0x3C5 => matches!(index, 1..=4),
            0x3CF => index < 9,
            // The rest are times within a line, and what a screen shows outside of the picture.
            _ => matches!(index, 1 | 6 | 7 | 0x08..=0x14 | 0x17 | 0x18),
        };
        if !is_used {
            self.ignore(port, index);
        }
    }

    fn ignore(&mut self, port: u16, index: u8) {
        let register = Register { port, index };
        if let Err(at) = self.ignored.binary_search(&register) {
            self.ignored.insert(at, register);
        }
    }
}

/// Eight times the lowest bit.
#[inline(always)]
fn all(bit: u8) -> u8 {
    0u8.wrapping_sub(bit & 1)
}

fn entry(registers: &[u8], index: u8) -> u8 {
    registers.get(index as usize).copied().unwrap_or(0)
}
