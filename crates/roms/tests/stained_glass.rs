//! Stained Glass: its window with and without the chip's help, its story and its organ.
//!
//! The tests look at the picture that comes out, and compare it with the program's own table of
//! which glass each tile is made of.

use std::collections::BTreeSet;

use emu6502_nes::cartridge::{Board, Cartridge, Mmc5};
use emu6502_nes::machine::Machine;
use emu6502_nes::ppu::WIDTH;
use emu6502_nes::Nes;
use emu6502_roms::STAINED_GLASS;

/// Tiles across and down. The rest of each row is for the story.
const WINDOW: (usize, usize) = (20, 28);
const STORY_ROWS: usize = 30;
/// Pictures for each row that the story goes up.
const STORY_PACE: u64 = 48;

struct Glass(Nes);

impl Glass {
    /// The first picture that shows everything.
    fn new() -> Self {
        let mut glass = Self(Nes::new(Cartridge::from_file(STAINED_GLASS.file).unwrap()));
        while glass.get("frame") < 2 {
            glass.frame();
        }
        glass
    }

    fn at(name: &str) -> u16 {
        let address = STAINED_GLASS.address_of(name);
        address.unwrap_or_else(|| panic!("nothing is called {name}"))
    }

    fn get(&self, name: &str) -> u8 {
        self.0.peek(Self::at(name))
    }

    fn chip(&self) -> &Mmc5 {
        match &self.0.cartridge.board {
            Board::Mmc5(chip) => chip,
            other => panic!("the cartridge has another board: {other:?}"),
        }
    }

    fn frame(&mut self) {
        let frame = self.0.ppu.frame;
        while self.0.ppu.frame == frame {
            self.0.tick();
        }
    }

    fn press_a(&mut self) {
        for held in [true, false] {
            self.0.controller1.buttons.a = held;
            (0..4).for_each(|_| self.frame());
        }
    }

    /// The color of each dot, as the video chip numbers them.
    fn color(&self, x: usize, y: usize) -> u8 {
        self.0.ppu.picture[y * WIDTH + x]
    }

    /// Which of the four sets a color is from, and which of its three it is. `None` for black.
    fn glass_of(&self, color: u8) -> Option<(usize, usize)> {
        let palette = &self.0.ppu.palette[..16];
        let at = palette.iter().position(|&it| it == color);
        let at = at.unwrap_or_else(|| panic!("nothing should have color {color:02X}"));
        (at % 4 > 0).then_some((at / 4, at % 4))
    }

    /// The set of colors that a tile of the window shows, if it isn't all black.
    fn set_of_tile(&self, column: usize, row: usize) -> Option<usize> {
        let dots = (0..64).map(|dot| (column * 8 + dot % 8, row * 8 + dot / 8));
        let sets: BTreeSet<_> = dots
            .filter_map(|(x, y)| Some(self.glass_of(self.color(x, y))?.0))
            .collect();
        assert!(sets.len() <= 1, "column {column}, row {row} has {sets:?}");
        sets.first().copied()
    }

    /// What the program says about a tile: its set, and the bank with its shape.
    fn told(&self, column: usize, row: usize) -> (usize, usize) {
        let at = Self::at("glass_map") + (row * WINDOW.0 + column) as u16;
        let byte = usize::from(self.0.peek(at));
        (byte >> 6, byte & 63)
    }

    /// The window as shades, without saying of which glass.
    fn shades(&self) -> Vec<usize> {
        let dots = (0..WINDOW.0 * 8 * WINDOW.1 * 8).map(|dot| (dot % 160, dot / 160));
        dots.map(|(x, y)| self.glass_of(self.color(x, y)).map_or(0, |it| it.1))
            .collect()
    }

    /// The right side of the picture, a line at a time.
    fn story(&self) -> Vec<Vec<u8>> {
        (0..240)
            .map(|y| (WINDOW.0 * 8..WIDTH).map(|x| self.color(x, y)).collect())
            .collect()
    }
}

fn tiles() -> impl Iterator<Item = (usize, usize)> {
    (0..WINDOW.1).flat_map(|row| (0..WINDOW.0).map(move |column| (column, row)))
}

#[test]
fn with_help_every_tile_has_the_glass_it_was_given() {
    let glass = Glass::new();
    let mut shown = 0;
    for (column, row) in tiles() {
        if let Some(set) = glass.set_of_tile(column, row) {
            assert_eq!(set, glass.told(column, row).0, "column {column}, row {row}");
            shown += 1;
        }
    }
    assert!(shown > 400, "{shown}");
}

/// Otherwise the console could have drawn it by itself.
#[test]
fn the_window_needs_the_help() {
    let glass = Glass::new();
    let mixed = (0..WINDOW.1).step_by(2).flat_map(|row| {
        let squares = (0..WINDOW.0).step_by(2);
        squares.map(move |column| (column, row))
    });
    let mixed = mixed.filter(|&(column, row)| {
        let four = (0..4).filter_map(|it| glass.set_of_tile(column + it % 2, row + it / 2));
        four.collect::<BTreeSet<_>>().len() > 1
    });
    assert!(mixed.count() > 40);

    let shapes: BTreeSet<_> = tiles()
        .map(|(column, row)| {
            let shades = (0..64).map(|dot| {
                let color = glass.color(column * 8 + dot % 8, row * 8 + dot / 8);
                glass.glass_of(color).map_or(0, |it| it.1)
            });
            shades.collect::<Vec<_>>()
        })
        .collect();
    assert!(shapes.len() > 256, "{} shapes", shapes.len());
}

#[test]
fn without_help_four_tiles_share_the_first_ones_glass() {
    let mut glass = Glass::new();
    let before = glass.shades();
    glass.press_a();
    let mut changed = 0;
    for (column, row) in tiles() {
        if let Some(set) = glass.set_of_tile(column, row) {
            let first = glass.told(column & !1, row & !1).0;
            assert_eq!(set, first, "column {column}, row {row}");
            changed += usize::from(set != glass.told(column, row).0);
        }
    }
    assert!(changed > 60, "{changed}");
    // The shapes are the same, down to the last line of each bank.
    let after = glass.shades();
    let different = (0..before.len()).find(|&dot| before[dot] != after[dot]);
    assert_eq!(different.map(|dot| (dot % 160, dot / 160)), None);

    glass.press_a();
    for (column, row) in tiles() {
        if let Some(set) = glass.set_of_tile(column, row) {
            assert_eq!(set, glass.told(column, row).0);
        }
    }
}

/// The bank has to change between the end of one line and the start of the next. When the program
/// gets there depends on what it was doing, so try a great many pictures.
#[test]
fn the_banks_change_where_nobody_sees_it() {
    let mut glass = Glass::new();
    let before = glass.shades();
    glass.press_a();
    for _ in 0..600 {
        glass.frame();
        assert!(glass.shades() == before, "picture {}", glass.0.ppu.frame);
    }
}

/// The video chip reads the next line's first tiles from dot 320 on, and this line's last
/// one before dot 256.
#[test]
fn there_is_time_to_spare_when_the_banks_change() {
    let mut glass = Glass::new();
    glass.press_a();
    let (mut first, mut last) = (u16::MAX, 0);
    let mut bank = glass.chip().picture_banks[3];
    for _ in 0..29_781 * 600 {
        glass.0.tick();
        let now = glass.chip().picture_banks[3];
        if now != bank && now != 0 {
            (first, last) = (first.min(glass.0.ppu.dot), last.max(glass.0.ppu.dot));
        }
        bank = now;
    }
    assert!(first > 262 && last < 314, "from dot {first} to {last}");
}

/// How often the cartridge interrupts in a picture.
fn interrupts(glass: &mut Glass) -> usize {
    let (handler, frame) = (Glass::at("next_third"), glass.0.ppu.frame);
    let mut count = 0;
    while glass.0.ppu.frame == frame {
        glass.0.step_instruction();
        count += usize::from(glass.0.cpu.pc == handler);
    }
    count
}

#[test]
fn the_program_has_nothing_to_do_in_a_picture_with_help() {
    let mut glass = Glass::new();
    assert_eq!(interrupts(&mut glass), 0);
    glass.press_a();
    assert_eq!(interrupts(&mut glass), 3);
    glass.press_a();
    assert_eq!(interrupts(&mut glass), 0);
}

/// It says whose colors these are.
#[test]
fn the_line_below_changes_with_the_help() {
    let mut glass = Glass::new();
    let line = |glass: &Glass| -> Vec<u8> {
        let dots = (0..160 * 8).map(|dot| glass.color(dot % 160, 224 + dot / 160));
        dots.collect()
    };
    let with_help = line(&glass);
    glass.press_a();
    assert_ne!(line(&glass), with_help);
    glass.press_a();
    assert_eq!(line(&glass), with_help);
}

/// The whole story goes by, a row at a time, without anything being written but where it starts.
/// It doesn't matter who colors the window.
#[test]
fn the_story_goes_up_by_itself() {
    for helped in [true, false] {
        let mut glass = Glass::new();
        if !helped {
            glass.press_a();
        }
        while glass.chip().split_scroll != 0 {
            glass.frame();
        }
        glass.frame();
        let whole = glass.story();
        assert!(whole.iter().flatten().any(|&color| color != 0x0F));
        let memory = glass.0.cartridge.extra_screens.clone();
        for row in 0..STORY_ROWS {
            let story = glass.story();
            for y in 0..240 {
                assert!(
                    story[y] == whole[(y + row * 8) % 240],
                    "row {row}, {y} down"
                );
            }
            (0..STORY_PACE).for_each(|_| glass.frame());
        }
        assert_eq!(glass.0.cartridge.extra_screens, memory);
    }
}

/// How many steps a note is above A4, going by how many waves a second it has.
fn steps(hertz: f32) -> i32 {
    let steps = 12.0 * (hertz / 440.0).log2();
    assert!(
        (steps - steps.round()).abs() < 0.2,
        "{hertz} is out of tune"
    );
    steps.round() as i32
}

/// What the three parts play now, from the highest down.
fn chord(glass: &Glass) -> [i32; 3] {
    let pulse = |pulse| steps(glass.chip().note(pulse).unwrap().hertz.unwrap());
    let pedal = glass.0.apu.note(2).unwrap().hertz.unwrap();
    [pulse(0), pulse(1), steps(pedal)]
}

#[test]
fn the_organ_plays_three_parts_and_starts_again() {
    let mut glass = Glass::new();
    // F major, from the top: C5, A4 and F3
    assert_eq!(chord(&glass), [3, 0, -16]);
    let (mut chords, mut ends) = (vec![chord(&glass)], 0);
    let mut frames = 0;
    while ends < 2 {
        let before = glass.get("chord_at");
        glass.frame();
        frames += 1;
        let now = glass.get("chord_at");
        if now != before {
            ends += usize::from(now < before);
            chords.push(chord(&glass));
        }
    }
    // 16 bars of four beats, twice
    assert!(
        (2 * 64 * 46 - 2..=2 * 64 * 46).contains(&frames),
        "{frames}"
    );
    let half = (chords.len() - 1) / 2;
    assert_eq!(chords[..half], chords[half..half * 2]);
    for [upper, lower, pedal] in chords {
        assert!(upper > lower && lower > pedal, "{upper}, {lower}, {pedal}");
        // Nothing in it grinds: no two parts are a half step apart, give or take octaves.
        for apart in [upper - lower, lower - pedal, upper - pedal] {
            assert!(
                ![1, 11].contains(&(apart % 12)),
                "{upper}, {lower}, {pedal}"
            );
        }
    }
}

/// The chip's voices are more than the console has, so four of those are still free.
#[test]
fn only_the_pedal_is_one_of_the_consoles_voices() {
    let mut glass = Glass::new();
    for _ in 0..500 {
        glass.frame();
        let playing = (0..4).filter(|&voice| glass.0.apu.note(voice).is_ok());
        assert_eq!(playing.collect::<Vec<_>>(), [2]);
        assert_eq!(glass.0.apu.recording.level, 0);
    }
}
