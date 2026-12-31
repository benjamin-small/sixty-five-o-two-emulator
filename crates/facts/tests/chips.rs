//! What the entries about the C64's chips say, tried on the chips.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::thread;

use emu6502_c64::{Key, Machine, Roms, Time, C64};
use emu6502_facts::{Entry, Facts, Place};
use emu6502_roms::open_roms;

/// What each chip's area is called, and where it is.
const CHIPS: [(&str, u16, u16); 5] = [
    ("Processor port", 0x0000, 0x0001),
    ("Video chip", 0xD000, 0xD3FF),
    ("Sound chip", 0xD400, 0xD7FF),
    ("Timer chip 1", 0xDC00, 0xDCFF),
    ("Timer chip 2", 0xDD00, 0xDDFF),
];

/// Bits that are in a table and do nothing here, and why.
const QUIET: [(&str, u8, &str); 12] = [
    ("c64/d013", 0xFF, "there is no light pen"),
    ("c64/d019", 0x80, "it can only be read"),
    ("c64/d01e", 0xFF, "it can only be read"),
    ("c64/d01f", 0xFF, "it can only be read"),
    ("c64/d417", 0x08, "nothing plays into the chip"),
    ("c64/d419", 0xFF, "there are no paddles"),
    ("c64/d41b", 0xFF, "it can only be read"),
    ("c64/d41c", 0xFF, "it can only be read"),
    ("c64/dc0d", 0x18, "nothing is plugged in that could"),
    ("c64/dc0e", 0x40, "nothing is sent"),
    ("c64/dd00", 0xC0, "they can only be read"),
    ("c64/0001", 0x28, "there is no tape recorder"),
];

/// A C64 whose processor goes round in a circle, with its chips in view.
fn waiting(roms: Roms) -> C64 {
    let mut c64 = C64::new(roms);
    c64.load(0x1000, &[0x4C, 0x00, 0x10]).unwrap(); // JMP $1000
    c64.cpu.jump_to(0x1000);
    c64
}

fn tell(c64: &mut C64, orders: &[(u16, u8)]) {
    for &(address, value) in orders {
        c64.bus_write(address, value);
    }
}

#[test]
fn every_register_of_the_c64s_chips_has_an_entry_of_its_own() {
    let facts = Facts::ours();
    let c64 = waiting(Roms::default());
    let mut missing = Vec::new();
    for (area, first, last) in CHIPS {
        for address in first..=last {
            let entry = facts.part("c64", area, address);
            let is_register = c64.register_at(address).is_some();
            // Those with nothing behind them have one too, and it has no bits.
            if entry.is_none_or(|it| it.bits.is_empty() == is_register) {
                missing.push(format!("{address:04X}"));
            }
        }
    }
    assert!(missing.is_empty(), "nothing about {}", missing.join(", "));
}

/// The entries with bits that are about a chip, and each place where they are.
fn registers<'a>(facts: &'a Facts, chip: &str) -> Vec<(&'a Entry, &'a Place)> {
    let entries = facts.entries.iter().filter(|it| !it.bits.is_empty());
    let places = entries.flat_map(|entry| entry.places.iter().map(move |place| (entry, place)));
    let on_it = |(_, place): &(&Entry, &Place)| place.computer == "c64" && place.area == chip;
    places.filter(on_it).collect()
}

#[test]
fn each_place_of_a_c64s_chip_is_one_register() {
    let facts = Facts::ours();
    let mut c64 = waiting(Roms::default());
    for (area, ..) in CHIPS {
        for (entry, place) in registers(&facts, area) {
            tell(&mut c64, &[(place.first, 0x55)]);
            let held = c64.register_at(place.first);
            for address in (place.first..=place.last).filter(|&it| place.contains(it)) {
                assert_eq!(
                    c64.register_at(address),
                    held,
                    "{}: {address:04X}",
                    entry.id
                );
            }
        }
    }
}

/// Which bits of a value change what comes of storing it, starting from any of some scenes.
/// `outcome` stores a value, and says what came of it.
fn bits_that_matter(scenes: &[C64], values: &[u8], outcome: impl Fn(C64, u8) -> u64) -> u8 {
    let mut matter = 0;
    for scene in scenes {
        for &value in values {
            let plain = outcome(scene.clone(), value);
            for bit in (0..8).map(|it| 1 << it) {
                if matter & bit == 0 && outcome(scene.clone(), value ^ bit) != plain {
                    matter |= bit;
                }
            }
        }
    }
    matter
}

/// Each bit in the tables about a chip has to do something, and no other may.
fn check(chip: &str, scenes: &[C64], values: &[u8], outcome: impl Fn(C64, u16) -> u64 + Sync) {
    let facts = Facts::ours();
    let registers = registers(&facts, chip);
    assert!(!registers.is_empty());
    let threads = thread::available_parallelism().map_or(4, |it| it.get());
    let wrong: Vec<String> = thread::scope(|scope| {
        let work = |part: usize| {
            let mine = registers.iter().skip(part).step_by(threads);
            let outcome = &outcome;
            let check_one = move |(entry, place): &(&Entry, &Place)| {
                let listed = entry
                    .bits
                    .iter()
                    .flat_map(|it| it.low..=it.high)
                    .fold(0, |bits, bit| bits | 1 << bit);
                let quiet = QUIET.iter().filter(|(id, ..)| *id == entry.id);
                let quiet = quiet.fold(0, |bits, it| bits | it.1);
                assert_eq!(quiet & !listed, 0, "{} doesn't list those", entry.id);
                let matter = bits_that_matter(scenes, values, |mut c64, value| {
                    c64.bus_write(place.first, value);
                    outcome(c64, place.first)
                });
                let (is, should_be) = (matter & !quiet, listed & !quiet);
                let says = format!(
                    "{} at {:04X}: bits {is:08b} do something, and the table has {should_be:08b}",
                    entry.id, place.first
                );
                (is != should_be || matter & quiet != 0).then_some(says)
            };
            scope.spawn(move || mine.filter_map(check_one).collect::<Vec<_>>())
        };
        let working: Vec<_> = (0..threads).map(work).collect();
        working
            .into_iter()
            .flat_map(|it| it.join().unwrap())
            .collect()
    });
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Bytes that look like nothing in particular, the same every time.
fn scatter(bytes: &mut [u8]) {
    let mut state = 0x2F6E_2B1Du32;
    for byte in bytes {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        *byte = state as u8;
    }
}

/// Every kind of picture, full of dots, with all sprites on it.
fn pictures() -> Vec<C64> {
    let mut plain = waiting(open_roms());
    scatter(&mut plain.ram[0x0400..0x1000]);
    scatter(&mut plain.ram[0x2000..0x4000]);
    scatter(&mut plain.color_memory);
    for color in &mut plain.color_memory {
        *color &= 0x0F;
    }
    for sprite in 0..8 {
        plain.ram[0x07F8 + usize::from(sprite)] = 0x80 + sprite as u8;
        // They are close enough to touch.
        tell(
            &mut plain,
            &[
                (0xD000 + sprite * 2, 60 + sprite as u8 * 20),
                (0xD001 + sprite * 2, 100 + sprite as u8 * 3),
                (0xD027 + sprite, sprite as u8 + 1),
            ],
        );
    }
    tell(
        &mut plain,
        &[
            (0xDD02, 0x3F),
            (0xDD00, 0x03),
            (0xD012, 0x80),
            (0xD015, 0xFF),
            (0xD018, 0x18),
            (0xD01A, 0x01),
            (0xD020, 0x0E),
            (0xD021, 0x06),
            (0xD022, 0x02),
            (0xD023, 0x05),
            (0xD024, 0x07),
            (0xD025, 0x0A),
            (0xD026, 0x0B),
        ],
    );
    // Characters, multicolor characters, four backgrounds, and a bitmap.
    let kinds = [(0x1B, 0x08), (0x1B, 0x18), (0x5B, 0x08), (0x3B, 0x18)];
    let picture = |(control, across): (u8, u8)| {
        let mut c64 = plain.clone();
        let some = if across & 0x10 != 0 { 0xF0 } else { 0x00 };
        tell(
            &mut c64,
            &[(0xD011, control), (0xD016, across), (0xD01C, some)],
        );
        c64.run_frame(|_| false);
        // All that can happen has.
        c64.vic.interrupts = 0x0F;
        c64
    };
    kinds.into_iter().map(picture).collect()
}

#[test]
fn the_bits_of_the_video_chip_do_something_and_no_other_does() {
    check("Video chip", &pictures(), &[0x00, 0x1B], |mut c64, _| {
        let mut hash = DefaultHasher::new();
        c64.vic.interrupts.hash(&mut hash);
        for _ in 0..2 {
            // How often the processor has to wait, and where
            let mut waits = 0;
            c64.run_frame(|c64| {
                waits += u32::from(!c64.cpu.rdy) * (1000 + u32::from(c64.vic.line));
                false
            });
            // Clear what has happened, to see when it does again.
            c64.vic.interrupts.hash(&mut hash);
            c64.cpu.irq.hash(&mut hash);
            c64.vic.interrupts = 0;
            c64.tick();
            while !c64.cpu.irq && c64.vic.line < 311 {
                c64.tick();
            }
            (waits, c64.vic.line, c64.vic.cycle).hash(&mut hash);
        }
        c64.vic.picture.hash(&mut hash);
        hash.finish()
    });
}

/// All three voices, one of them filtered, with each kind of wave.
fn sounds() -> Vec<C64> {
    let playing = |control: u8, filtered: u8| {
        let mut c64 = waiting(Roms::default());
        c64.sound.enabled = true;
        for (voice, pitch) in [(0, 0x31), (1, 0x25), (2, 0x43)] {
            let first = 0xD400 + voice * 7;
            tell(
                &mut c64,
                &[
                    (first, 0x57),
                    (first + 1, pitch),
                    (first + 2, 0x23),
                    (first + 3, 0x06),
                    (first + 5, 0x00),
                    (first + 6, 0x80),
                    (first + 4, control),
                ],
            );
        }
        tell(
            &mut c64,
            &[
                (0xD415, 0x03),
                (0xD416, 0x40),
                (0xD417, filtered),
                (0xD418, 0x1F),
            ],
        );
        c64.run_cycles(1000);
        c64
    };
    vec![
        playing(0x11, 0x01),
        playing(0x41, 0x07),
        playing(0x20, 0x00),
    ]
}

#[test]
fn the_bits_of_the_sound_chip_do_something_and_no_other_does() {
    let values = [0x00, 0x11, 0x41, 0x40];
    check("Sound chip", &sounds(), &values, |mut c64, address| {
        let mut hash = DefaultHasher::new();
        c64.sid.filter_edge().hash(&mut hash);
        // Notes start again with whatever was stored, and are let go of later.
        for held in [0x01, 0x00] {
            for voice in (0..3).filter(|voice| address != 0xD404 + voice * 7) {
                let control = 0xD404 + voice * 7;
                let was = c64.sid.registers[usize::from(control & 0x1F)] & 0xFE;
                tell(&mut c64, &[(control, was), (control, was | held)]);
            }
            for _ in 0..200 {
                c64.run_cycles(100);
                c64.sid.levels().hash(&mut hash);
            }
        }
        c64.sound.samples.hash(&mut hash);
        hash.finish()
    });
}

/// Timers that run and timers that stand still, with a key down in every column.
fn times() -> Vec<C64> {
    let ticking = |a: u8, b: u8, direction: u8| {
        let mut c64 = waiting(Roms::default());
        for key in [
            Key::Return,
            Key::W,
            Key::D,
            Key::Eight,
            Key::M,
            Key::Colon,
            Key::Equals,
            Key::RunStop,
        ] {
            c64.keyboard.press(key);
        }
        for chip in [0xDC00, 0xDD00] {
            tell(
                &mut c64,
                &[
                    (chip + 2, direction),
                    (chip + 3, !direction),
                    (chip + 4, 0x50),
                    (chip + 5, 0x01),
                    (chip + 6, 0x03),
                    (chip + 7, 0x00),
                    (chip + 13, 0x83),
                    (chip + 14, a),
                    (chip + 15, b),
                    (chip + 11, 0x01),
                    (chip + 10, 0x59),
                    (chip + 9, 0x59),
                    (chip + 8, 0x08),
                ],
            );
        }
        c64.run_cycles(700);
        c64
    };
    vec![
        ticking(0x01, 0x41, 0xFF),
        ticking(0x07, 0x07, 0x00),
        ticking(0x00, 0x80, 0xFF),
        ticking(0x00, 0x00, 0xFF),
        ticking(0x09, 0x01, 0x00),
    ]
}

/// What a program and the rest of the C64 notice of the timer chips.
fn follow(mut c64: C64, address: u16) -> u64 {
    let mut hash = DefaultHasher::new();
    let is_control = address & 0x0F >= 0x0E;
    let base = address & 0xFF00;
    c64.video_bank().hash(&mut hash);
    for round in 0..60 {
        for register in (0..16).map(|it| base + it) {
            // Reading back what was stored is no sign that it does anything.
            if !(is_control && register == address) {
                c64.peek(register).hash(&mut hash);
            }
        }
        (c64.cpu.irq, c64.cpu.nmi).hash(&mut hash);
        if round % 8 == 7 {
            c64.bus_read(base + 0x0D);
        }
        c64.run_cycles(97);
    }
    // To the next tenth of a second, which is when the alarm goes off.
    c64.bus_write(base + 0x08, 0x05);
    for chip in [&mut c64.cia1, &mut c64.cia2] {
        chip.clock.alarm = Time {
            tenths: 6,
            ..chip.clock.time
        };
        chip.clock.progress = 0;
        chip.clock.swings = 4;
    }
    // That is after five swings of the mains electricity, or after six.
    for _ in 0..2 {
        c64.run_cycles(20_000);
        (c64.cpu.irq, c64.cpu.nmi).hash(&mut hash);
        for register in (0x08..0x0E).map(|it| base + it) {
            c64.peek(register).hash(&mut hash);
        }
    }
    hash.finish()
}

#[test]
fn the_bits_of_the_timer_chips_do_something_and_no_other_does() {
    let values = [0x00, 0x01, 0x87, 0xFF];
    check("Timer chip 1", &times(), &values, follow);
    check("Timer chip 2", &times(), &values, follow);
}

#[test]
fn the_bits_of_the_processor_port_do_something_and_no_other_does() {
    let port = |direction, data| {
        let mut c64 = waiting(open_roms());
        tell(&mut c64, &[(0, direction), (1, data)]);
        c64
    };
    let scenes = [port(0xFF, 0x37), port(0xFF, 0x00), port(0xFF, 0xFF)];
    check(
        "Processor port",
        &scenes,
        &[0x37, 0x00],
        |mut c64, address| {
            let mut hash = DefaultHasher::new();
            for region in c64.regions() {
                region.name.hash(&mut hash);
            }
            if address == 0 {
                // A wire that isn't an output doesn't notice.
                c64.bus_write(1, !c64.port.data);
            }
            // Only six of its wires are connected. What two of them are for is a tape recorder's.
            let shown = if address == 0 { 0x3F } else { 0x10 };
            (c64.peek(1) & shown).hash(&mut hash);
            hash.finish()
        },
    );
}

// What the tables can't show.

/// How many cycles the processor has to wait on each line of a picture.
fn waits(c64: &mut C64) -> Vec<usize> {
    let mut waits = vec![0; 312];
    c64.run_frame(|_| false);
    c64.run_frame(|c64| {
        // A sprite's last cycles are at the start of the next line, and belong to this one.
        let line = usize::from(c64.vic.line) + 311 + usize::from(c64.vic.cycle > 11);
        let stalled = c64.activity.recent.back().is_some_and(|it| it.stalled);
        waits[line % 312] += usize::from(stalled);
        false
    });
    waits
}

#[test]
fn a_c64_starts_with_what_the_entries_say() {
    let mut c64 = C64::new(open_roms());
    assert!(c64.wait_for_prompt());
    for (address, value) in [
        (0x0000, 0x2F),
        (0x0001, 0x37),
        (0xD016, 0xC8),
        (0xD018, 0x15),
        (0xDC02, 0xFF),
        (0xDC03, 0x00),
        (0xD02F, 0xFF),
        (0xD419, 0xFF),
        (0xD013, 0x00),
    ] {
        assert_eq!(c64.peek(address), value, "{address:04X}");
    }
    assert_eq!(c64.sid.registers[0x18], 0, "no volume");
    assert_eq!(c64.video_bank(), 0);
    assert_eq!(c64.cia1.timer_a.control & 0x80, 0);
    // The small letters.
    c64.bus_write(0xD018, 0x17);
    assert_eq!(c64.vic.character_memory(), 0x1800);
}

#[test]
fn a_bad_line_leaves_the_processor_twenty_cycles_25_times() {
    let mut c64 = waiting(open_roms());
    tell(&mut c64, &[(0xD011, 0x1B)]);
    let waits = waits(&mut c64);
    let bad: Vec<usize> = (0..312).filter(|&line| waits[line] > 0).collect();
    assert_eq!(bad.len(), 25);
    assert!(bad.windows(2).all(|it| it[1] == it[0] + 8));
    assert!(bad.iter().all(|&line| waits[line] == 43), "of 63");
}

#[test]
fn sprites_take_time_even_where_nobody_sees_them() {
    let mut c64 = waiting(open_roms());
    let on_lines = |c64: &mut C64, cycles: usize| {
        let waits = waits(c64);
        assert!(waits.iter().all(|&it| it == 0 || it == cycles), "{waits:?}");
        waits.iter().filter(|&&it| it > 0).count()
    };
    // The screen is off, so nothing else gets in the way.
    tell(&mut c64, &[(0xD001, 100), (0xD015, 0x01)]);
    assert_eq!(on_lines(&mut c64, 5), 21);
    tell(&mut c64, &[(0xD017, 0x01)]);
    assert_eq!(on_lines(&mut c64, 5), 42);
    // Below the text, out of sight.
    tell(&mut c64, &[(0xD017, 0x00), (0xD001, 251), (0xD000, 0)]);
    assert_eq!(on_lines(&mut c64, 5), 21);
    for sprite in 0..8 {
        tell(&mut c64, &[(0xD001 + sprite * 2, 100)]);
    }
    tell(&mut c64, &[(0xD015, 0xFF)]);
    assert_eq!(on_lines(&mut c64, 19), 21);
}

/// A white sprite, full of dots, over a blue background without any text.
fn one_sprite(x: u8, y: u8) -> C64 {
    let mut c64 = waiting(open_roms());
    c64.ram[0x0400..0x07F8].fill(b' ');
    c64.ram[0x07F8] = 13;
    c64.ram[13 * 64..14 * 64].fill(0xFF);
    tell(
        &mut c64,
        &[
            (0xD011, 0x1B),
            (0xD016, 0x08),
            (0xD018, 0x15),
            (0xD020, 0x0E),
            (0xD021, 0x06),
            (0xD000, x),
            (0xD001, y),
            (0xD015, 0x01),
            (0xD027, 0x01),
        ],
    );
    for _ in 0..3 {
        c64.run_frame(|_| false);
    }
    c64
}

/// The left, top, right and bottom edges of a color in the picture.
fn edges(c64: &C64, color: u8) -> [usize; 4] {
    let screen = c64.screen().unwrap();
    let places = (0..screen.pixels.len()).filter(|&at| screen.pixels[at] == color);
    let start = [usize::MAX, usize::MAX, 0, 0];
    places.fold(start, |[left, top, right, bottom], at| {
        let (x, y) = (at % screen.width, at / screen.width);
        [left.min(x), top.min(y), right.max(x), bottom.max(y)]
    })
}

#[test]
fn a_sprite_goes_where_the_entries_say() {
    // Everything that isn't border.
    let text = edges(&one_sprite(24, 50), 6);
    let [left, top, right, bottom] = edges(&one_sprite(24, 50), 1);
    assert_eq!((left, top), (32, 35), "where the text begins");
    assert_eq!((right - left, bottom - top), (23, 20));
    assert_eq!(edges(&one_sprite(24, 229), 1)[3], text[3], "its last line");
    assert_eq!(edges(&one_sprite(0, 100), 1)[0], usize::MAX, "out of sight");
    // 88 more dots after the last place that a byte can count to.
    assert_eq!(text[2] + 1 - (32 + 255 - 24), 88 + 1);

    let mut wide = one_sprite(24, 50);
    tell(&mut wide, &[(0xD010, 0x01)]);
    wide.run_frame(|_| false);
    wide.run_frame(|_| false);
    assert_eq!(edges(&wide, 1)[0], 32 + 256);
}

#[test]
fn a_sprite_that_has_begun_is_finished() {
    let mut c64 = one_sprite(100, 100);
    while c64.vic.line != 110 {
        c64.tick();
    }
    tell(&mut c64, &[(0xD015, 0x00)]);
    while c64.vic.line != 130 {
        c64.tick();
    }
    let [_, top, _, bottom] = edges(&c64, 1);
    assert_eq!(bottom - top, 20);
    // Not in the next picture, though.
    c64.run_frame(|_| false);
    c64.run_frame(|_| false);
    assert_eq!(edges(&c64, 1)[0], usize::MAX);
}

#[test]
fn a_line_past_255_looks_like_an_earlier_one() {
    let mut c64 = waiting(Roms::default());
    let mut seen = Vec::new();
    c64.run_frame(|c64| {
        if c64.vic.cycle == 30 && c64.peek(0xD012) == 20 {
            seen.push(c64.vic.line);
        }
        false
    });
    assert_eq!(seen, [20, 276]);
}

#[test]
fn storing_what_was_read_clears_what_the_video_chip_noticed() {
    let mut c64 = waiting(Roms::default());
    c64.vic.interrupts = 0x05;
    let read = c64.bus_read(0xD019);
    c64.bus_write(0xD019, 0x01);
    assert_eq!(c64.vic.interrupts, 0x04, "only that one");
    c64.bus_write(0xD019, read);
    assert_eq!(c64.vic.interrupts, 0);
    c64.vic.touched_sprites = 0x03;
    assert_eq!((c64.bus_read(0xD01E), c64.bus_read(0xD01E)), (3, 0));
}

#[test]
fn a_note_starts_only_after_letting_go() {
    let mut c64 = waiting(Roms::default());
    // It begins at once, falls to nothing, and stays there.
    tell(&mut c64, &[(0xD405, 0x00), (0xD406, 0x00), (0xD404, 0x21)]);
    let loudest = |c64: &mut C64| {
        let mut most = 0;
        for _ in 0..20_000 {
            c64.tick();
            most = most.max(c64.sid.voices[0].envelope.level);
        }
        most
    };
    assert_eq!(loudest(&mut c64), 255);
    assert_eq!(c64.sid.voices[0].envelope.level, 0, "by itself");
    tell(&mut c64, &[(0xD404, 0x21)]);
    assert_eq!(loudest(&mut c64), 0);
    tell(&mut c64, &[(0xD404, 0x20), (0xD404, 0x21)]);
    assert_eq!(loudest(&mut c64), 255);
}

#[test]
fn the_filters_edge_goes_from_280_to_18000() {
    let mut c64 = waiting(Roms::default());
    assert_eq!(c64.sid.filter_edge(), 280);
    tell(&mut c64, &[(0xD415, 0x07), (0xD416, 0xFF)]);
    let highest = c64.sid.filter_edge();
    assert!((17_900..=18_000).contains(&highest), "{highest}");
}

#[test]
fn a_timer_takes_one_cycle_more_than_its_number() {
    let mut c64 = waiting(Roms::default());
    // Forbid all, and allow timer A.
    tell(&mut c64, &[(0xDC0D, 0x1F | 0x80), (0xDC0D, 0x7F)]);
    assert_eq!(c64.cia1.enabled, 0);
    tell(&mut c64, &[(0xDC0D, 0x82), (0xDC0D, 0x81)]);
    assert_eq!(c64.cia1.enabled, 0x03, "the others stay as they are");
    // It stands still, so the number goes in as soon as its upper half is stored.
    tell(&mut c64, &[(0xDC04, 99), (0xDC05, 0)]);
    c64.run_cycles(4);
    assert_eq!(c64.cia1.timer_a.counter, 99);
    tell(&mut c64, &[(0xDC0E, 0x11)]);
    let mut ends = Vec::new();
    for cycle in 0..1000 {
        c64.tick();
        if c64.cia1.timer_a.pulse {
            ends.push(cycle);
        }
    }
    assert!(ends.len() > 5);
    assert!(ends.windows(2).all(|it| it[1] - it[0] == 100), "{ends:?}");
    // What is stored while it runs counts from the next time.
    tell(&mut c64, &[(0xDC04, 200)]);
    assert!(c64.cia1.timer_a.counter < 100);
}

#[test]
fn keys_and_joysticks_share_their_wires() {
    let mut c64 = waiting(Roms::default());
    tell(&mut c64, &[(0xDC02, 0xFF), (0xDC03, 0x00), (0xDC00, 0x7F)]);
    assert_eq!(c64.peek(0xDC01), 0xFF, "nothing is down");
    c64.keyboard.press(Key::Space);
    assert_eq!(c64.peek(0xDC01), 0xEF);
    // The same wire as joystick 1's button. With no column picked, only that is left.
    c64.joystick1.fire = true;
    assert_eq!(c64.peek(0xDC01), 0xEF);
    tell(&mut c64, &[(0xDC00, 0xFF)]);
    assert_eq!(c64.peek(0xDC01), 0xEF);
    c64.joystick1.fire = false;
    assert_eq!(c64.peek(0xDC01), 0xFF);
    c64.joystick2.fire = true;
    assert_eq!(c64.peek(0xDC00) & 0x10, 0);
    c64.joystick2.fire = false;

    // A, S and D are three corners of a rectangle, and F seems to be down at the fourth.
    let (column, row) = Key::F.position().unwrap();
    let pick = |c64: &mut C64| {
        tell(c64, &[(0xDC00, !(1 << column))]);
        c64.peek(0xDC01) >> row & 1
    };
    c64.keyboard.release(Key::Space);
    c64.keyboard.press(Key::A);
    c64.keyboard.press(Key::S);
    assert_eq!(pick(&mut c64), 1);
    c64.keyboard.press(Key::D);
    assert_eq!(pick(&mut c64), 0);
}
