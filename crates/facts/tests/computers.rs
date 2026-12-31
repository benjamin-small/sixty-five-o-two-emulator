//! What the entries about the C64 and the NES say, tried on both.

use emu6502_c64::{Machine, C64};
use emu6502_facts::Facts;
use emu6502_nes::cartridge::Cartridge;
use emu6502_nes::Nes;
use emu6502_roms::{open_roms, DEEP_ROOTS};

/// A C64 at its prompt.
fn c64() -> C64 {
    let mut c64 = C64::new(open_roms());
    assert!(c64.wait_for_prompt());
    c64
}

fn frames(c64: &mut C64, count: usize) {
    for _ in 0..count {
        c64.run_frame(|_| false);
    }
}

/// The colors from the top of the picture to the bottom, a little right of the middle.
fn column(c64: &C64) -> Vec<u8> {
    let screen = c64.screen().unwrap();
    let rows = screen.pixels.chunks(screen.width);
    rows.map(|row| row[330]).collect()
}

/// The first and last line that isn't the border's.
fn edges(c64: &mut C64, control: u8) -> (usize, usize) {
    c64.bus_write(0xD011, control);
    frames(c64, 3);
    let column = column(c64);
    let is_inside = |&color: &u8| color != column[0];
    let first = column.iter().position(is_inside).unwrap();
    (first, column.iter().rposition(is_inside).unwrap())
}

#[test]
fn the_bits_of_d011_do_what_they_say() {
    let facts = Facts::ours();
    let bits = &facts.entry("c64/d011").unwrap().bits;
    let all: Vec<u8> = bits
        .iter()
        .flat_map(|it| (it.low..=it.high).rev())
        .collect();
    assert_eq!(all, [7, 6, 5, 4, 3, 2, 1, 0]);

    let mut c64 = c64();
    assert_eq!(c64.peek(0xD011) & 0x7F, 0x1B, "what a C64 starts with");
    // A black border, to tell it from what is inside.
    c64.bus_write(0xD020, 0);
    let (top, bottom) = edges(&mut c64, 0x1B);
    assert_eq!(bottom - top + 1, 25 * 8);
    assert_eq!(edges(&mut c64, 0x13), (top + 4, bottom - 4), "24 rows");

    // The ninth bit of the line it is drawing.
    c64.bus_write(0xD011, 0x1B);
    while c64.vic.line != 300 {
        c64.tick();
    }
    assert_eq!(c64.peek(0xD011), 0x9B);

    // A white block in the middle of that column, to see it scroll.
    let cell = 12 * 40 + 37;
    c64.poke(0x0400 + cell, 0xA0);
    c64.bus_write(0xD800 + cell, 1);
    let mut block = |control| {
        c64.bus_write(0xD011, control);
        frames(&mut c64, 3);
        column(&c64).iter().position(|&color| color == 1).unwrap()
    };
    assert_eq!(block(0x1B), top + 12 * 8);
    assert_eq!(block(0x1C), top + 12 * 8 + 1);

    // Off leaves only the border, and nothing to wait for.
    c64.bus_write(0xD011, 0x0B);
    frames(&mut c64, 2);
    assert!(column(&c64).iter().all(|&color| color == 0));
    let mut waits = 0;
    c64.run_frame(|c64| {
        waits += usize::from(c64.activity().recent.back().is_some_and(|it| it.stalled));
        false
    });
    assert_eq!(waits, 0);
}

#[test]
fn there_is_memory_behind_the_kernal_and_ffd2_prints() {
    let mut c64 = c64();
    let rom = c64.peek(0xE000);
    c64.bus_write(0xE000, !rom);
    assert_eq!((c64.peek(0xE000), c64.ram[0xE000]), (rom, !rom));

    // LDA #'!', JSR $FFD2, and a JMP to itself
    let program = [0xA9, 0x21, 0x20, 0xD2, 0xFF, 0x4C, 0x05, 0xC0];
    c64.load(0xC000, &program).unwrap();
    let count = |c64: &C64| c64.text().concat().matches('!').count();
    let before = count(&c64);
    c64.cpu.jump_to(0xC000);
    c64.run_cycles(20_000);
    assert_eq!(count(&c64), before + 1);

    c64.bus_write(1, 0x35);
    assert_eq!(c64.peek(0xE000), !rom);
}

#[test]
fn an_mmc1_switches_on_the_fifth_bit() {
    let mut nes = Nes::new(Cartridge::from_file(DEEP_ROOTS.file).unwrap());
    nes.run_cycles(100_000);
    let before = nes.bank_at(0x8000);
    assert_ne!(before, Some(5));
    let store = |nes: &mut Nes, address, value| {
        // It misses a store right after another.
        nes.tick();
        nes.tick();
        nes.bus_write(address, value);
    };
    // The last bank is always there, so that is where the processor waits.
    nes.cpu.jump_to(0xC000);
    // One bit too many, which the next store has it forget.
    store(&mut nes, 0x8000, 1);
    store(&mut nes, 0x8000, 0x80);
    // Bank 5, lowest bit first.
    for bit in [1, 0, 1, 0, 0] {
        assert_eq!(nes.bank_at(0x8000), before);
        store(&mut nes, 0xE000, bit);
    }
    assert_eq!(nes.bank_at(0x8000), Some(5));
}

#[test]
fn a_second_has_as_many_cycles_as_the_entry_says() {
    let facts = Facts::ours();
    let words = facts.entry("idea/cycle").unwrap().more.join(" ");
    let with_commas = |cycles: u64| {
        let (millions, rest) = (cycles / 1_000_000, cycles % 1_000_000);
        let rest = format!("{:03},{:03}", rest / 1000, rest % 1000);
        if millions == 0 {
            rest
        } else {
            format!("{millions},{rest}")
        }
    };
    assert!(words.contains(&with_commas(emu6502_c64::CYCLES_PER_SECOND)));
    assert!(words.contains(&with_commas(emu6502_nes::CYCLES_PER_SECOND)));
}
