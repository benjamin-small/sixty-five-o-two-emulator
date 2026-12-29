//! What the video chip did, for people to look at. The chip itself never looks
//! back at any of this, so changing or clearing it changes nothing else.

use alloc::format;
use alloc::string::String;

use crate::sprites::Sprite;
use crate::vic::{Vic, VideoMemory, CYCLES_PER_LINE, FIRST_VISIBLE_LINE, HEIGHT, LINES};

/// Why the video chip read a byte.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Purpose {
    /// For nothing. The chip can't leave its turn out, so it reads all the same.
    #[default]
    Nothing,
    /// To keep memory from forgetting. A byte that isn't read for a while is
    /// lost, so the chip reads five places on every line, whatever is in them.
    Refresh,
    /// To find out which character goes at a place on the screen. Color memory has
    /// wires of its own, and gives the chip that place's color at the same time.
    Character,
    /// For two of the colors at a place in a bitmap. Color memory gives a third, which
    /// only a bitmap in multicolor uses.
    BitmapColors,
    /// For eight dots of a character or a bitmap.
    Dots,
    /// To find out where a sprite's shape is.
    SpritePointer,
    /// For eight dots of a sprite's shape.
    SpriteShape,
}

/// One byte that the video chip read.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct VideoRead {
    /// Why it read it.
    pub purpose: Purpose,
    /// Which sprite it was for, from 0 to 7, if it was for one.
    pub sprite: Option<u8>,
    /// Where it read, counting from the start of memory and not of the 16K that
    /// the chip sees.
    pub address: u16,
    /// What was there.
    pub value: u8,
    /// Whether it came from the ROM with the character shapes. The chip sees that
    /// at `$1000` and `$9000`, where the processor sees RAM.
    pub from_character_rom: bool,
}

impl VideoRead {
    /// Why it read it, in a few plain words.
    pub fn describe(&self) -> String {
        let of_sprite = |after: &str| match self.sprite {
            Some(number) => format!("sprite {number}{after}"),
            None => format!("a sprite{after}"),
        };
        match self.purpose {
            Purpose::Nothing => "nothing it needs".into(),
            Purpose::Refresh => "to keep memory from forgetting".into(),
            Purpose::Character => "a character for the next row".into(),
            Purpose::BitmapColors => "colors for the next row".into(),
            Purpose::Dots => "dots of the picture".into(),
            Purpose::SpritePointer => format!("where {} is", of_sprite("'s shape")),
            Purpose::SpriteShape => format!("dots of {}", of_sprite("")),
        }
    }
}

/// What the video chip did on one clock cycle of a line.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LineCycle {
    /// What it read in the first half of the cycle, which is always its own.
    pub first: VideoRead,
    /// What it read in the second half. That is the processor's, unless the chip
    /// has taken the bus. `None` if it hadn't, or had nothing to read.
    pub second: Option<VideoRead>,
    /// Whether it asked the processor to stay off the bus. It asks three cycles
    /// before it needs it.
    pub asked_to_wait: bool,
    /// Whether the processor waited. If it was in the middle of writing, it goes
    /// on until that is done, which takes three cycles at most.
    pub waited: bool,
}

/// One time that a sprite was shown. A program can move a sprite that is done
/// further down and have it again, so a picture can have the same one many times.
///
/// How it looks is taken from when the beam first gets to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpriteShown {
    /// Which sprite it was, from 0 to 7.
    pub number: u8,
    /// How far across its left edge was. The text area starts at 24.
    pub x: u16,
    /// The line it started on. It is drawn from the next one down.
    pub line: u16,
    /// How many lines of it have been fetched so far. A whole one has 21, or 42
    /// if it is tall.
    pub lines: u8,
    /// Where its shape was.
    pub address: u16,
    /// Its shape as the chip read it, three bytes to a row. Rows that haven't
    /// been read yet are 0.
    pub shape: [u8; 63],
    /// Its own color, then the two that all sprites in multicolor share.
    pub colors: [u8; 3],
    /// Whether it was in multicolor, with three colors and half as many dots.
    pub multicolor: bool,
    /// Whether it was twice as wide.
    pub wide: bool,
    /// Whether it was twice as tall.
    pub tall: bool,
    /// Whether it was behind the picture.
    pub behind: bool,
    /// Whether any of its dots made it into the picture. None do if the border
    /// or another sprite covers it, or if its shape is empty.
    pub seen: bool,
    /// Which other sprites it has touched, with a bit for each. Unlike the chip's
    /// own record, this doesn't change when a program reads that.
    pub touched_sprites: u8,
    /// Whether it has touched the picture, not counting its background.
    pub touched_picture: bool,
    /// Whether the beam has got to it. Until then a program can still change how all
    /// of it looks.
    pub begun: bool,
    /// Whether its place, shape, colors or size changed after that, so that some of it
    /// looked different.
    pub changed: bool,
}

impl VideoMemory<'_> {
    /// Read a byte, and say so in full.
    pub(crate) fn look(&self, address: u16, purpose: Purpose, sprite: Option<u8>) -> VideoRead {
        let address = address & 0x3FFF;
        let rom_byte = self.rom_byte(address);
        let address = self.bank | address;
        VideoRead {
            purpose,
            sprite,
            address,
            value: rom_byte.unwrap_or_else(|| self.ram[address as usize]),
            from_character_rom: rom_byte.is_some(),
        }
    }
}

impl SpriteShown {
    /// Whether both are the same sprite, in places that overlap. The second may still
    /// be under way.
    fn is_replaced_by(&self, newer: &SpriteShown) -> bool {
        let width = |it: &Self| if it.wide { 48 } else { 24 };
        let height = if newer.tall { 42 } else { 21 };
        self.number == newer.number
            && self.x < newer.x + width(newer)
            && newer.x < self.x + width(self)
            && self.line < newer.line + height
            && newer.line < self.line + self.lines as u16
    }
}

impl Vic {
    /// Every time a sprite was shown in [`picture`](Self::picture) as it is now.
    /// Above the beam that is this frame, and below it still the one before.
    ///
    /// One that the beam is partway down can have some rows from each. If they are at
    /// different places, both are listed, until the beam gets to the last row of the
    /// older one.
    pub fn sprites_in_picture(&self) -> impl Iterator<Item = &SpriteShown> {
        // The last cycle finishes the picture, and nothing of the next one is there.
        let is_whole = self.line == LINES - 1 && self.cycle == CYCLES_PER_LINE;
        let still_there = move |shown: &&SpriteShown| {
            is_whole
                || shown.line + shown.lines as u16 > self.line
                    && !self.sprites_shown.iter().any(|it| shown.is_replaced_by(it))
        };
        let before = self.last_sprites_shown.iter().filter(still_there);
        self.sprites_shown.iter().chain(before)
    }

    /// Note down the cycle being run.
    pub(crate) fn note_cycle(&mut self, done: LineCycle) {
        if let Some(cycle) = self
            .line_cycles
            .get_mut((self.cycle as usize).wrapping_sub(1))
        {
            *cycle = done;
        }
    }

    /// Note down whether the processor waited on it.
    pub(crate) fn note_wait(&mut self, waited: bool) {
        if let Some(cycle) = self
            .line_cycles
            .get_mut((self.cycle as usize).wrapping_sub(1))
        {
            cycle.waited = waited;
        }
    }

    /// The latest time a sprite was shown. If it began at the very bottom of the
    /// last picture, that is where it is listed.
    fn latest(&mut self, number: usize) -> Option<&mut SpriteShown> {
        let is_it = |shown: &&mut SpriteShown| shown.number as usize == number;
        let this_frame = self.sprites_shown.iter_mut().rev().find(is_it);
        this_frame.or_else(|| self.last_sprites_shown.iter_mut().rev().find(is_it))
    }

    /// A picture is finished, so start a new list.
    pub(crate) fn finish_sprites_shown(&mut self) {
        core::mem::swap(&mut self.sprites_shown, &mut self.last_sprites_shown);
        self.sprites_shown.clear();
    }

    /// A sprite has started.
    pub(crate) fn note_start(&mut self, number: usize) {
        let shown = SpriteShown {
            number: number as u8,
            x: 0,
            line: self.line,
            lines: 0,
            address: 0,
            shape: [0; 63],
            colors: [0; 3],
            multicolor: false,
            wide: false,
            tall: false,
            behind: false,
            seen: false,
            touched_sprites: 0,
            touched_picture: false,
            begun: false,
            changed: false,
        };
        self.sprites_shown
            .push(Self::with_looks(shown, &self.registers));
    }

    /// The beam has got to a row of a sprite, with the registers as they count there.
    /// Programs often choose how one looks just after it starts, so the first time is
    /// what matters.
    pub(crate) fn note_looks(&mut self, number: usize, registers: &[u8; 64]) {
        if let Some(shown) = self.latest(number) {
            let now = Self::with_looks(*shown, registers);
            if !shown.begun {
                *shown = SpriteShown { begun: true, ..now };
            } else if now != *shown {
                shown.changed = true;
            }
        }
    }

    /// The same, but looking as some registers say.
    fn with_looks(shown: SpriteShown, registers: &[u8; 64]) -> SpriteShown {
        let number = shown.number as usize;
        let has = |register: usize| registers[register] >> number & 1 != 0;
        let color = |register: usize| registers[register] & 0x0F;
        SpriteShown {
            x: Self::sprite_place(registers, number),
            colors: [
                color(Self::SPRITE_COLORS + number),
                color(Self::SHARED_COLORS),
                color(Self::SHARED_COLORS + 1),
            ],
            multicolor: has(Self::MULTICOLOR),
            wide: has(Self::WIDE),
            tall: has(Self::TALL),
            behind: has(Self::BEHIND),
            ..shown
        }
    }

    /// The chip has looked up where the shape of a sprite in use is.
    pub(crate) fn note_pointer(&mut self, number: usize, bank: u16) {
        let address = bank | (self.sprites[number].pointer as u16) << 6;
        if let Some(shown) = self.latest(number) {
            shown.lines = shown.lines.saturating_add(1);
            if shown.lines == 1 {
                shown.address = address;
            }
            shown.changed |= shown.address != address;
        }
    }

    /// It has read a row of the shape.
    pub(crate) fn note_row(&mut self, number: usize) {
        let Sprite {
            fetched, row_start, ..
        } = self.sprites[number];
        let row = row_start as usize..row_start as usize + 3;
        if let Some(shown) = self.latest(number) {
            if let Some(target) = shown.shape.get_mut(row) {
                target.copy_from_slice(&fetched);
            }
        }
    }

    /// Eight pixels have been drawn. `present` says which sprites have a dot at
    /// each of them, `in_front` which have one that isn't covered, and
    /// `on_picture` which have one on something drawn.
    pub(crate) fn note_dots(&mut self, present: &[u8; 8], in_front: u8, on_picture: u8) {
        let rows = FIRST_VISIBLE_LINE..FIRST_VISIBLE_LINE + HEIGHT as u16;
        let in_front = if rows.contains(&self.line) {
            in_front
        } else {
            0
        };
        let mut left = present.iter().fold(0, |all, here| all | here);
        while left != 0 {
            let own = left & left.wrapping_neg();
            left &= !own;
            let with_it = present.iter().filter(|&here| here & own != 0);
            let others = with_it.fold(0, |all, here| all | here) & !own;
            if let Some(shown) = self.latest(own.trailing_zeros() as usize) {
                shown.seen |= in_front & own != 0;
                shown.touched_sprites |= others;
                shown.touched_picture |= on_picture & own != 0;
            }
        }
    }
}
