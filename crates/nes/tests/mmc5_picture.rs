//! What the MMC5 draws by itself: colors and shapes for each tile, and a second picture beside the
//! first. Every dot is worked out here from what is published, and compared.

use emu6502_nes::cartridge::{Board, Cartridge, Mirroring, Mmc5};
use emu6502_nes::machine::Machine;
use emu6502_nes::Nes;

const KB: usize = 0x400;
/// Tiles whose first read comes before the chip has noticed that a picture begins.
const TOO_EARLY: usize = 2;

/// Numbers in no order, but the same each time.
fn scattered(seed: u32) -> impl Iterator<Item = u8> {
    core::iter::successors(Some(seed), |it| {
        Some(it.wrapping_mul(1_664_525).wrapping_add(1_013_904_223))
    })
    .map(|it| (it >> 24) as u8)
}

/// An NES that goes round in a circle and draws, with scattered bytes for its shapes, its screen and
/// the chip's own memory. The number of each color is its place in the palette.
fn drawing(orders: &[(u16, u8)]) -> Nes {
    let mut program = vec![0xEA; 32 * KB];
    program[24 * KB..][..3].copy_from_slice(&[0x4C, 0x00, 0xE0]);
    program[32 * KB - 6..].copy_from_slice(&[0x00, 0xE0, 0x00, 0xE0, 0x00, 0xE0]);
    let shapes = scattered(1).take(1024 * KB).collect();
    let board = Board::new(5).unwrap();
    let mut nes = Nes::new(Cartridge::new(board, program, shapes, Mirroring::Vertical));
    nes.run_frame(|_| false);
    nes.run_frame(|_| false);
    nes.ppu.palette = core::array::from_fn(|index| index as u8);
    nes.ppu.sprites.fill(0xFF);
    for (byte, scattered) in nes.ppu.screens.iter_mut().zip(scattered(2)) {
        *byte = scattered;
    }
    for (byte, scattered) in nes.cartridge.extra_screens.iter_mut().zip(scattered(3)) {
        *byte = scattered;
    }
    nes.bus_write(0x5105, 0x44);
    for &(address, value) in orders {
        nes.bus_write(address, value);
    }
    scroll(&mut nes, 0, 0);
    nes.bus_write(0x2001, 0x1E);
    nes.run_frame(|_| false);
    nes.run_frame(|_| false);
    nes
}

fn scroll(nes: &mut Nes, x: u8, y: u8) {
    nes.bus_read(0x2002);
    nes.bus_write(0x2005, x);
    nes.bus_write(0x2005, y);
}

fn chip(nes: &Nes) -> &Mmc5 {
    match &nes.cartridge.board {
        Board::Mmc5(chip) => chip,
        other => panic!("{}", other.name()),
    }
}

/// The colors that a byte below the tiles gives one of them.
fn colors(byte: u8, column: usize, row: usize) -> u8 {
    byte >> ((row & 2) << 1 | column & 2) & 3
}

/// One dot of a tile: its place in the palette.
fn dot(shapes: &[u8], at: usize, across: usize, colors: u8) -> u8 {
    let bit = |plane: usize| shapes[at + plane * 8] >> (7 - across) & 1;
    match bit(1) << 1 | bit(0) {
        0 => 0,
        color => colors << 2 | color,
    }
}

/// What the whole picture should be, by what the registers say.
fn expected(nes: &Nes, scrolled: (usize, usize)) -> Vec<u8> {
    let (chip, shapes) = (chip(nes), &nes.cartridge.chr_rom);
    let own = &nes.cartridge.extra_screens;
    let mut picture = Vec::new();
    for line in 0..240 {
        for x in 0..256 {
            // Tiles are numbered in the order that they are read.
            let (column, across) = ((x + scrolled.0 % 8) / 8, (x + scrolled.0) % 8);
            let edge = usize::from(chip.split & 0x1F);
            let is_split = chip.split & 0x80 != 0
                && chip.extra_mode < 2
                && (column < edge) != (chip.split & 0x40 != 0)
                && (line > 0 || column > TOO_EARLY);
            if is_split {
                let from = usize::from(chip.split_scroll);
                let y = match from + line {
                    y if from < 240 => y % 240,
                    // It starts below the last tile, and goes on from the top after 16 lines.
                    y => y % 256,
                };
                let (column, row) = (column % 32, y / 8);
                // Which of a tile's eight lines this is, only the video chip says.
                let within = (scrolled.1 + line) % 8;
                let tile = usize::from(own[row * 32 + column]);
                let at = usize::from(chip.split_bank) * 4 * KB + tile * 16 + within;
                let colors = colors(own[0x3C0 + row / 4 * 8 + column / 4], column, row);
                picture.push(dot(shapes, at, across, colors));
                continue;
            }
            let (across_both, y) = (scrolled.0 + x, (scrolled.1 + line) % 240);
            let screen = across_both / 256 % 2;
            let (column_there, row) = (across_both / 8 % 32, y / 8);
            let place = row * 32 + column_there;
            let is_filled = chip.screens == 0xFF;
            let tile = match is_filled {
                true => chip.fill_tile,
                false => nes.ppu.screens[screen * KB + place],
            };
            let within = usize::from(tile) * 16 + y % 8;
            if chip.extra_mode == 1 && (line > 0 || column >= TOO_EARLY) {
                let bank = usize::from(chip.high_bits) << 6 | usize::from(own[place] & 0x3F);
                let at = bank * 4 * KB + within;
                picture.push(dot(shapes, at, across, own[place] >> 6));
            } else {
                let below = screen * KB + 0x3C0 + row / 4 * 8 + column_there / 4;
                let colors = match is_filled {
                    true => chip.fill_colors,
                    false => colors(nes.ppu.screens[below], column_there, row),
                };
                // The first eight banks of 1 KB, in order.
                picture.push(dot(shapes, within, across, colors));
            }
        }
    }
    picture
}

fn compare(nes: &Nes, scrolled: (usize, usize), about: &str) {
    compare_with(nes, &expected(nes, scrolled), about);
}

fn compare_with(nes: &Nes, expected: &[u8], about: &str) {
    let wrong = (0..expected.len()).filter(|&at| nes.ppu.picture[at] != expected[at]);
    let places: Vec<_> = wrong.map(|at| (at % 256, at / 256)).collect();
    let first = &places[..places.len().min(5)];
    assert!(
        first.is_empty(),
        "{about}: {} are wrong, {first:?}",
        places.len()
    );
}

#[test]
fn the_rules_here_are_right_for_an_ordinary_picture() {
    compare(&drawing(&[(0x5104, 0)]), (0, 0), "nothing special");
}

#[test]
fn each_tile_has_its_own_colors_and_shapes() {
    for high in 0..4 {
        let nes = drawing(&[(0x5104, 1), (0x5130, high)]);
        compare(&nes, (0, 0), &format!("high bits {high}"));
    }
    // How large the usual pieces of shapes are doesn't matter.
    for size in 0..4 {
        let mut nes = drawing(&[(0x5104, 1), (0x5101, size)]);
        for register in 0x5120..=0x512B {
            nes.bus_write(register, 0);
        }
        let first = nes.ppu.picture.clone();
        nes.run_frame(|_| false);
        nes.run_frame(|_| false);
        // All but the two tiles that are too early.
        assert!(nes.ppu.picture[256..] == first[256..], "size {size}");
    }
}

/// The chip looks at where a tile is on the screen, and not at where that is in the picture.
#[test]
fn colors_and_shapes_move_with_their_tiles() {
    for (x, y) in [(3, 0), (8, 8), (77, 131), (255, 239)] {
        let mut nes = drawing(&[(0x5104, 1)]);
        scroll(&mut nes, x, y);
        nes.run_frame(|_| false);
        scroll(&mut nes, x, y);
        nes.run_frame(|_| false);
        compare(&nes, (x.into(), y.into()), &format!("{x}, {y}"));
    }
}

#[test]
fn a_filled_screen_has_them_too() {
    let orders = [(0x5104, 1), (0x5105, 0xFF), (0x5106, 37), (0x5107, 2)];
    compare(&drawing(&orders), (0, 0), "filled");
}

/// A program can change what a tile looks like between two lines.
#[test]
fn the_high_bits_work_at_once() {
    let mut nes = drawing(&[(0x5104, 1)]);
    let first = expected(&nes, (0, 0));
    nes.run_until(40_000, |nes| nes.ppu.line == 100 && nes.ppu.dot < 3);
    nes.bus_write(0x5130, 2);
    nes.run_until(40_000, |nes| nes.ppu.line == 241);
    let then = expected(&nes, (0, 0));
    assert!(nes.ppu.picture[256..100 * 256] == first[256..100 * 256]);
    assert!(nes.ppu.picture[101 * 256..] == then[101 * 256..]);
}

#[test]
fn sprites_stay_as_they_are() {
    let mut nes = drawing(&[(0x5104, 1), (0x5200, 0xC0), (0x5202, 3)]);
    for extra_mode in [0, 1] {
        nes.bus_write(0x5104, extra_mode);
        // Shape 9 of bank 500 is solid, for small sprites.
        nes.bus_write(0x5130, 1);
        nes.bus_write(0x5120, 0xF4);
        nes.bus_write(0x5130, 0);
        let shapes = std::sync::Arc::make_mut(&mut nes.cartridge.chr_rom);
        shapes[500 * KB + 9 * 16..][..16].fill(0xFF);
        nes.ppu.sprites[..4].copy_from_slice(&[59, 9, 1, 100]);
        nes.run_frame(|_| false);
        nes.run_frame(|_| false);
        for line in 60..68 {
            let dots = &nes.ppu.picture[line * 256 + 100..][..8];
            assert_eq!(dots, [0x17; 8], "line {line}, use {extra_mode}");
        }
    }
}

/// Every column on both sides, and every line that it can be moved to.
#[test]
fn part_of_the_picture_can_be_another() {
    let mut nes = drawing(&[(0x5202, 0x5A)]);
    for scroll in 0..=255_u8 {
        // All 64 pairs of a side and a column, four times.
        let side_and_column = (scroll & 0x1F) | (scroll & 0x20) << 1;
        nes.bus_write(0x5200, 0x80 | side_and_column);
        nes.bus_write(0x5201, scroll);
        nes.bus_write(0x5202, scroll.wrapping_mul(7));
        nes.bus_write(0x5104, scroll >> 6 & 1);
        nes.run_frame(|_| false);
        compare(&nes, (0, 0), &format!("{side_and_column:02X}, {scroll}"));
    }
}

#[test]
fn it_can_not_be_moved_sideways() {
    let mut nes = drawing(&[(0x5104, 1), (0x5200, 0xCA), (0x5201, 100)]);
    for side in [0x80, 0xC0] {
        nes.bus_write(0x5200, side | 10);
        scroll(&mut nes, 21, 50);
        nes.run_frame(|_| false);
        scroll(&mut nes, 21, 50);
        nes.run_frame(|_| false);
        // The console still moves everything by part of a tile.
        compare(&nes, (21, 50), &format!("side {side:02X}"));
    }
}

#[test]
fn there_is_no_split_while_its_memory_is_for_data() {
    for (split, use_for) in [(0x8A, 2), (0x8A, 3), (0x0A, 0), (0x4A, 1)] {
        let nes = drawing(&[(0x5200, split), (0x5202, 9), (0x5104, use_for)]);
        compare(&nes, (0, 0), &format!("{split:02X}, use {use_for}"));
        assert_eq!(chip(&nes).split_tile, None);
    }
}

/// If a program switches the picture on where the chip doesn't hear it, the chip leaves it alone.
#[test]
fn a_picture_it_was_not_told_about_stays_as_it_is() {
    for (split, use_for) in [(0, 1), (0x90, 0)] {
        let mut nes = drawing(&[(0x5200, split), (0x5104, use_for)]);
        nes.bus_write(0x2001, 0);
        nes.bus_write(0x2009, 0x1E);
        nes.run_frame(|_| false);
        nes.run_frame(|_| false);
        assert!(chip(&nes).line > 0, "it counts all the same");
        let mut plain = nes.clone();
        plain.bus_write(0x5200, 0);
        plain.bus_write(0x5104, 0);
        compare_with(&nes, &expected(&plain, (0, 0)), &format!("{split:02X}"));
    }
}

/// It counts its own lines from there, and starts again with each picture.
#[test]
fn a_new_place_waits_for_the_next_picture() {
    let mut nes = drawing(&[(0x5104, 0), (0x5200, 0x90), (0x5201, 30)]);
    let first = expected(&nes, (0, 0));
    nes.run_until(40_000, |nes| nes.ppu.line == 100 && nes.ppu.dot < 3);
    assert_eq!(
        chip(&nes).split_line,
        129,
        "until it has heard that line 100 begins"
    );
    nes.bus_write(0x5201, 200);
    nes.run_until(40_000, |nes| nes.ppu.line == 241);
    assert!(nes.ppu.picture[..] == first[..]);
    nes.run_frame(|_| false);
    compare(&nes, (0, 0), "the next picture");
}

/// Apps can draw what is on the screens without the chip noticing, whatever it does for the video
/// chip.
#[test]
fn looking_shows_what_is_in_memory() {
    let mut nes = drawing(&[(0x5104, 1), (0x5200, 0x90)]);
    nes.run_until(40_000, |nes| nes.ppu.line == 100 && nes.ppu.dot > 20);
    let before = nes.cartridge.clone();
    for address in 0..KB as u16 {
        let seen = nes.ppu.peek_memory(&nes.cartridge, 0x2000 + address);
        assert_eq!(seen, nes.ppu.screens[usize::from(address)]);
    }
    assert!(nes.cartridge == before);
}
