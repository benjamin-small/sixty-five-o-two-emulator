//! What sprites cost the processor, what they cover and what they touch.
//! `video.rs` compares whole pictures of them with another emulator's.

use emu6502_c64::{Machine, Roms, C64, WIDTH};

/// The first line of the picture that shows.
const FIRST_LINE: usize = 16;
/// Where the left edge of the picture is, in sprites' own numbers for places.
const LEFT_EDGE: i32 = -8;
/// The color of the background.
const BACKGROUND: u8 = 6;
/// The color of the border.
const BORDER: u8 = 14;

/// Registers of the video chip, as addresses.
const HIGH_PLACES: u16 = 0xD010;
const CONTROL_1: u16 = 0xD011;
const ON: u16 = 0xD015;
const CONTROL_2: u16 = 0xD016;
const TALL: u16 = 0xD017;
const INTERRUPTS: u16 = 0xD019;
const BEHIND: u16 = 0xD01B;
const MULTICOLOR: u16 = 0xD01C;
const WIDE: u16 = 0xD01D;
const TOUCHED_SPRITES: u16 = 0xD01E;
const TOUCHED_PICTURE: u16 = 0xD01F;

/// A C64 with no ROMs whose processor does nothing but read, showing an empty
/// screen. Every sprite is a solid block, in a color one more than its number.
fn c64() -> C64 {
    let mut c64 = C64::new(Roms::default());
    c64.ram[0x8000..0xC000].fill(0xEA); // NOP, and at the end a jump back
    c64.ram[0xBFFD..0xC000].copy_from_slice(&[0x4C, 0x00, 0x80]);
    c64.cpu.jump_to(0x8000);
    c64.cpu.sp = 0xFF;
    for (address, value) in [
        (0xDD02, 3),
        (0xDD00, 3), // The first 16K
        (CONTROL_1, 0x1B),
        (CONTROL_2, 0x08),
        (0xD018, 0x18), // The screen at $0400, and shapes at $2000
        (0xD020, BORDER),
        (0xD021, BACKGROUND),
    ] {
        c64.bus_write(address, value);
    }
    c64.ram[0x3000..0x3040].fill(0xFF);
    for number in 0..8 {
        c64.ram[0x07F8 + number] = (0x3000 / 64) as u8;
        c64.bus_write(0xD027 + number as u16, number as u8 + 1);
    }
    c64
}

/// Put a sprite somewhere. The text area starts at 24, 50.
fn place(c64: &mut C64, number: u16, x: u16, y: u8) {
    c64.bus_write(0xD000 + number * 2, x as u8);
    c64.bus_write(0xD001 + number * 2, y);
    let high = c64.peek(HIGH_PLACES) & !(1 << number) | ((x >> 8) as u8) << number;
    c64.bus_write(HIGH_PLACES, high);
}

fn frames(c64: &mut C64, count: u32) {
    for _ in 0..count {
        c64.run_frame(|_| false);
    }
}

/// The color at a place, counted as sprites' places are. A sprite's first line
/// is drawn one line below the number it was given.
fn color(c64: &C64, x: i32, y: usize) -> u8 {
    c64.vic.picture[(y + 1 - FIRST_LINE) * WIDTH + (x - LEFT_EDGE) as usize]
}

/// How many cycles of a line the processor is held up for.
fn cycles_taken(c64: &mut C64, line: u16) -> usize {
    c64.run_frame(|c64| (c64.vic.line, c64.vic.cycle) == (line, 20));
    (0..63)
        .filter(|_| {
            c64.tick();
            !c64.cpu.rdy
        })
        .count()
}

#[test]
fn each_sprite_takes_time_from_the_processor() {
    let taken = |on: u8, line: u16| {
        let mut c64 = c64();
        for number in 0..8 {
            place(&mut c64, number, 100, 100);
        }
        c64.bus_write(ON, on);
        frames(&mut c64, 2);
        cycles_taken(&mut c64, line)
    };
    // Lines with no characters to fetch
    assert_eq!(taken(0, 110), 0);
    assert_eq!(taken(0b0000_0001, 110), 5);
    assert_eq!(taken(0b1000_0000, 110), 5);
    assert_eq!(taken(0b0000_1111, 110), 11);
    assert_eq!(taken(0b1111_1111, 110), 19);
    // The chip doesn't let go of the bus for one sprite, but it does for two.
    assert_eq!(taken(0b0000_0101, 110), 9);
    assert_eq!(taken(0b0000_1001, 110), 10);
    // Only where they are shown
    assert_eq!(taken(0xFF, 97), 0);
    assert_eq!(taken(0xFF, 121), 0);
}

#[test]
fn a_line_with_every_sprite_and_new_characters_leaves_one_cycle() {
    let mut c64 = c64();
    for number in 0..8 {
        place(&mut c64, number, 100, 100);
    }
    c64.bus_write(ON, 0xFF);
    frames(&mut c64, 2);
    // From the start of the fetch on line 107 until the next would be due
    c64.run_frame(|c64| (c64.vic.line, c64.vic.cycle) == (107, 11));
    let taken = (0..63).filter(|_| {
        c64.tick();
        !c64.cpu.rdy
    });
    assert_eq!(taken.count(), 62);
}

#[test]
fn a_sprite_is_24_dots_by_21_or_twice_that() {
    for (wide, tall) in [(false, false), (true, false), (false, true), (true, true)] {
        let mut c64 = c64();
        place(&mut c64, 2, 60, 100);
        c64.bus_write(ON, 0b100);
        c64.bus_write(WIDE, (wide as u8) << 2);
        c64.bus_write(TALL, (tall as u8) << 2);
        frames(&mut c64, 3);
        let across = if wide { 48 } else { 24 };
        let down = if tall { 42 } else { 21 };
        for y in 95..150 {
            for x in 50..120 {
                let inside = (60..60 + across).contains(&x) && (100..100 + down).contains(&y);
                let expected = if inside { 3 } else { BACKGROUND };
                assert_eq!(color(&c64, x, y), expected, "{x},{y} {wide} {tall}");
            }
        }
    }
}

#[test]
fn a_sprite_can_have_three_colors() {
    let mut c64 = c64();
    c64.ram[0x3000] = 0b00_01_10_11;
    c64.bus_write(0xD025, 9);
    c64.bus_write(0xD026, 10);
    place(&mut c64, 0, 60, 100);
    c64.bus_write(ON, 1);
    c64.bus_write(MULTICOLOR, 1);
    frames(&mut c64, 3);
    let row: Vec<u8> = (60..68).map(|x| color(&c64, x, 100)).collect();
    assert_eq!(row, [BACKGROUND, BACKGROUND, 9, 9, 1, 1, 10, 10]);
    c64.bus_write(MULTICOLOR, 0);
    frames(&mut c64, 2);
    let row: Vec<u8> = (60..68).map(|x| color(&c64, x, 100)).collect();
    assert_eq!(row, [6, 6, 6, 1, 1, 6, 1, 1]);
}

#[test]
fn the_border_covers_sprites_and_an_opened_one_does_not() {
    let mut c64 = c64();
    place(&mut c64, 0, 12, 100); // Half under the left border
    place(&mut c64, 1, 332, 100); // The same on the right, past 255
    place(&mut c64, 2, 100, 240); // And at the bottom
    c64.bus_write(ON, 0b111);
    frames(&mut c64, 3);
    assert_eq!((color(&c64, 23, 100), color(&c64, 24, 100)), (BORDER, 1));
    assert_eq!((color(&c64, 343, 100), color(&c64, 344, 100)), (2, BORDER));
    assert_eq!((color(&c64, 110, 249), color(&c64, 110, 250)), (3, BORDER));

    // Go to 24 rows when it is too late to end them, and too early to end 25.
    c64.run_frame(|c64| c64.vic.line == 249);
    c64.bus_write(CONTROL_1, 0x13);
    c64.run_frame(|_| false);
    assert_eq!(color(&c64, 110, 255), 3);
}

#[test]
fn the_lowest_number_is_in_front() {
    let mut c64 = c64();
    place(&mut c64, 5, 60, 100);
    place(&mut c64, 3, 70, 105);
    c64.bus_write(ON, 0b10_1000);
    frames(&mut c64, 3);
    assert_eq!(color(&c64, 65, 110), 6, "only sprite 5 is here");
    assert_eq!(color(&c64, 75, 110), 4, "both are here");
}

/// Draw a solid character, in white, at the third place on the third row.
fn draw_a_block(c64: &mut C64) {
    c64.ram[0x2008..0x2010].fill(0xFF);
    c64.ram[0x0400 + 82] = 1;
    c64.color_memory[82] = 1;
}

#[test]
fn a_sprite_behind_the_picture_also_hides_the_ones_behind_it() {
    let mut c64 = c64();
    draw_a_block(&mut c64); // At 40 to 47, on lines 66 to 73
    place(&mut c64, 0, 30, 60);
    place(&mut c64, 1, 32, 60);
    c64.bus_write(ON, 0b01);
    frames(&mut c64, 3);
    assert_eq!(color(&c64, 42, 68), 1);
    c64.bus_write(0xD027, 8);
    frames(&mut c64, 2);
    assert_eq!(color(&c64, 42, 68), 8, "in front");

    c64.bus_write(BEHIND, 0b01);
    frames(&mut c64, 2);
    assert_eq!(color(&c64, 42, 68), 1, "behind");
    assert_eq!(color(&c64, 38, 68), 8, "in front of the background");

    c64.bus_write(ON, 0b11);
    frames(&mut c64, 2);
    assert_eq!(color(&c64, 42, 68), 1, "sprite 1 is in front, but not of 0");
    assert_eq!(color(&c64, 54, 63), 2, "and where 0 isn't, it shows");
}

#[test]
fn sprites_can_be_shown_again_further_down() {
    let mut c64 = c64();
    for number in 0..8 {
        place(&mut c64, number, 40 + number * 30, 60);
    }
    c64.bus_write(ON, 0xFF);
    frames(&mut c64, 2);
    c64.run_frame(|c64| c64.vic.line == 100);
    for number in 0..8 {
        c64.bus_write(0xD001 + number * 2, 150);
    }
    c64.run_frame(|_| false);
    for number in 0..8 {
        let x = 45 + number * 30;
        let colors = [60, 80, 81, 149, 150, 170, 171].map(|y| color(&c64, x, y));
        let own = number as u8 + 1;
        assert_eq!(colors, [own, own, 6, 6, own, own, 6], "sprite {number}");
    }
}

#[test]
fn sprites_that_overlap_have_touched() {
    let touched = |c64: &mut C64| {
        frames(c64, 2);
        c64.bus_read(TOUCHED_SPRITES);
        frames(c64, 1);
        c64.peek(TOUCHED_SPRITES)
    };
    let mut c64 = c64();
    place(&mut c64, 1, 60, 100);
    place(&mut c64, 4, 83, 120); // One dot of each
    place(&mut c64, 6, 200, 100);
    c64.bus_write(ON, 0b0101_0010);
    assert_eq!(touched(&mut c64), 0b0001_0010);
    place(&mut c64, 4, 84, 120);
    assert_eq!(touched(&mut c64), 0);

    // Sprite 4 has an empty corner where they meet.
    place(&mut c64, 4, 83, 120);
    c64.ram[0x3040..0x3080].fill(0xFF);
    c64.ram[0x3040] = 0x7F;
    c64.ram[0x07F8 + 4] += 1;
    assert_eq!(touched(&mut c64), 0);

    // The side border hides them, but they still touch. The chip has to draw
    // them for that, even beyond what anyone can see.
    for x in [0, 400] {
        place(&mut c64, 1, x, 100);
        place(&mut c64, 6, x, 110);
        assert_eq!(touched(&mut c64), 0b0100_0010, "at {x}");
    }
}

#[test]
fn a_sprite_touches_what_is_drawn_and_not_the_background() {
    let mut c64 = c64();
    draw_a_block(&mut c64);
    place(&mut c64, 3, 47, 73); // One dot of it
    place(&mut c64, 0, 100, 73);
    c64.bus_write(ON, 0b1001);
    c64.bus_write(BEHIND, 0b1000);
    frames(&mut c64, 2);
    assert_eq!(c64.peek(TOUCHED_PICTURE), 0b1000);
    assert_eq!(c64.peek(TOUCHED_SPRITES), 0);
    place(&mut c64, 3, 48, 73);
    frames(&mut c64, 1);
    c64.bus_read(TOUCHED_PICTURE);
    frames(&mut c64, 1);
    assert_eq!(c64.peek(TOUCHED_PICTURE), 0);
}

#[test]
fn reading_the_record_of_touches_clears_it_and_looking_does_not() {
    let mut c64 = c64();
    place(&mut c64, 0, 60, 100);
    place(&mut c64, 7, 60, 100);
    c64.bus_write(ON, 0x81);
    frames(&mut c64, 2);
    c64.bus_write(ON, 0);
    frames(&mut c64, 1);
    assert_eq!(c64.peek(TOUCHED_SPRITES), 0x81);
    assert_eq!(c64.peek(TOUCHED_SPRITES), 0x81);
    c64.bus_write(TOUCHED_SPRITES, 0);
    assert_eq!(c64.peek(TOUCHED_SPRITES), 0x81, "writing does nothing");
    assert_eq!(c64.bus_read(TOUCHED_SPRITES), 0x81);
    assert_eq!(c64.bus_read(TOUCHED_SPRITES), 0);
}

#[test]
fn the_first_touch_can_interrupt() {
    let mut c64 = c64();
    draw_a_block(&mut c64);
    place(&mut c64, 0, 40, 66);
    place(&mut c64, 1, 40, 80);
    c64.bus_write(ON, 0b11);
    frames(&mut c64, 2);
    assert_eq!(c64.peek(INTERRUPTS) & 0b0110, 0b0110, "of both kinds");
    assert!(!c64.vic.interrupting(), "not allowed yet");

    // Until the record is read, another touch isn't news.
    c64.bus_write(INTERRUPTS, 0x0F);
    frames(&mut c64, 1);
    assert_eq!(c64.peek(INTERRUPTS) & 0b0110, 0);

    c64.bus_read(TOUCHED_PICTURE);
    c64.bus_write(0xD01A, 0b0010);
    c64.run_frame(|c64| c64.vic.interrupting());
    assert_eq!((c64.vic.line, c64.peek(INTERRUPTS) & 0x82), (67, 0x82));
    c64.bus_read(TOUCHED_SPRITES);
    c64.run_frame(|c64| c64.peek(INTERRUPTS) & 0b0100 != 0);
    assert_eq!(c64.vic.line, 81);
}

#[test]
fn a_tall_sprite_can_be_mixed_up_into_a_longer_one() {
    let mut c64 = c64();
    place(&mut c64, 0, 60, 100);
    c64.bus_write(ON, 1);
    c64.bus_write(TALL, 1);
    c64.bus_write(MULTICOLOR, 0);
    let lines = |c64: &C64| (90..250).filter(|&y| color(c64, 65, y) == 1).count();
    frames(&mut c64, 2);
    assert_eq!(lines(&c64), 42);

    // On its first line it has been through 3 bytes, but is to do them again. If
    // it stops being tall just then, 0 and 3 are mixed up into 1. Counting on in
    // threes from there misses the end the first time round, and takes 42 rows
    // more to get to it.
    c64.run_frame(|c64| (c64.vic.line, c64.vic.cycle) == (101, 15));
    c64.bus_write(TALL, 0);
    assert_eq!(c64.vic.sprites[0].position, 1);
    c64.run_frame(|_| false);
    assert_eq!(lines(&c64), 43);
}

#[test]
fn a_sprite_can_get_more_colors_partway() {
    let mut c64 = c64();
    c64.ram[0x3000..0x3003].copy_from_slice(&[0b1010_1010, 0b0101_0101, 0b1111_1111]);
    c64.bus_write(0xD025, 9);
    c64.bus_write(0xD026, 10);
    place(&mut c64, 0, 64, 100);
    c64.bus_write(ON, 1);
    frames(&mut c64, 2);
    // Just before places 64 to 71 are drawn. It shows from the last of them.
    c64.run_frame(|c64| (c64.vic.line, c64.vic.cycle) == (101, 22));
    c64.bus_write(MULTICOLOR, 1);
    c64.run_frame(|_| false);
    let row: Vec<u8> = (64..90).map(|x| color(&c64, x, 100)).collect();
    // One dot at a time until 70. The chip takes the next change for the second
    // of a pair, so that dot lasts, and pairs start after it.
    assert_eq!(row[..8], [1, 6, 1, 6, 1, 6, 1, 1]);
    assert_eq!(
        row[8..],
        [9, 9, 9, 9, 9, 9, 9, 9, 10, 10, 10, 10, 10, 10, 10, 10, 6, 6]
    );
}

#[test]
fn a_tall_sprite_made_normal_by_hand_still_ends() {
    let mut c64 = c64();
    place(&mut c64, 0, 100, 100);
    c64.bus_write(TALL, 1);
    c64.bus_write(ON, 1);
    frames(&mut c64, 2);
    // Partway through showing a row for the first of two times
    c64.run_frame(|c64| c64.vic.line == 110 && !c64.vic.sprites[0].next_row);
    assert!(!c64.vic.sprites[0].next_row);
    c64.poke(TALL, 0);
    c64.run_frame(|c64| c64.vic.line == 130);
    assert!(!c64.vic.sprites[0].fetching, "it has shown all its rows");
}

#[test]
fn a_processor_without_the_bus_gives_a_sprite_nothing() {
    let mut c64 = c64();
    // LDA $D012, forever
    c64.ram[0x8000..0x8006].copy_from_slice(&[0xAD, 0x12, 0xD0, 0x4C, 0x00, 0x80]);
    c64.cpu.jump_to(0x8000);
    // The chip keeps the bus from the first sprite to the third, and has no use
    // for its time for the second.
    for number in [0, 2] {
        place(&mut c64, number, 100, 100);
    }
    c64.bus_write(ON, 0b101);
    frames(&mut c64, 2);
    for line in 101..=119 {
        c64.run_frame(|c64| (c64.vic.line, c64.vic.cycle) == (line, 62));
        let [first, _, third] = c64.vic.sprites[1].fetched;
        assert_eq!((first, third), (0xFF, 0xFF), "line {line}");
    }
}

#[test]
fn being_fetched_doesnt_hold_up_a_sprites_next_use() {
    let mut c64 = c64();
    // Its last dot is drawn just before the chip would fetch it again.
    place(&mut c64, 1, 345, 100);
    c64.bus_write(ON, 0b10);
    frames(&mut c64, 2);
    c64.run_frame(|c64| c64.vic.line == 130);
    place(&mut c64, 1, 360, 150);
    // The beam gets to it after it starts, and before its first row is fetched.
    c64.run_frame(|c64| (c64.vic.line, c64.vic.cycle) == (150, 60));
    assert!(c64.vic.sprites[1].drawing);
}
