//! What the entries about the NES's chips say, tried on the chips.

mod common;

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use common::{check, registers, scatter, Chip};
use emu6502_facts::Facts;
use emu6502_nes::cartridge::{Board, Cartridge, Mirroring};
use emu6502_nes::machine::Machine;
use emu6502_nes::{Buttons, Nes};

const VIDEO: &str = "Video chip";
const SOUND: &str = "Sound, sprites and controllers";

/// What each chip's area is called, and where it is.
const CHIPS: [(&str, u16, u16); 2] = [(VIDEO, 0x2000, 0x3FFF), (SOUND, 0x4000, 0x401F)];

/// Bits that are in a table and do nothing here, and why.
const QUIET: [(&str, u8, &str); 4] = [
    ("nes/2002", 0xE0, "they can only be read"),
    ("nes/4015", 0xC0, "they can only be read"),
    ("nes/4017", 0x01, "it can only be read"),
    ("mmc5/line-state", 0x40, "it can only be read"),
];

fn chip(area: &str) -> Chip<'_> {
    Chip {
        computer: "nes",
        area,
        quiet: &QUIET,
    }
}

fn waiting() -> Nes {
    waiting_with(Mirroring::Vertical)
}

/// An NES whose processor goes round in a circle, between two pictures.
fn waiting_with(mirroring: Mirroring) -> Nes {
    let mut program = vec![0; 0x8000];
    scatter(&mut program);
    program[..3].copy_from_slice(&[0x4C, 0x00, 0x80]); // JMP $8000
    program[0x7000] = 0x40; // RTI
    program[0x7FFA..].copy_from_slice(&[0x00, 0xF0, 0x00, 0x80, 0x00, 0xF0]);
    let mut shapes = vec![0; 0x2000];
    scatter(&mut shapes);
    let mut nes = Nes::new(Cartridge::new(Board::Nrom, program, shapes, mirroring));
    scatter(&mut nes.ram);
    nes.run_cycles(60_000);
    to_line(&mut nes, 242);
    assert!(nes.ppu.ready);
    nes
}

fn to_line(nes: &mut Nes, line: u16) {
    nes.run_until(100_000, |nes| nes.ppu.line == line && nes.ppu.dot < 6);
    assert_eq!(nes.ppu.line, line);
}

fn tell(nes: &mut Nes, orders: &[(u16, u8)]) {
    for &(address, value) in orders {
        nes.bus_write(address, value);
    }
}

/// Point the video chip at a byte of its own memory.
fn aim(nes: &mut Nes, address: u16) {
    let [low, high] = address.to_le_bytes();
    nes.bus_read(0x2002);
    tell(nes, &[(0x2006, high), (0x2006, low)]);
}

#[test]
fn every_register_of_the_nes_chips_has_an_entry_of_its_own() {
    let facts = Facts::ours();
    let nes = waiting();
    let mut missing = Vec::new();
    for (area, first, last) in CHIPS {
        for address in first..=last {
            assert_eq!(nes.region_at(address).unwrap().name, area);
            let entry = facts.part("nes", area, address);
            let is_register = nes.register_at(address).is_some();
            // Those with nothing behind them have one too, and it has no bits.
            if entry.is_none_or(|it| it.bits.is_empty() == is_register) {
                missing.push(format!("{address:04X}"));
            }
        }
    }
    assert!(missing.is_empty(), "nothing about {}", missing.join(", "));
}

#[test]
fn each_place_of_an_nes_chip_is_one_register() {
    let facts = Facts::ours();
    let mut nes = waiting();
    for (area, ..) in CHIPS {
        for (entry, place) in registers(&facts, "nes", area) {
            tell(&mut nes, &[(place.first, 0x55)]);
            let held = nes.register_at(place.first);
            for address in (place.first..=place.last).filter(|&it| place.contains(it)) {
                let here = nes.register_at(address);
                assert_eq!(here, held, "{}: {address:04X}", entry.id);
            }
        }
    }
}

/// A picture full of dots with all sprites on it, before the first half of a pair and after it.
fn pictures() -> Vec<Nes> {
    let picture = |mirroring: Mirroring, control: u8, mask: u8, is_second: bool| {
        let mut nes = waiting_with(mirroring);
        scatter(&mut nes.ppu.screens[..]);
        scatter(&mut nes.ppu.palette);
        for color in &mut nes.ppu.palette {
            *color &= 0x3F;
        }
        scatter(&mut nes.ppu.sprites);
        // Some are at the left, in front of the background.
        for sprite in nes.ppu.sprites.chunks_mut(4).take(4) {
            sprite[2] &= !0x20;
            sprite[3] = 2;
        }
        tell(&mut nes, &[(0x2000, control), (0x2001, mask)]);
        aim(&mut nes, 0x2123);
        nes.ppu.second_write = is_second;
        nes
    };
    vec![
        picture(Mirroring::Horizontal, 0x00, 0x1E, false),
        picture(Mirroring::Vertical, 0x90, 0x1E, true),
        picture(Mirroring::Vertical, 0x08, 0x00, false),
    ]
}

#[test]
fn the_bits_of_the_video_chip_do_something_and_no_other_does() {
    check(
        &chip(VIDEO),
        &pictures(),
        &[0x00, 0x1E, 0x55],
        |mut nes, address| {
            let mut hash = DefaultHasher::new();
            if matches!(address, 0x2005 | 0x2006) && nes.ppu.second_write {
                // The other half of the pair.
                tell(&mut nes, &[(address, 0x20)]);
            }
            nes.cpu.nmi.hash(&mut hash);
            // Both go on to the next byte by themselves.
            tell(
                &mut nes,
                &[
                    (0x2004, 0x5A),
                    (0x2007, 0x5A),
                    (0x2007, 0xA5),
                    (0x2007, 0x11),
                ],
            );
            nes.ppu.sprites.hash(&mut hash);
            nes.ppu.screens.hash(&mut hash);
            nes.ppu.palette.hash(&mut hash);
            let mut interrupts = 0;
            for _ in 0..2 {
                nes.run_frame(|nes| {
                    interrupts += u32::from(nes.cpu.nmi);
                    false
                });
                nes.run_cycles(200);
                interrupts += u32::from(nes.cpu.nmi);
            }
            interrupts.hash(&mut hash);
            nes.ppu.picture.hash(&mut hash);
            nes.ppu.tints.hash(&mut hash);
            hash.finish()
        },
    );
}

/// All five voices, with short notes that fade and with notes that stay.
fn sounds() -> Vec<Nes> {
    let playing = |first: u8| {
        let mut nes = waiting();
        nes.controller1.buttons = Buttons {
            a: true,
            start: true,
            ..Buttons::default()
        };
        tell(&mut nes, &[(0x4016, 1), (0x4016, 0), (0x4015, 0x0F)]);
        for (voice, pitch) in [(0x4000, 0x57), (0x4004, 0x91), (0x4008, 0xA3)] {
            tell(
                &mut nes,
                &[(voice, first), (voice + 2, pitch), (voice + 3, 0x01)],
            );
        }
        tell(
            &mut nes,
            &[
                (0x400C, first),
                (0x400E, 0x03),
                (0x400F, 0x00),
                (0x4010, 0x0F),
                (0x4012, 0x05),
                (0x4013, 0x01),
                (0x4015, 0x1F),
            ],
        );
        nes.run_cycles(500);
        nes
    };
    vec![playing(0x04), playing(0xBF)]
}

#[test]
fn the_bits_of_the_sound_chip_and_what_is_with_it_do_something_and_no_other_does() {
    let values = [0x00, 0x81, 0x0F, 0x3F];
    check(&chip(SOUND), &sounds(), &values, |mut nes, address| {
        let mut hash = DefaultHasher::new();
        if address != 0x4015 {
            // The recording starts over.
            tell(&mut nes, &[(0x4015, 0x0F), (0x4015, 0x1F)]);
        }
        (nes.apu.recording.left, nes.apu.recording.address).hash(&mut hash);
        for start in [0x4003, 0x4007, 0x400B, 0x400F] {
            if address != start {
                tell(&mut nes, &[(start, 0x01)]);
            }
        }
        if address == 0x4016 {
            nes.controller1.buttons.a = false;
        }
        for controller in [0x4016, 0x4017] {
            for _ in 0..4 {
                nes.tick();
                nes.tick();
                (nes.bus_read(controller) & 1).hash(&mut hash);
            }
        }
        for _ in 0..1200 {
            nes.run_cycles(199);
            nes.apu.levels().hash(&mut hash);
            (nes.peek(0x4015) & 0xDF, nes.cpu.irq).hash(&mut hash);
        }
        nes.ppu.sprites.hash(&mut hash);
        hash.finish()
    });
}

// What the tables can't show.

/// How many cycles go by until something is so.
fn cycles_until(nes: &mut Nes, is_so: impl Fn(&Nes) -> bool) -> u64 {
    let start = nes.cpu.cycles;
    nes.run_until(10_000_000, is_so);
    nes.cpu.cycles - start
}

/// An NES with one voice switched on, and nothing playing.
fn quiet() -> Nes {
    let mut nes = waiting();
    tell(&mut nes, &[(0x4017, 0x40), (0x4015, 0x0F)]);
    nes.run_cycles(10);
    nes
}

#[test]
fn the_pause_is_20_lines_or_2270_cycles() {
    let mut nes = waiting();
    let is_pausing = |nes: &Nes| nes.ppu.vblank;
    cycles_until(&mut nes, |nes| !is_pausing(nes));
    cycles_until(&mut nes, is_pausing);
    assert_eq!(nes.ppu.line, 241);
    let cycles = cycles_until(&mut nes, |nes| !is_pausing(nes));
    assert!((2272..=2274).contains(&cycles), "{cycles}");
}

/// The colors on one line of the picture.
fn line_of(nes: &Nes, line: usize) -> Vec<u8> {
    let screen = nes.screen().unwrap();
    screen
        .pixels
        .chunks(screen.width)
        .nth(line)
        .unwrap()
        .to_vec()
}

/// A screen of nothing but sprites, all out of sight, whose shapes are full of color 1.
fn only_sprites() -> Nes {
    let mut nes = waiting();
    nes.ppu.sprites.fill(0xF0);
    nes.ppu.palette.fill(0x0F);
    nes.ppu.palette[0x11] = 0x30;
    let cartridge = &mut nes.cartridge;
    let shapes = std::sync::Arc::make_mut(&mut cartridge.chr_rom);
    for (at, byte) in shapes.iter_mut().enumerate() {
        *byte = if at & 8 == 0 { 0xFF } else { 0x00 };
    }
    tell(&mut nes, &[(0x2000, 0), (0x2001, 0x14)]);
    nes
}

#[test]
fn a_line_has_room_for_eight_sprites_and_the_byte_is_the_line_above() {
    let mut nes = only_sprites();
    nes.run_frame(|_| false);
    nes.run_frame(|_| false);
    assert!(line_of(&nes, 239).iter().all(|&color| color == 0x0F));
    to_line(&mut nes, 242);
    for (number, sprite) in nes.ppu.sprites.chunks_mut(4).take(10).enumerate() {
        sprite.copy_from_slice(&[99, 0, 0, number as u8 * 16]);
    }
    nes.run_frame(|_| false);
    nes.run_frame(|_| false);
    let dots = |line| line_of(&nes, line).iter().filter(|&&it| it == 0x30).count();
    assert_eq!((dots(99), dots(100), dots(107), dots(108)), (0, 64, 64, 0));
}

#[test]
fn reading_2002_clears_the_pause_and_the_pair() {
    let mut nes = waiting();
    assert!(nes.ppu.vblank);
    nes.bus_write(0x2005, 8);
    assert!(nes.ppu.second_write);
    assert_eq!(nes.bus_read(0x2002) & 0x80, 0x80);
    assert_eq!(nes.bus_read(0x2002) & 0x80, 0);
    assert!(!nes.ppu.second_write);
}

#[test]
fn reading_2002_just_before_the_pause_loses_it() {
    for (is_read, is_lost) in [(false, false), (true, true)] {
        let mut nes = waiting();
        nes.bus_write(0x2000, 0x80);
        (nes.ppu.vblank, nes.ppu.line, nes.ppu.dot) = (false, 241, 0);
        if is_read {
            assert_eq!(nes.bus_read(0x2002) & 0x80, 0);
        }
        nes.run_cycles(20);
        assert_eq!((nes.ppu.vblank, nes.cpu.nmi), (!is_lost, !is_lost));
    }
}

#[test]
fn reading_2007_is_one_late_but_for_colors() {
    let mut nes = waiting();
    aim(&mut nes, 0x2100);
    tell(&mut nes, &[(0x2007, 0x11), (0x2007, 0x22)]);
    aim(&mut nes, 0x2100);
    let read = |nes: &mut Nes| {
        nes.run_cycles(4);
        nes.bus_read(0x2007)
    };
    read(&mut nes);
    assert_eq!((read(&mut nes), read(&mut nes)), (0x11, 0x22));
    nes.ppu.palette[1] = 0x2A;
    aim(&mut nes, 0x3F01);
    assert_eq!(read(&mut nes) & 0x3F, 0x2A);
    // Down by one shape.
    nes.bus_write(0x2000, 0x04);
    aim(&mut nes, 0x2100);
    nes.bus_write(0x2007, 0);
    assert_eq!(nes.ppu.address, 0x2120);
}

#[test]
fn scrolling_across_counts_from_the_next_line_and_down_from_the_next_picture() {
    let mut nes = waiting();
    scatter(&mut nes.ppu.screens[..]);
    tell(&mut nes, &[(0x2001, 0x0A), (0x2005, 0), (0x2005, 0)]);
    for (number, color) in (0..).zip(&mut nes.ppu.palette) {
        *color = number;
    }
    nes.run_frame(|_| false);
    let picture = |mut nes: Nes, orders: &[(u16, u8)]| {
        to_line(&mut nes, 100);
        nes.bus_read(0x2002);
        tell(&mut nes, orders);
        nes.run_frame(|_| false);
        nes
    };
    let still = picture(nes.clone(), &[(0x2005, 0), (0x2005, 0)]);
    let across = picture(nes.clone(), &[(0x2005, 24), (0x2005, 0)]);
    let down = picture(nes.clone(), &[(0x2005, 0), (0x2005, 16)]);
    assert_eq!(line_of(&across, 99), line_of(&still, 99));
    assert_eq!(line_of(&across, 120)[..200], line_of(&still, 120)[24..224]);
    assert_eq!(line_of(&down, 120), line_of(&still, 120));
    let mut next = down;
    next.run_frame(|_| false);
    assert_eq!(line_of(&next, 120), line_of(&still, 136));
}

#[test]
fn copying_sprites_takes_513_cycles_or_514() {
    for wait in 0..2 {
        // STA $4014, from page 2, and then NOPs.
        let mut nes = waiting();
        nes.run_cycles(wait);
        nes.cpu.jump_to(0x0300);
        nes.ram[0x300..0x304].copy_from_slice(&[0x8D, 0x14, 0x40, 0xEA]);
        nes.cpu.a = 2;
        nes.step_instruction();
        let start = nes.cpu.cycles;
        nes.step_instruction();
        let waited = nes.cpu.cycles - start - 2;
        assert!(matches!(waited, 513 | 514), "{waited}");
        assert_eq!(nes.ppu.sprites[0x40], nes.ram[0x240]);
    }
}

#[test]
fn notes_have_the_pitch_that_their_number_says() {
    let mut nes = quiet();
    tell(
        &mut nes,
        &[
            (0x4000, 0xBF),
            (0x4001, 0x08),
            (0x4002, 253),
            (0x4003, 0),
            (0x4008, 0xFF),
            (0x400A, 253),
            (0x400B, 0),
        ],
    );
    nes.run_cycles(20_000);
    let hertz = |nes: &Nes, voice| nes.apu.note(voice).unwrap().hertz.unwrap();
    assert!((hertz(&nes, 0) - 440.0).abs() < 1.0);
    assert!((hertz(&nes, 2) - 220.0).abs() < 1.0);
    tell(&mut nes, &[(0x4002, 8)]);
    assert!(nes.apu.note(0).is_ok());
    tell(&mut nes, &[(0x4002, 7)]);
    assert!(nes.apu.note(0).is_err());
    // A low note, with a slide that is off but would lead too far.
    tell(&mut nes, &[(0x4002, 0), (0x4003, 5)]);
    nes.run_cycles(10);
    assert!(nes.apu.note(0).is_ok());
    tell(&mut nes, &[(0x4001, 0)]);
    assert!(nes.apu.note(0).is_err());
}

const SECOND: u64 = emu6502_nes::CYCLES_PER_SECOND;

#[test]
fn notes_fade_and_end_when_the_entries_say() {
    for (control, seconds) in [(0x20, 1.0 / 16.0), (0x2F, 1.0)] {
        let mut nes = quiet();
        tell(&mut nes, &[(0x400C, control), (0x400F, 0)]);
        cycles_until(&mut nes, |nes| nes.apu.voices[3].volume() == 15);
        let cycles = cycles_until(&mut nes, |nes| nes.apu.voices[3].volume() == 0);
        let took = cycles as f64 / SECOND as f64;
        assert!((took / seconds - 1.0).abs() < 0.05, "{took}");
    }
    let mut lengths = Vec::new();
    for index in 0..32 {
        let mut nes = quiet();
        tell(&mut nes, &[(0x4000, 0x1F), (0x4003, index << 3)]);
        nes.run_cycles(2);
        lengths.push(nes.apu.voices[0].length);
    }
    assert_eq!((lengths[0], lengths[1]), (10, 254));
    assert_eq!(
        (lengths.iter().min(), lengths.iter().max()),
        (Some(&2), Some(&254))
    );
    // A step is a 120th of a second.
    let mut nes = quiet();
    tell(&mut nes, &[(0x4000, 0x1F), (0x4003, 0x08)]);
    nes.run_cycles(2);
    let cycles = cycles_until(&mut nes, |nes| nes.apu.voices[0].length == 0);
    assert!((cycles as f64 / SECOND as f64 - 254.0 / 120.0).abs() < 0.02);
}

#[test]
fn a_triangle_is_silenced_with_80() {
    let mut nes = quiet();
    tell(&mut nes, &[(0x4008, 0xFF), (0x400A, 253), (0x400B, 0)]);
    nes.run_cycles(20_000);
    assert!(nes.apu.note(2).is_ok());
    tell(&mut nes, &[(0x4008, 0x80)]);
    nes.run_cycles(20_000);
    assert!(nes.apu.note(2).is_err());
}

#[test]
fn a_voice_that_is_off_has_no_note() {
    let mut nes = quiet();
    tell(
        &mut nes,
        &[(0x4015, 0), (0x4000, 0xBF), (0x4002, 253), (0x4003, 0)],
    );
    nes.run_cycles(20_000);
    assert!(nes.apu.note(0).is_err());
    // Switching it on isn't enough.
    tell(&mut nes, &[(0x4015, 1)]);
    nes.run_cycles(20_000);
    assert!(nes.apu.note(0).is_err());
    tell(&mut nes, &[(0x4003, 0)]);
    nes.run_cycles(10);
    assert!(nes.apu.note(0).is_ok());
}

/// After how many steps the bits behind the noise are the same again.
fn noise_repeats_after(nes: &mut Nes) -> usize {
    let start = nes.apu.noise;
    let mut last = start;
    let mut steps = 0;
    while steps == 0 || last != start {
        nes.tick();
        if nes.apu.noise != last {
            last = nes.apu.noise;
            steps += 1;
        }
    }
    steps
}

#[test]
fn noise_comes_round_after_32767_steps_or_93_or_31() {
    let mut nes = quiet();
    nes.bus_write(0x400E, 0x00);
    assert_eq!(noise_repeats_after(&mut nes), 32_767);
    let mut seen = [0, 0];
    for state in (1..0x8000).step_by(7) {
        nes.apu.noise = state;
        nes.bus_write(0x400E, 0x80);
        match noise_repeats_after(&mut nes) {
            93 => seen[0] += 1,
            31 => seen[1] += 1,
            other => panic!("{other}"),
        }
    }
    assert!(seen[1] > 0 && seen[1] * 50 < seen[0], "{seen:?}");
    // The slowest takes a step every 4068 cycles.
    nes.bus_write(0x400E, 0x0F);
    let change = |nes: &mut Nes| {
        let was = nes.apu.noise;
        cycles_until(nes, |nes| nes.apu.noise != was)
    };
    change(&mut nes);
    assert_eq!(change(&mut nes), 4068);
}

#[test]
fn a_recording_is_where_and_as_long_as_its_registers_say() {
    for (where_, at) in [(0, 0xC000), (1, 0xC040), (255, 0xFFC0)] {
        let mut nes = quiet();
        tell(
            &mut nes,
            &[(0x4012, where_), (0x4013, 0xFF), (0x4015, 0x10)],
        );
        let recording = &nes.apu.recording;
        assert_eq!((recording.address, recording.left), (at, 4081));
    }
    for (speed, bits) in [(0x00, 4182), (0x0F, 33_144)] {
        let mut nes = quiet();
        tell(&mut nes, &[(0x4010, speed), (0x4013, 0x04), (0x4015, 0x10)]);
        cycles_until(&mut nes, |nes| nes.apu.recording.left == 40);
        let cycles = cycles_until(&mut nes, |nes| nes.apu.recording.left == 20);
        let rate = 20.0 * 8.0 * SECOND as f64 / cycles as f64;
        assert!((rate / f64::from(bits) - 1.0).abs() < 0.01, "{rate}");
    }
}

#[test]
fn a_high_level_makes_the_rest_of_its_wire_quieter() {
    let mut levels = emu6502_nes::machine::Levels::default();
    let mut heard = |recording: u8| {
        levels[4] = recording;
        levels[2] = 0;
        let low = emu6502_nes::apu::mix(levels);
        levels[2] = 15;
        emu6502_nes::apu::mix(levels) - low
    };
    assert!(heard(127) * 3 < heard(0) * 2);
}

#[test]
fn reading_4015_clears_one_interrupt_and_storing_the_other() {
    let mut nes = waiting();
    nes.apu.interrupting = true;
    nes.apu.recording.interrupting = true;
    assert_eq!(nes.bus_read(0x4015) & 0xC0, 0xC0);
    assert_eq!(nes.bus_read(0x4015) & 0xC0, 0x80);
    nes.bus_write(0x4015, 0);
    assert_eq!(nes.bus_read(0x4015) & 0xC0, 0);
}

#[test]
fn a_controller_sends_its_buttons_in_order_and_then_ones() {
    let order: [fn(&mut Buttons) -> &mut bool; 8] = [
        |it| &mut it.a,
        |it| &mut it.b,
        |it| &mut it.select,
        |it| &mut it.start,
        |it| &mut it.up,
        |it| &mut it.down,
        |it| &mut it.left,
        |it| &mut it.right,
    ];
    for (place, button) in order.into_iter().enumerate() {
        let mut nes = waiting();
        *button(&mut nes.controller1.buttons) = true;
        *button(&mut nes.controller2.buttons) = true;
        tell(&mut nes, &[(0x4016, 1), (0x4016, 0)]);
        for address in [0x4016, 0x4017] {
            let sent: Vec<u8> = (0..10)
                .map(|_| {
                    nes.run_cycles(3);
                    nes.bus_read(address) & 1
                })
                .collect();
            for (at, bit) in sent.into_iter().enumerate() {
                assert_eq!(bit == 1, at == place || at >= 8, "{address:04X}, {at}");
            }
        }
    }
}

#[test]
fn it_interrupts_60_times_a_second_unless_told_not_to() {
    for (told, times) in [(0x00, 59..=60), (0x40, 0..=0), (0x80, 0..=0)] {
        let mut nes = waiting();
        nes.bus_write(0x4017, told);
        nes.bus_read(0x4015);
        let mut count = 0;
        for _ in 0..SECOND / 100 {
            nes.run_cycles(100);
            count += u32::from(nes.bus_read(0x4015) & 0x40 != 0);
        }
        assert!(times.contains(&count), "{told:02X}: {count}");
    }
}

// The MMC5

/// An NES with a cartridge that has one, full of different things, as a picture begins.
fn with_mmc5(orders: &[(u16, u8)]) -> Nes {
    let mut program = vec![0; 0x10_0000];
    scatter(&mut program);
    let last = program.len() - 0x2000;
    program[last..last + 3].copy_from_slice(&[0x4C, 0x00, 0xE0]); // JMP $E000
    program[last + 0x1FFA..].copy_from_slice(&[0x00, 0xE0, 0x00, 0xE0, 0x00, 0xE0]);
    let mut shapes = vec![0; 0x10_0000];
    scatter(&mut shapes);
    let board = Board::new(5).unwrap();
    let mut cartridge = Cartridge::new(board, program, shapes, Mirroring::Vertical);
    cartridge.prg_ram = vec![0; 0x2_0000];
    scatter(&mut cartridge.prg_ram);
    // Nothing may look like something else.
    cartridge.prg_ram.reverse();
    scatter(&mut cartridge.extra_screens);
    let mut nes = Nes::new(cartridge);
    scatter(&mut nes.ppu.screens[..]);
    nes.ppu.palette = std::array::from_fn(|color| color as u8);
    nes.run_cycles(60_000);
    to_line(&mut nes, 242);
    tell(&mut nes, &[(0x5102, 2), (0x5103, 1), (0x5105, 0xE4)]);
    tell(&mut nes, orders);
    nes.bus_write(0x2001, 0x1E);
    to_line(&mut nes, 3);
    nes
}

/// All that a program can tell of an MMC5, and what the next stores lead to.
fn what_the_mmc5_does(mut nes: Nes, address: u16) -> u64 {
    let mut seen = DefaultHasher::new();
    // These say when, and the others what.
    if let 0x5203 | 0x5204 = address {
        for _ in 0..245 {
            nes.run_cycles(114);
            nes.cartridge.interrupting().hash(&mut seen);
        }
        return seen.finish();
    }
    if let 0x5000..=0x5015 = address {
        let chip = |nes: &Nes| match &nes.cartridge.board {
            Board::Mmc5(chip) => chip.clone(),
            _ => unreachable!(),
        };
        for start in [0x5003, 0x5007].into_iter().filter(|&it| it != address) {
            nes.bus_write(start, 0x01);
        }
        for voice in &chip(&nes).voices {
            voice.length.hash(&mut seen);
        }
        for step in 0..400 {
            nes.run_cycles(199);
            nes.bus_read(0x8000 + step);
            chip(&nes).levels().hash(&mut seen);
            nes.cartridge.interrupting().hash(&mut seen);
        }
        return seen.finish();
    }
    if let 0x5104 | 0x5130 | 0x5200..=0x5202 = address {
        nes.run_frame(|_| false);
        nes.run_frame(|_| false);
        nes.ppu.picture.hash(&mut seen);
    }
    // This one is for the banks that a program chooses afterwards.
    if address == 0x5130 {
        nes.bus_write(0x5126, 0x21);
        nes.bus_write(0x512A, 0x22);
    }
    nes.bus_write(0x6001, 0x99);
    nes.bus_write(0x5C01, 0x99);
    for address in (0x5200..=0xFFFF).step_by(0x3F) {
        nes.peek(address).hash(&mut seen);
    }
    for address in [0x5205, 0x5206, 0x5C01, 0x6001] {
        nes.peek(address).hash(&mut seen);
    }
    for window in [nes.picture_windows(), nes.background_windows()].concat() {
        window.offset.hash(&mut seen);
    }
    for address in (0x2000..0x3000).step_by(0x1F) {
        nes.ppu.peek_memory(&nes.cartridge, address).hash(&mut seen);
    }
    seen.finish()
}

#[test]
fn every_bit_of_the_mmc5_does_what_its_table_says() {
    let scenes = [
        with_mmc5(&[(0x5104, 0), (0x5203, 100), (0x5204, 0x80)]),
        with_mmc5(&[(0x5104, 2), (0x5100, 1), (0x5101, 0), (0x2000, 0x20)]),
        with_mmc5(&[(0x5204, 0x80), (0x5101, 2), (0x5205, 0), (0x5206, 3)]),
        with_mmc5(&[(0x2000, 0x20), (0x5203, 200)]),
        with_mmc5(&[(0x5104, 1), (0x5200, 0x8A), (0x5201, 77), (0x5202, 3)]),
        with_mmc5(&[(0x5015, 3), (0x5000, 0x04), (0x5002, 0x57), (0x5004, 0x04)]),
        with_mmc5(&[
            (0x5015, 3),
            (0x5000, 0xBF),
            (0x5004, 0xB7),
            (0x5006, 0x91),
            (0x5010, 0x80),
        ]),
    ];
    check(
        &chip("MMC5"),
        &scenes,
        &[0x00, 0x02, 0x81],
        what_the_mmc5_does,
    );
}

/// Those that can be read say what the tables do.
#[test]
fn reading_the_mmc5_gives_what_its_tables_say() {
    let mut nes = with_mmc5(&[(0x5203, 50), (0x5204, 0x00)]);
    assert_eq!(nes.bus_read(0x5204), 0x40, "drawing");
    to_line(&mut nes, 60);
    assert!(!nes.cartridge.interrupting());
    assert_eq!(
        nes.bus_read(0x5204),
        0xC0,
        "it came, though it may not interrupt"
    );
    assert_eq!(nes.bus_read(0x5204), 0x40, "reading it clears that");
    to_line(&mut nes, 245);
    assert_eq!(nes.bus_read(0x5204), 0x00);
    tell(&mut nes, &[(0x5205, 200), (0x5206, 7)]);
    assert_eq!(
        [nes.bus_read(0x5205), nes.bus_read(0x5206)],
        1400u16.to_le_bytes()
    );
}

/// A note's length is counted twice as often as on the console, and a very high one isn't cut off.
#[test]
fn the_voices_of_the_mmc5_are_as_their_entries_say() {
    let mut nes = with_mmc5(&[]);
    for (switch, first) in [(0x4015, 0x4000), (0x5015, 0x5000)] {
        // The longest, on its own.
        let orders = [
            (switch, 1),
            (first, 0x1F),
            (first + 2, 253),
            (first + 3, 0x08),
        ];
        tell(&mut nes, &orders);
        nes.run_cycles(2);
        let plays = |nes: &Nes| nes.peek(switch) & 1 != 0;
        assert!(plays(&nes));
        let cycles = cycles_until(&mut nes, |nes| !plays(nes));
        let seconds = cycles as f64 / emu6502_nes::CYCLES_PER_SECOND as f64;
        let expected = if first == 0x5000 { 1.05 } else { 2.12 };
        assert!((seconds - expected).abs() < 0.02, "{first:04X}: {seconds}");
    }
    let notes = |nes: &Nes| match &nes.cartridge.board {
        Board::Mmc5(chip) => (nes.apu.note(0), chip.note(0)),
        _ => unreachable!(),
    };
    for first in [0x4000, 0x5000] {
        tell(&mut nes, &[(first, 0xBF), (first + 2, 253), (first + 3, 0)]);
    }
    nes.run_cycles(2);
    let (console, chip) = notes(&nes);
    let (console, chip) = (console.unwrap(), chip.unwrap());
    assert_eq!((console.hertz, console.volume), (chip.hertz, chip.volume));
    assert_eq!(chip.hertz.unwrap().round(), 440.0);
    tell(&mut nes, &[(0x4002, 7), (0x5002, 7)]);
    let (console, chip) = notes(&nes);
    assert!(console.is_err());
    assert!(chip.unwrap().hertz.unwrap() > 13_900.0);

    assert_eq!(nes.bus_read(0x5015), 1);
    tell(&mut nes, &[(0x5010, 0x80), (0x5011, 9), (0x5011, 0)]);
    assert!(nes.cartridge.interrupting());
    assert_eq!([nes.bus_read(0x5010), nes.bus_read(0x5010)], [0x80, 0x00]);
}
