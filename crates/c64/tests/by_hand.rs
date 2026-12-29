//! Changing sprites by hand, as a debugger does, on any cycle. The chip may show
//! one odd picture, as a program could make it do, but must then carry on as if
//! the change had always been there.

use emu6502_c64::{Machine, C64};

mod common;
use common::stage::*;

/// Three sprites with something odd about each, over some of the picture.
fn stage() -> C64 {
    let mut c64 = c64();
    for number in 0..3 {
        place(&mut c64, number, 100 + number * 30, 100);
    }
    c64.bus_write(ON, 0b111);
    c64.bus_write(TALL, 0b010);
    c64.bus_write(WIDE, 0b100);
    c64.bus_write(MULTICOLOR, 0b100);
    draw_a_block(&mut c64);
    c64
}

/// The lines worth trying: before, at the start of, in and at the end of the sprites.
const LINES: [u16; 5] = [99, 100, 101, 110, 121];
/// The cycles on which the chip decides something about sprites, those beside
/// them, and a few others.
const CYCLES: [u8; 14] = [1, 8, 15, 16, 17, 30, 54, 55, 56, 57, 58, 59, 60, 63];

/// Change something on each of those cycles, and compare with a machine
/// that `settled` was done to.
fn try_everywhere(what: &str, change: impl Fn(&mut C64), settled: impl Fn(&mut C64)) {
    let mut expected = stage();
    settled(&mut expected);
    frames(&mut expected, 3);
    let mut before = stage();
    frames(&mut before, 2);

    for line in LINES {
        for cycle in CYCLES {
            let mut c64 = before.clone();
            c64.run_frame(|c64| (c64.vic.line, c64.vic.cycle) == (line, cycle));
            change(&mut c64);
            frames(&mut c64, 2);
            let at = format!("{what} on line {line}, cycle {cycle}");
            assert!(c64.vic.picture == expected.vic.picture, "picture: {at}");
            let shown = |c64: &C64| -> Vec<_> {
                let list = &c64.vic.last_sprites_shown;
                list.iter()
                    .map(|it| (it.number, it.x, it.line, it.lines))
                    .collect()
            };
            assert_eq!(shown(&c64), shown(&expected), "sprites: {at}");
        }
    }
}

#[test]
fn a_register_can_be_changed_on_any_cycle() {
    for (what, address, value) in [
        ("off", ON, 0),
        ("another on", ON, 0b1111),
        ("all tall", TALL, 0b111),
        ("none tall", TALL, 0),
        ("all wide", WIDE, 0b111),
        ("behind", BEHIND, 0b111),
        ("other colors", MULTICOLOR, 0b011),
        ("moved across", 0xD000, 200),
        ("moved up", 0xD001, 90),
        ("moved down", 0xD001, 111),
        ("moved to the right half", HIGH_PLACES, 0b001),
        ("a new color", 0xD027, 7),
    ] {
        // Through the bus, as a program would, and in the registers themselves.
        try_everywhere(
            what,
            |c64| c64.bus_write(address, value),
            |c64| c64.bus_write(address, value),
        );
        let register = usize::from(address - 0xD000);
        try_everywhere(
            what,
            |c64| c64.vic.registers[register] = value,
            |c64| c64.bus_write(address, value),
        );
    }
}

#[test]
fn what_the_chip_keeps_of_a_sprite_can_be_changed_on_any_cycle() {
    type Change = fn(&mut emu6502_c64::Sprite);
    let changes: [(&str, Change); 8] = [
        ("fetching", |it| it.fetching = !it.fetching),
        ("showing", |it| it.showing = !it.showing),
        ("drawing", |it| it.drawing = !it.drawing),
        ("held", |it| it.held = !it.held),
        ("next_row", |it| it.next_row = !it.next_row),
        ("position", |it| it.position = 255),
        ("row_start", |it| it.row_start = 255),
        ("pixels_left", |it| it.pixels_left = 255),
    ];
    for (what, change) in changes {
        try_everywhere(
            what,
            |c64| c64.vic.sprites.iter_mut().for_each(change),
            |_| (),
        );
    }
}
