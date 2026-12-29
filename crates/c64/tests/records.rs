//! The two records that the video chip keeps for people to look at: what it did
//! on each cycle of a line, and each time it showed a sprite.

mod common;

use std::fs;
use std::path::PathBuf;

use common::stage::*;
use emu6502_c64::{
    LineCycle, Machine, Purpose, SpriteShown, VideoRead, C64, CYCLES_PER_LINE, WIDTH,
};
use emu6502_roms::open_roms;

/// Run to the end of a cycle on a line.
fn run_to(c64: &mut C64, line: u16, cycle: u8) {
    c64.run_frame(|c64| (c64.vic.line, c64.vic.cycle) == (line, cycle));
}

/// What the chip did on a cycle, by its number, which counts from 1.
fn at(c64: &C64, cycle: u8) -> LineCycle {
    c64.vic.line_cycles[cycle as usize - 1]
}

fn read(purpose: Purpose, address: u16, value: u8) -> VideoRead {
    VideoRead {
        purpose,
        address,
        value,
        ..VideoRead::default()
    }
}

fn sprite_read(number: u8, purpose: Purpose, address: u16, value: u8) -> VideoRead {
    VideoRead {
        sprite: Some(number),
        ..read(purpose, address, value)
    }
}

// The cycles of a line

#[test]
fn stopped_at_a_sprite() {
    let mut c64 = c64();
    place(&mut c64, 0, 100, 100);
    c64.bus_write(ON, 1);
    c64.ram[0x3003..0x3006].copy_from_slice(&[0x11, 0x22, 0x33]);
    frames(&mut c64, 2);
    // The second row of it, as its first is fetched on line 100
    run_to(&mut c64, 101, 58);
    let first = sprite_read(0, Purpose::SpritePointer, 0x07F8, 0xC0);
    let second = sprite_read(0, Purpose::SpriteShape, 0x3003, 0x11);
    let expected = LineCycle {
        first,
        second: Some(second),
        asked_to_wait: true,
        waited: true,
    };
    assert_eq!(at(&c64, 58), expected);
    let asked = (50..=58).filter(|&cycle| at(&c64, cycle).asked_to_wait);
    assert_eq!(asked.collect::<Vec<u8>>(), [55, 56, 57, 58]);

    c64.tick();
    let shape = |address, value| sprite_read(0, Purpose::SpriteShape, address, value);
    assert_eq!(at(&c64, 59).first, shape(0x3004, 0x22));
    assert_eq!(at(&c64, 59).second, Some(shape(0x3005, 0x33)));
    c64.tick();
    assert!(!at(&c64, 60).asked_to_wait);
    // It looks up every sprite's shape, on or off, and has no use for some.
    let off = sprite_read(1, Purpose::SpritePointer, 0x07F9, 0xC0);
    assert_eq!(at(&c64, 60).first, off);
    assert_eq!(at(&c64, 60).second, None);
}

#[test]
fn a_line_that_fetches_a_row() {
    let mut c64 = c64();
    c64.ram[0x0400 + 82] = 7;
    c64.ram[0x2000 + 7 * 8] = 0x5A;
    frames(&mut c64, 2);
    run_to(&mut c64, 67, 63);
    let purposes = |cycles: std::ops::RangeInclusive<u8>| {
        let mut all: Vec<Purpose> = cycles.map(|cycle| at(&c64, cycle).first.purpose).collect();
        all.dedup();
        all
    };
    assert_eq!(purposes(11..=15), [Purpose::Refresh]);
    assert_eq!(purposes(16..=55), [Purpose::Dots]);
    assert_eq!(purposes(56..=57), [Purpose::Nothing]);
    // The third character of the third row, then its first line of dots a cycle
    // after that
    let character = read(Purpose::Character, 0x0400 + 82, 7);
    assert_eq!(at(&c64, 17).second, Some(character));
    assert_eq!(
        at(&c64, 18).first,
        read(Purpose::Dots, 0x2000 + 7 * 8, 0x5A)
    );
    let asked = (1..=63).filter(|&cycle| at(&c64, cycle).asked_to_wait);
    assert_eq!(asked.collect::<Vec<u8>>(), (12..=54).collect::<Vec<u8>>());

    // The next line has them already.
    run_to(&mut c64, 68, 63);
    assert!((1..=63).all(|cycle| at(&c64, cycle).second.is_none()));
}

#[test]
fn cycles_not_reached_yet_are_from_the_line_before() {
    let mut c64 = c64();
    frames(&mut c64, 2);
    run_to(&mut c64, 67, 63);
    let before = c64.vic.line_cycles;
    run_to(&mut c64, 68, 20);
    assert_eq!(c64.vic.line_cycles[20..], before[20..]);
    assert_ne!(c64.vic.line_cycles[..20], before[..20]);
}

#[test]
fn a_processor_that_is_writing_carries_on() {
    // INC $4000, which ends with two writes, begun a cycle later each time
    let late = [6, 7, 8, 9].map(|cycle| {
        let mut c64 = c64();
        c64.ram[0x9000..0x9003].copy_from_slice(&[0xEE, 0x00, 0x40]);
        frames(&mut c64, 2);
        run_to(&mut c64, 51, cycle);
        c64.cpu.jump_to(0x9000);
        run_to(&mut c64, 51, 15);
        let asked = |cycle| at(&c64, cycle).asked_to_wait;
        assert!(!asked(11) && (12..=15).all(asked));
        assert!(at(&c64, 15).waited);
        (12..15).filter(|&cycle| !at(&c64, cycle).waited).count()
    });
    assert_eq!(late, [1, 2, 0, 0]);
}

#[test]
fn a_bitmap_in_another_16k_and_the_character_rom() {
    let mut c64 = c64();
    c64.bus_write(0xDD00, 2); // The second 16K
    c64.bus_write(CONTROL_1, 0x3B);
    c64.ram[0x6000 + 80 * 8 + 1] = 0x99;
    frames(&mut c64, 2);
    run_to(&mut c64, 68, 63);
    let dots = read(Purpose::Dots, 0x6000 + 80 * 8 + 1, 0x99);
    assert_eq!(at(&c64, 16).first, dots);

    let mut c64 = C64::new(open_roms());
    c64.wait_for_prompt();
    run_to(&mut c64, 60, 63);
    let shape = at(&c64, 16).first;
    assert_eq!(shape.address & 0xF000, 0x1000);
    assert!(shape.from_character_rom);
    assert!(!at(&c64, 60).first.from_character_rom);
}

fn video_program(name: &str) -> C64 {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/video");
    let program = fs::read(folder.join(name).with_extension("prg")).unwrap();
    let mut c64 = C64::new(open_roms());
    c64.load_program(&program).unwrap();
    c64
}

/// One of VICE's programs checks what the chip leaves on its wires on each
/// cycle, and passes. The record has to say the same.
#[test]
fn the_first_half_is_what_the_chip_leaves_on_its_wires() {
    for name in ["sprites", "bitmap", "forced"] {
        let mut c64 = video_program(name);
        while c64.vic.frame < 60 {
            c64.tick();
            let done = at(&c64, c64.vic.cycle).first;
            assert_eq!(done.value, c64.vic.last_read, "{name}, {done:X?}");
        }
    }
}

/// These two programs change the color of the border as fast as they can, and
/// VICE's pictures show each change. None may be on a cycle that we say the
/// processor waited on.
#[test]
fn the_processor_does_nothing_while_it_waits_in_vices_pictures() {
    for (name, expected) in [("stripes", 0), ("slowed", 100)] {
        let mut c64 = video_program(name);
        let mut waited = vec![[false; CYCLES_PER_LINE as usize]; 312];
        loop {
            let cycle = c64.tick();
            let (line, place) = (c64.vic.line as usize, c64.vic.cycle as usize - 1);
            waited[line][place] = c64.vic.line_cycles[place].waited;
            if cycle.is_write && cycle.address == 0xD7FF {
                break;
            }
        }
        let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/video");
        let picture = common::read(&folder.join(name).with_extension("png"));
        let (mut changes, mut waits) = (0, 0);
        for (row, pixels) in picture.chunks(WIDTH).enumerate() {
            // The cycles that draw the left border, and the right. A change shows
            // from the second pixel of the cycle after it.
            for drawn in (14..=17).chain(58..=61) {
                let x = (drawn - 14) * 8;
                let is_change = pixels[x] != pixels[x + 1];
                let has_waited = waited[row + FIRST_LINE][drawn - 2];
                assert!(!(is_change && has_waited), "{name}, row {row}, {drawn}");
                changes += is_change as u32;
                waits += (has_waited && drawn >= 58) as u32;
            }
        }
        assert!(changes > 100, "{name}: {changes}");
        assert!(waits >= expected, "{name}: {waits}");
    }
}

// The sprites shown

/// Which sprites a list has, with where each was.
fn places(shown: &[SpriteShown]) -> Vec<(u8, u16, u16)> {
    shown.iter().map(|it| (it.number, it.x, it.line)).collect()
}

#[test]
fn a_sprite_shown_twice_is_listed_twice() {
    let mut c64 = c64();
    c64.ram[0x3040..0x3080].fill(0x0F);
    place(&mut c64, 2, 120, 90);
    place(&mut c64, 5, 300, 90);
    c64.bus_write(ON, 0b10_0100);
    c64.bus_write(TALL, 0b10_0000);
    frames(&mut c64, 2);
    run_to(&mut c64, 120, 5);
    // The program has it again, elsewhere, with another shape and color.
    place(&mut c64, 2, 64, 170);
    c64.ram[0x07FA] = 0xC1;
    c64.bus_write(0xD029, 9);
    c64.bus_write(BEHIND, 0b100);
    c64.run_frame(|_| false);
    let shown = &c64.vic.last_sprites_shown;
    assert_eq!(places(shown), [(2, 120, 90), (5, 300, 90), (2, 64, 170)]);
    let [first, other, second] = shown[..] else {
        unreachable!()
    };
    assert_eq!((first.address, second.address), (0x3000, 0x3040));
    assert_eq!((first.shape, second.shape), ([0xFF; 63], [0x0F; 63]));
    assert_eq!((first.colors[0], second.colors[0]), (3, 9));
    assert_eq!((first.behind, second.behind), (false, true));
    assert_eq!((first.lines, other.lines), (21, 42));
    assert!(other.tall && !first.tall);
    assert!(shown.iter().all(|it| it.seen && !it.changed));
}

#[test]
fn the_list_for_the_picture_being_drawn_grows_as_sprites_start() {
    let mut c64 = c64();
    place(&mut c64, 0, 100, 90);
    place(&mut c64, 1, 100, 150);
    c64.bus_write(ON, 0b11);
    frames(&mut c64, 2);
    run_to(&mut c64, 100, 20);
    place(&mut c64, 1, 180, 150);
    assert_eq!(places(&c64.vic.sprites_shown), [(0, 100, 90)]);
    assert_eq!(c64.vic.sprites_shown[0].lines, 10);
    // Below the beam is still the last picture, with sprite 1 where it was.
    let there: Vec<SpriteShown> = c64.vic.sprites_in_picture().copied().collect();
    assert_eq!(places(&there), [(0, 100, 90), (1, 100, 150)]);
    // On the last cycle the picture is whole, and the next one hasn't begun.
    c64.run_frame(|_| false);
    assert!(c64.vic.sprites_shown.is_empty());
    let there: Vec<SpriteShown> = c64.vic.sprites_in_picture().copied().collect();
    assert_eq!(places(&there), [(0, 100, 90), (1, 180, 150)]);
    c64.tick();
    assert_eq!(c64.vic.sprites_in_picture().count(), 2);

    place(&mut c64, 0, 110, 90);
    run_to(&mut c64, 120, 20);
    let there: Vec<SpriteShown> = c64.vic.sprites_in_picture().copied().collect();
    assert_eq!(places(&there), [(0, 110, 90), (1, 180, 150)]);
}

#[test]
fn a_place_chosen_just_after_a_sprite_starts_is_the_one_listed() {
    let mut c64 = c64();
    place(&mut c64, 0, 60, 100);
    c64.bus_write(ON, 1);
    frames(&mut c64, 2);
    // It has started, but its first row isn't drawn until the next line.
    run_to(&mut c64, 100, 60);
    place(&mut c64, 0, 200, 100);
    c64.run_frame(|_| false);
    assert_eq!(color(&c64, 201, 100), 1);
    assert_eq!(places(&c64.vic.last_sprites_shown), [(0, 200, 100)]);
    assert!(!c64.vic.last_sprites_shown[0].changed);
}

#[test]
fn a_change_partway_down_is_noted() {
    let changed = |change: fn(&mut C64)| {
        let mut c64 = c64();
        place(&mut c64, 0, 60, 100);
        c64.bus_write(ON, 1);
        frames(&mut c64, 2);
        run_to(&mut c64, 110, 20);
        change(&mut c64);
        c64.run_frame(|_| false);
        let shown = c64.vic.last_sprites_shown[0];
        assert_eq!((shown.x, shown.colors[0]), (60, 1), "as it began");
        shown.changed
    };
    assert!(changed(|c64| place(c64, 0, 61, 100)));
    assert!(changed(|c64| c64.bus_write(0xD027, 5)));
    assert!(changed(|c64| c64.ram[0x07F8] = 0xC1));
    assert!(!changed(|_| {}));
    // Getting ready to show it again further down changes nothing here.
    assert!(!changed(|c64| place(c64, 0, 60, 180)));
}

#[test]
fn it_began_as_its_first_row_was_drawn() {
    // Its first row is drawn on cycles 27 to 29 of line 101.
    let recolored = |line, cycle| {
        let mut c64 = c64();
        place(&mut c64, 0, 100, 100);
        c64.bus_write(ON, 1);
        frames(&mut c64, 2);
        run_to(&mut c64, line, cycle);
        c64.bus_write(0xD027, 5);
        c64.run_frame(|_| false);
        let shown = c64.vic.last_sprites_shown[0];
        assert_eq!(shown.colors[0], color(&c64, 101, 100), "{line}, {cycle}");
        (shown.colors[0], shown.changed)
    };
    assert_eq!(recolored(101, 20), (5, false));
    assert_eq!(recolored(101, 40), (1, true));
    assert_eq!(recolored(120, 40), (1, true));
    // Only the next one would look different.
    assert_eq!(recolored(121, 40), (1, false));
}

#[test]
fn what_is_left_of_the_last_picture_is_listed_until_the_beam_is_past_it() {
    let mut before = c64();
    place(&mut before, 0, 100, 100);
    before.bus_write(ON, 1);
    frames(&mut before, 2);
    run_to(&mut before, 50, 1);
    let there = |c64: &C64| places(&c64.vic.sprites_in_picture().copied().collect::<Vec<_>>());

    // Switched off, its old rows go one by one. The last is on line 121.
    let mut c64 = before.clone();
    c64.bus_write(ON, 0);
    for line in [100, 101, 110, 120] {
        run_to(&mut c64, line, 60);
        assert_eq!(color(&c64, 110, 120), 1);
        assert_eq!(there(&c64), [(0, 100, 100)], "line {line}");
    }
    run_to(&mut c64, 121, 60);
    assert_eq!(there(&c64), []);

    // Moved away, some of both is there. Moved a little, it is one and the same.
    for (x, expected) in [
        (200, vec![(0, 200, 100), (0, 100, 100)]),
        (110, vec![(0, 110, 100)]),
    ] {
        let mut c64 = before.clone();
        place(&mut c64, 0, x, 100);
        run_to(&mut c64, 110, 60);
        assert_eq!(there(&c64), expected);
        run_to(&mut c64, 121, 60);
        assert_eq!(there(&c64), expected[..1]);
    }
}

#[test]
fn a_bitmaps_colors_are_told_from_characters_as_they_are_read() {
    let mut c64 = c64();
    c64.ram[0x0400 + 82] = 0x5A;
    frames(&mut c64, 2);
    run_to(&mut c64, 67, 10);
    c64.bus_write(CONTROL_1, 0x3B);
    run_to(&mut c64, 67, 40);
    c64.bus_write(CONTROL_1, 0x1B);
    run_to(&mut c64, 67, 63);
    let colors = read(Purpose::BitmapColors, 0x0400 + 82, 0x5A);
    assert_eq!(at(&c64, 17).second, Some(colors));
    assert_eq!(at(&c64, 50).second.unwrap().purpose, Purpose::Character);
}

#[test]
fn sprites_out_of_sight_say_so() {
    let mut c64 = c64();
    place(&mut c64, 0, 400, 100); // Beyond the right edge
    place(&mut c64, 1, 100, 254); // Under the bottom border
    place(&mut c64, 2, 60, 100);
    place(&mut c64, 3, 60, 100); // Covered by sprite 2
    place(&mut c64, 4, 100, 100); // Nothing in it
    c64.ram[0x07FC] = 0xC1;
    c64.bus_write(ON, 0b1_1111);
    frames(&mut c64, 3);
    let seen = |number| {
        let shown = &c64.vic.last_sprites_shown;
        shown.iter().find(|it| it.number == number).unwrap().seen
    };
    assert_eq!(
        [0, 1, 2, 3, 4].map(seen),
        [false, false, true, false, false]
    );
}

#[test]
fn each_time_has_its_own_touches() {
    let mut c64 = c64();
    draw_a_block(&mut c64); // At 40 to 47, on lines 66 to 73
    place(&mut c64, 0, 40, 60);
    place(&mut c64, 6, 200, 150);
    c64.bus_write(ON, 0b0100_0001);
    frames(&mut c64, 2);
    run_to(&mut c64, 100, 5);
    place(&mut c64, 0, 210, 155);
    c64.run_frame(|_| false);
    let shown = &c64.vic.last_sprites_shown;
    let touches: Vec<(u8, u8, bool)> = shown
        .iter()
        .map(|it| (it.number, it.touched_sprites, it.touched_picture))
        .collect();
    assert_eq!(
        touches,
        [(0, 0, true), (6, 0b1, false), (0, 0b0100_0000, false)]
    );
}

#[test]
fn sixteen_from_eight() {
    let mut c64 = c64();
    for number in 0..8 {
        place(&mut c64, number, 40 + number * 30, 60);
    }
    c64.bus_write(ON, 0xFF);
    frames(&mut c64, 2);
    run_to(&mut c64, 100, 1);
    for number in 0..8 {
        c64.bus_write(0xD001 + number * 2, 150);
    }
    c64.run_frame(|_| false);
    let shown = &c64.vic.last_sprites_shown;
    assert_eq!(shown.len(), 16);
    // Every one of them is where the list says, and nowhere else.
    for y in 60..200 {
        for x in 24..343 {
            let here = shown.iter().find(|it| {
                let (left, top) = (it.x as i32, it.line as usize);
                (left..left + 24).contains(&x) && (top..top + 21).contains(&y)
            });
            let expected = here.map_or(BACKGROUND, |it| it.colors[0]);
            assert_eq!(color(&c64, x, y), expected, "{x},{y}");
        }
    }
}
