//! Sprites: eight small pictures that the video chip moves over the screen by
//! itself.
//!
//! A sprite is 24 dots by 21 lines, so 63 bytes. The chip fetches 3 of them for
//! each line, in the gap between that line's picture and the next one's. It
//! needs two cycles for each sprite, and three more beforehand to be sure of
//! having the bus, and the processor has to wait for all of them.
//!
//! The chip never looks at the whole of a sprite. It starts one when the line
//! number equals the sprite's place, counts through its bytes, and stops at the
//! end. So a program can move a sprite that is done further down and have it
//! again, and that is how games show more than eight.

use crate::records::{Purpose, VideoRead};
use crate::vic::{Vic, VideoMemory, CYCLES_PER_LINE, IDLE_ADDRESS};

/// The cycle that fetches where the first sprite's shape is. Each sprite has two
/// cycles, one after the other, so the last ones are on the next line.
const FIRST_FETCH: u8 = 58;
/// How many bytes a sprite has.
const BYTES: u8 = 63;
/// The cycle that draws the dots at place 0. The places go on to 503.
const FIRST_PLACE: u8 = 15;
/// The place where the chip decides which sprites to draw from there on.
const START_OR_STOP: u16 = 356;
/// The place where the first sprite is held up because it is about to be fetched.
/// For this and the next two, each of the others is 16 further on.
const HOLD: u16 = 355;
/// The place where it stops being drawn, if it was.
const CUT_OFF: u16 = 362;
/// The place from which it can be drawn again, with its new row.
const READY: u16 = 367;

/// One sprite, partway through being fetched and drawn. Where it is and how it
/// looks are in the chip's registers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sprite {
    /// Whether the chip fetches the sprite on each line, which is what takes
    /// time from the processor.
    pub fetching: bool,
    /// Whether it draws what it has fetched.
    pub showing: bool,
    /// Which of the sprite's 63 bytes this line starts at ("MCBASE").
    pub row_start: u8,
    /// Which byte is fetched next ("MC").
    pub position: u8,
    /// Whether the next line moves on to the sprite's next row. In a tall
    /// sprite that is only every second line.
    pub next_row: bool,
    /// Where the shape is, in steps of 64 bytes, within the 16K the chip sees.
    pub pointer: u8,
    /// The three bytes of the row fetched last.
    pub fetched: [u8; 3],
    /// The dots still to be drawn on this line. They move along one bit at a
    /// time, so the next one is always the top bit.
    pub pixels: u32,
    /// How many of them are left. The chip looks for the sprite's place on the
    /// line until it has been there.
    pub pixels_left: u8,
    /// Whether the beam is at the sprite.
    pub drawing: bool,
    /// Whether drawing is held up because the sprite is being fetched. If the
    /// beam is at the sprite, the same dot goes on for a few pixels, and the rest
    /// never shows.
    pub held: bool,
    /// Two bits that choose the color, 0 for none. In multicolor they come from
    /// a pair of dots and last for two; otherwise one dot sets the upper one.
    pub color_bits: u8,
    /// Whether the next pixel is the second half of a dot in a wide sprite.
    pub second_of_wide: bool,
    /// Whether the next dot is the second of a pair.
    pub second_of_pair: bool,
}

impl Default for Sprite {
    fn default() -> Self {
        Self {
            fetching: false,
            showing: false,
            row_start: 0,
            position: 0,
            next_row: true,
            pointer: 0,
            fetched: [0; 3],
            pixels: 0,
            pixels_left: 0,
            drawing: false,
            held: false,
            color_bits: 0,
            second_of_wide: false,
            second_of_pair: false,
        }
    }
}

impl Sprite {
    /// Where the sprite's next byte is. This also moves on to the one after.
    fn next_address(&mut self) -> u16 {
        let address = (self.pointer as u16) << 6 | self.position as u16;
        self.position = self.position.wrapping_add(1) & 0x3F;
        address
    }

    /// Whether the chip has anything to do for the sprite on this line, besides
    /// going through the motions of fetching it. One that is held up still has
    /// to be let go.
    fn in_use(&self) -> bool {
        self.fetching || self.showing || self.drawing || self.held
    }

    /// Get ready to draw the row that was fetched last.
    fn load(&mut self) {
        let [first, second, third] = self.fetched;
        self.pixels = u32::from_be_bytes([first, second, third, 0]);
        self.pixels_left = 24;
    }

    /// Start or stop drawing the sprite, once its row for the next line is due.
    fn start_or_stop(&mut self, on_its_line: bool) {
        if !self.fetching {
            self.showing = false;
        } else if on_its_line && !self.showing {
            self.showing = true;
            // If the beam gets to it before its first row has been fetched, this
            // is what it shows.
            self.load();
        }
    }

    /// The beam has reached the sprite.
    fn start_drawing(&mut self) {
        if !self.drawing {
            self.drawing = true;
            self.second_of_wide = false;
            self.second_of_pair = false;
        }
    }

    /// Move on by one pixel. Afterwards `color_bits` has its color.
    fn next_pixel(&mut self, wide: bool, multicolor: bool) {
        if !self.second_of_wide {
            if multicolor && self.second_of_pair {
                self.second_of_pair = false;
            } else if self.pixels_left == 0 {
                self.drawing = false;
                return;
            } else {
                let top_two = (self.pixels >> 30) as u8;
                self.color_bits = if multicolor { top_two } else { top_two & 0b10 };
                self.second_of_pair = true;
            }
            self.pixels <<= 1;
            self.pixels_left = self.pixels_left.saturating_sub(1);
        }
        self.second_of_wide = wide && !self.second_of_wide;
    }
}

/// Registers the sprites use. Each but the first two has a bit for each sprite.
impl Vic {
    /// How far from the left each sprite is, and from the top, in turn.
    const PLACES: usize = 0x00;
    const HIGH_PLACES: usize = 0x10;
    const SPRITES_ON: usize = 0x15;
    pub(crate) const TALL: usize = 0x17;
    pub(crate) const BEHIND: usize = 0x1B;
    pub(crate) const MULTICOLOR: usize = 0x1C;
    pub(crate) const WIDE: usize = 0x1D;
    /// The two colors that sprites in multicolor share, then each one's own.
    pub(crate) const SHARED_COLORS: usize = 0x25;
    pub(crate) const SPRITE_COLORS: usize = 0x27;

    /// How far from the left a sprite is.
    pub(crate) fn sprite_place(registers: &[u8; 64], number: usize) -> u16 {
        let high = registers[Self::HIGH_PLACES] >> number & 1;
        registers[Self::PLACES + number * 2] as u16 | (high as u16) << 8
    }

    /// Whether the chip needs the bus for a sprite on this cycle: for the two
    /// that fetch it, and three before.
    pub(crate) fn wants_sprite(&self) -> bool {
        let since_first = (self.cycle + CYCLES_PER_LINE + 3 - FIRST_FETCH) % CYCLES_PER_LINE;
        let wants = |(number, sprite): (u8, &Sprite)| {
            sprite.fetching && (number * 2..number * 2 + 5).contains(&since_first)
        };
        since_first < 8 * 2 + 3 && (0..).zip(&self.sprites).any(wants)
    }

    /// Start the sprites whose line this is, and keep count of their rows.
    pub(crate) fn count_sprite_rows(&mut self) {
        match self.cycle {
            16 => {
                let tall = self.registers[Self::TALL];
                for (number, sprite) in self.sprites.iter_mut().enumerate() {
                    // `choose_tall` has seen to this, unless the register was
                    // changed by hand.
                    sprite.next_row |= tall >> number & 1 == 0;
                    if sprite.next_row {
                        sprite.row_start = sprite.position;
                    }
                    if sprite.row_start == BYTES {
                        sprite.fetching = false;
                    }
                }
            }
            55 | 56 => {
                for number in 0..8 {
                    let has = |register: usize| self.registers[register] >> number & 1 != 0;
                    let (on, tall) = (has(Self::SPRITES_ON), has(Self::TALL));
                    let on_its_line = self.on_its_line(number, &self.registers);
                    let sprite = &mut self.sprites[number];
                    let starts = on && on_its_line && !sprite.fetching;
                    if starts {
                        sprite.fetching = true;
                        sprite.row_start = 0;
                        sprite.next_row = true;
                    }
                    if self.cycle == 56 && sprite.fetching && tall {
                        sprite.next_row = !sprite.next_row;
                    }
                    if starts {
                        self.note_start(number);
                    }
                }
            }
            FIRST_FETCH => {
                for sprite in &mut self.sprites {
                    sprite.position = sprite.row_start;
                }
            }
            _ => {}
        }
    }

    /// Whether this is the line a sprite starts on.
    fn on_its_line(&self, number: usize, registers: &[u8; 64]) -> bool {
        registers[Self::PLACES + number * 2 + 1] == self.line as u8
    }

    /// A program has chosen which sprites are tall. Those that aren't move on to
    /// a new row on every line, from now on.
    ///
    /// On one cycle this is just as the chip moves on, and it mixes up where it
    /// was and where it was going. The sprite then ends too early or too late,
    /// which some programs do on purpose ("sprite crunch").
    pub(crate) fn choose_tall(&mut self, tall: u8) {
        for (number, sprite) in self.sprites.iter_mut().enumerate() {
            if tall >> number & 1 != 0 || sprite.next_row {
                continue;
            }
            if self.cycle == 15 {
                let (from, to) = (sprite.row_start, sprite.position);
                sprite.position = 0b10_1010 & (from & to) | 0b01_0101 & (from | to);
            }
            sprite.next_row = true;
        }
    }

    /// Fetch what this cycle has time for: where a sprite's shape is and its
    /// first byte, or the other two. Returns what it read in each half, or `None`
    /// if this isn't a cycle for sprites.
    ///
    /// The chip always has the first half of a cycle, so it always learns where
    /// the shape is, and gets the second byte. It goes through the motions for
    /// sprites it isn't showing, too. If a program then has one start at the
    /// very end of the line, what it read instead shows for one line.
    pub(crate) fn fetch_sprite(
        &mut self,
        memory: &VideoMemory,
    ) -> Option<(VideoRead, Option<VideoRead>)> {
        let since_first = (self.cycle + CYCLES_PER_LINE - FIRST_FETCH) % CYCLES_PER_LINE;
        let number = since_first as usize / 2;
        let has_bus = self.has_bus();
        let pointers = self.screen_memory() | 0x03F8;
        let sprite = self.sprites.get_mut(number)?;
        let whose = Some(number as u8);
        let is_first = since_first.is_multiple_of(2);
        let first = if is_first {
            memory.look(pointers | number as u16, Purpose::SpritePointer, whose)
        } else if sprite.fetching {
            memory.look(sprite.next_address(), Purpose::SpriteShape, whose)
        } else {
            memory.look(IDLE_ADDRESS, Purpose::Nothing, None)
        };
        if is_first {
            sprite.pointer = first.value;
        } else {
            sprite.fetched[1] = first.value;
        }

        let byte = if is_first { 0 } else { 2 };
        let address = sprite.fetching.then(|| sprite.next_address());
        let second = address
            .filter(|_| has_bus)
            .map(|address| memory.look(address, Purpose::SpriteShape, whose));
        // Without the bus the chip sees nothing, unless the processor is using the
        // chip itself; see `overhear`.
        sprite.fetched[byte] = second.map_or(0xFF, |read| read.value);
        if second.is_none() {
            self.missed_byte = Some((number as u8, byte as u8));
        }
        if self.sprites[number].fetching {
            if is_first {
                self.note_pointer(number, memory.bank);
            } else {
                self.note_row(number);
            }
        }
        Some((first, second))
    }

    /// Draw the sprites over 8 pixels, and note what they touch.
    ///
    /// `drawn` says which pixels belong to the picture and not its background,
    /// and `border` which are under the border. There are more of these than
    /// anyone can see, as sprites can touch beyond the edges of the screen.
    ///
    /// As in `draw`, the processor may have just changed a register. A new color
    /// shows from the second of the 8 pixels, being wide or behind the picture
    /// from the seventh, and multicolor from the eighth. A new place counts from
    /// the next 8.
    pub(crate) fn draw_sprites(
        &mut self,
        pixels: &mut [u8; 8],
        drawn: &[bool; 8],
        border: &[bool; 8],
    ) {
        if !self.sprites.iter().any(Sprite::in_use) {
            return;
        }
        let (before, now) = (self.last_registers, self.registers);
        let from = |offset: usize, first: usize| if offset < first { &before } else { &now };
        let has = |registers: &[u8; 64], register: usize, number: usize| {
            registers[register] >> number & 1 != 0
        };
        let beam = (self.cycle + CYCLES_PER_LINE - FIRST_PLACE) % CYCLES_PER_LINE;
        let beam = beam as u16 * 8..beam as u16 * 8 + 8;

        // For each pixel, which sprites have a dot there, and the one in front
        let mut present = [0u8; 8];
        let mut front = [(0, 0); 8];
        for number in (0..8).rev() {
            let mut begins_at = None;
            if !self.sprites[number].in_use() {
                continue;
            }
            let place = Self::sprite_place(&before, number);
            let on_its_line = self.on_its_line(number, &before);
            let [hold, cut_off, ready] = [HOLD, CUT_OFF, READY].map(|at| at + number as u16 * 16);
            let sprite = &mut self.sprites[number];

            let is_here = sprite.showing && sprite.pixels_left > 0 && beam.contains(&place);
            let changes = [START_OR_STOP, hold, cut_off, ready]
                .iter()
                .any(|place| beam.contains(place));
            if !(sprite.drawing || is_here || changes) {
                continue;
            }
            for (offset, x) in beam.clone().enumerate() {
                if x == START_OR_STOP {
                    sprite.start_or_stop(on_its_line);
                }
                if x == hold {
                    sprite.held = true;
                } else if x == cut_off {
                    sprite.drawing = false;
                } else if x == ready {
                    sprite.held = false;
                    sprite.load();
                }
                if x == place && sprite.showing && !sprite.held && sprite.pixels_left > 0 {
                    sprite.start_drawing();
                    begins_at = Some(offset);
                }
                if sprite.drawing && !sprite.held {
                    let wide = has(from(offset, 6), Self::WIDE, number);
                    let multicolor = has(from(offset, 7), Self::MULTICOLOR, number);
                    sprite.next_pixel(wide, multicolor);
                }
                if sprite.drawing && sprite.color_bits != 0 {
                    present[offset] |= 1 << number;
                    front[offset] = (number, sprite.color_bits);
                }
            }
            if let Some(offset) = begins_at {
                // What has just changed counts only if it is in time.
                let mut registers = before;
                registers[Self::BEHIND] = from(offset, 6)[Self::BEHIND];
                registers[Self::WIDE] = from(offset, 6)[Self::WIDE];
                registers[Self::MULTICOLOR] = from(offset, 7)[Self::MULTICOLOR];
                let colors = Self::SHARED_COLORS..Self::SPRITE_COLORS + 8;
                registers[colors.clone()].copy_from_slice(&from(offset, 1)[colors]);
                self.note_looks(number, &registers);
            }
        }
        if present == [0; 8] {
            return;
        }

        let (mut touched_sprites, mut touched_picture) = (0, 0);
        let mut in_front = 0;
        for offset in 0..8 {
            let here = present[offset];
            if here == 0 {
                continue;
            }
            if here.count_ones() > 1 {
                touched_sprites |= here;
            }
            if drawn[offset] {
                touched_picture |= here;
            }
            let (number, color_bits) = front[offset];
            let behind = has(from(offset, 6), Self::BEHIND, number);
            let hidden = border[offset] || (drawn[offset] && behind);
            if !hidden {
                in_front |= 1 << number;
                let register = match color_bits {
                    0b01 => Self::SHARED_COLORS,
                    0b10 => Self::SPRITE_COLORS + number,
                    _ => Self::SHARED_COLORS + 1,
                };
                pixels[offset] = from(offset, 1)[register] & 0x0F;
            }
        }
        self.note_touches(touched_sprites, touched_picture);
        self.note_dots(&present, in_front, touched_picture);
    }

    /// Remember what touched. The first touch since a program last read the
    /// record can interrupt it.
    fn note_touches(&mut self, sprites: u8, picture: u8) {
        if picture != 0 && self.touched_picture == 0 {
            self.interrupts |= 0x02;
        }
        if sprites != 0 && self.touched_sprites == 0 {
            self.interrupts |= 0x04;
        }
        self.touched_picture |= picture;
        self.touched_sprites |= sprites;
    }
}
