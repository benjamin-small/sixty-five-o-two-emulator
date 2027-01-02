//! What the entries about the C64 and the NES say, tried on both.

use emu6502_c64::machine::FlatMachine;
use emu6502_c64::{Machine, C64};
use emu6502_facts::{Entry, Facts};
use emu6502_nes::cartridge::{Board, Cartridge, Mirroring};
use emu6502_nes::Nes;
use emu6502_roms::{open_roms, DEEP_ROOTS};

const KB: usize = 1024;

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

/// What there is to say about an address, by the names that a machine has for its memory.
fn about<'a>(facts: &'a Facts, computer: &str, machine: &impl Machine, address: u16) -> &'a Entry {
    let area = machine.region_at(address).unwrap().name;
    let found = facts.at(computer, area, address);
    found.unwrap_or_else(|| panic!("nothing about {area} on {computer}, at {address:04X}"))
}

fn all_boards() -> Vec<Board> {
    let numbers = (0..=u8::MAX).filter_map(|it| Board::new(it.into()));
    numbers.chain([Board::nina_001()]).collect()
}

fn cartridge(board: Board) -> Cartridge {
    let shapes = (0..256 * KB).map(|at| (at / KB) as u8).collect();
    let program = (0..256 * KB).map(|at| (at / (8 * KB)) as u8).collect();
    let mut cartridge = Cartridge::new(board, program, shapes, Mirroring::Vertical);
    cartridge.prg_ram = vec![0; 8 * KB];
    cartridge
}

#[test]
fn every_area_of_every_computer_has_an_entry() {
    let facts = Facts::ours();
    let everywhere = || (0..=0xFFFF).step_by(0x80);
    let mut c64 = c64();
    for port in 0x30..=0x37 {
        c64.bus_write(1, port);
        for address in everywhere() {
            let entry = about(&facts, "c64", &c64, address);
            let is_memory = c64.region_at(address).unwrap().name == "RAM";
            assert_eq!(entry.id == "c64/ram", is_memory, "{address:04X}");
        }
    }
    let mut plain = cartridge(Board::Nrom);
    for (memory, battery) in [(0, false), (8, false), (8, true)] {
        plain.prg_ram = vec![0; memory * KB];
        plain.battery = battery;
        let nes = Nes::new(plain.clone());
        everywhere().for_each(|address| {
            about(&facts, "nes", &nes, address);
        });
    }
    // The MMC5 and its memory are where others have nothing.
    for battery in [false, true] {
        let mut chip = cartridge(Board::new(5).unwrap());
        chip.battery = battery;
        let nes = Nes::new(chip);
        let id = |address| about(&facts, "nes", &nes, address).id.as_str();
        assert_eq!(
            [id(0x4FFF), id(0x5000)],
            ["nes/nothing", "nes/cartridge-chip"]
        );
        assert_eq!(
            [id(0x5BFF), id(0x5C00)],
            ["nes/cartridge-chip", "nes/chip-memory"]
        );
        assert_eq!(id(0x5FFF), "nes/chip-memory");
    }
    // What a program switched off isn't there to read, battery or not.
    for battery in [false, true] {
        let mut chip = cartridge(Board::new(4).unwrap());
        chip.battery = battery;
        let mut nes = Nes::new(chip);
        nes.bus_write(0xA001, 0);
        assert_eq!(about(&facts, "nes", &nes, 0x6000).id, "nes/memory-off");
    }
    let flat = FlatMachine::new();
    for address in everywhere().chain([0xFFFA]) {
        about(&facts, "flat", &flat, address);
    }
}

#[test]
fn an_address_leads_to_whatever_is_there_now() {
    let facts = Facts::ours();
    let mut c64 = c64();
    let id = |c64: &C64, address| about(&facts, "c64", c64, address).id.clone();
    // Its registers come round again.
    for address in [0xD011, 0xD051, 0xD3D1] {
        assert_eq!(id(&c64, address), "c64/d011");
    }
    // One entry is about the same register of all three voices, and of both timer chips.
    assert_eq!(id(&c64, 0xD411), "c64/d403");
    assert_eq!(id(&c64, 0xDD1D), "c64/dc0d");
    assert_eq!(id(&c64, 0xDD10), "c64/dd00");
    assert_eq!(id(&c64, 0xD03F), "c64/d02f");
    c64.bus_write(1, 0x33);
    assert_eq!(id(&c64, 0xD011), "c64/character-rom");
    c64.bus_write(1, 0x34);
    assert_eq!(id(&c64, 0xD011), "c64/ram");
    assert_eq!(id(&c64, 0xE000), "c64/ram");
}

#[test]
fn every_board_has_an_entry_that_is_named_after_it() {
    let facts = Facts::ours();
    for board in all_boards() {
        let entry = facts.at("nes", board.name(), 0);
        let entry = entry.unwrap_or_else(|| panic!("nothing about {}", board.name()));
        assert_eq!(entry.name, board.name());
    }
}

/// An entry can be about several registers that do the same, and has a place for each.
#[test]
fn each_place_of_a_board_is_one_register() {
    let facts = Facts::ours();
    for board in all_boards() {
        let name = board.name();
        let places = facts.entries.iter().filter(|it| !it.bits.is_empty());
        let places = places.flat_map(|it| &it.places);
        for place in places.filter(|it| it.area == name && !it.is_whole()) {
            let mut cartridge = cartridge(board.clone());
            for value in [0x00, 0xFF] {
                tell(&mut cartridge, place.first, value);
                let held = cartridge.board.register_at(place.first);
                for address in (place.first..=place.last).filter(|&it| place.contains(it)) {
                    let here = cartridge.board.register_at(address);
                    assert_eq!(here, held, "{name}: {address:04X} and {:04X}", place.first);
                }
            }
        }
    }
}

/// All that a program can tell from outside, and what the next stores and the picture lead to.
fn behavior(cartridge: &Cartridge) -> Vec<String> {
    let mut seen = Vec::new();
    let mut look = |it: &Cartridge| {
        let windows = [it.program_windows(), it.picture_windows()];
        seen.push(format!(
            "{windows:?} {:?} {:?}",
            it.screens(),
            it.peek(0x6000)
        ));
    };
    look(cartridge);
    let mut next = cartridge.clone();
    next.write(0x6000, 0x99, 100);
    next.write(0x8001, 0x0B, 200);
    look(&next);
    for shape in [0x0FD8, 0x1FD8, 0x0FE8, 0x1FE8] {
        next.picture_was_read(shape);
        look(&next);
    }
    // The picture's lines, for the boards that count them.
    next.write(0xC001, 0, 300);
    next.write(0xE001, 0, 400);
    for line in 0..=u64::from(u8::MAX) {
        next.hear_picture_address(0x0000, line * 341);
        next.hear_picture_address(0x1000, line * 341 + 260);
        seen.push(format!("{}", next.interrupting()));
    }
    seen
}

/// Tell a board something, however it wants to hear it.
fn tell(cartridge: &mut Cartridge, address: u16, value: u8) {
    if !matches!(cartridge.board, Board::Mmc1(_)) {
        cartridge.write(address, value, 0);
        return;
    }
    for bit in 0..5 {
        cartridge.write(address, value >> bit & 1, 1000 + bit * 2);
    }
}

/// Each bit in an entry's table changes something, and no other bit does. The MMC5 can do more than
/// this looks for, and `nes_chips.rs` has the same for it.
#[test]
fn the_bits_of_every_board_do_something_and_no_other_does() {
    let facts = Facts::ours();
    let mut checked = 0;
    for board in all_boards().into_iter().filter(|it| it.mapper() != 5) {
        let name = board.name();
        let entries = facts.entries.iter().filter(|it| !it.bits.is_empty());
        let on_this = |entry: &&Entry| {
            let mut places = entry.places.iter();
            places.any(|it| it.computer == "nes" && it.area == name)
        };
        for entry in entries.filter(on_this) {
            let places = entry.places.iter();
            for place in places.filter(|it| it.area == name && !it.is_whole()) {
                checked += 1;
                let address = place.first;
                assert_eq!(facts.at("nes", name, address).unwrap().id, entry.id);
                let mut listed = [false; 8];
                for bits in &entry.bits {
                    (bits.low..=bits.high).for_each(|bit| listed[usize::from(bit)] = true);
                }
                // Some bits only matter while others are set, so try it from several places.
                let mut does = [false; 8];
                for (first, value) in [
                    (0x00, 0x00),
                    (0x1F, 0x00),
                    (0x03, 0x1C),
                    (0x06, 0x80),
                    (0x40, 0x46),
                ] {
                    let mut before = cartridge(board.clone());
                    let has_first = matches!(board, Board::Mmc1(_) | Board::Dxrom(_));
                    if has_first || board.mmc3().is_some() {
                        tell(&mut before, 0x8000, first);
                    }
                    let after = |value| {
                        let mut it = before.clone();
                        tell(&mut it, address, value);
                        behavior(&it)
                    };
                    let plain = after(value);
                    for (bit, does) in does.iter_mut().enumerate() {
                        *does |= after(value ^ 1 << bit) != plain;
                    }
                }
                for bit in 0..8 {
                    // Ours has only as many banks as fit in fewer bits.
                    let row = entry
                        .bits
                        .iter()
                        .find(|it| (it.low..=it.high).contains(&(bit as u8)));
                    let is_spare = row.is_some_and(|it| matches!(&*it.name, "Bank" | "Shapes"));
                    assert!(
                        does[bit] == listed[bit] || is_spare,
                        "{} on {name}: bit {bit} does {}, and the table says {}",
                        entry.id,
                        does[bit],
                        listed[bit],
                    );
                }
            }
        }
    }
    assert!(checked > 33, "only {checked}");
}

#[test]
fn a_c64_keeps_things_where_the_entries_say() {
    let mut c64 = c64();
    // The first character on the screen, by the number of its shape.
    c64.poke(0x0400, 1);
    assert!(c64.text()[0].starts_with('A'));
    // The next character's color.
    c64.poke(0x0286, 7);
    let print_a = [0xA9, 0x41, 0x20, 0xD2, 0xFF, 0x4C, 0x05, 0xC0];
    c64.load(0xC000, &print_a).unwrap();
    let place = usize::from(c64.peek(0xD6)) * 40 + usize::from(c64.peek(0xD3));
    c64.cpu.jump_to(0xC000);
    c64.run_cycles(20_000);
    assert_eq!(c64.peek(0xD800 + place as u16) & 0x0F, 7);
    // Interrupts go wherever the pointer at 0314 leads, 60 times a second.
    let count = [0xEE, 0x00, 0xC2, 0x4C, c64.peek(0x0314), c64.peek(0x0315)];
    c64.load(0xC100, &count).unwrap();
    c64.poke(0xC200, 0);
    c64.poke(0x0314, 0x00);
    c64.poke(0x0315, 0xC1);
    c64.run_cycles(emu6502_c64::CYCLES_PER_SECOND);
    assert!((59..=61).contains(&c64.peek(0xC200)));
}

#[test]
fn a_c64_shows_its_chips_and_shapes_as_the_entries_say() {
    let mut c64 = c64();
    // How far apart the same register is.
    for (first, again) in [(0xD020, 0x40), (0xDC04, 0x10), (0xDD00, 0x10)] {
        assert_eq!(c64.peek(first), c64.peek(first + again), "{first:04X}");
    }
    c64.bus_write(0xD418 + 0x20, 0x0F);
    assert_eq!(c64.sid.registers[0x18], 0x0F);
    // The chips get what is stored there, not the memory behind them.
    let behind = c64.ram[0xD020];
    c64.bus_write(0xD020, behind ^ 1);
    assert_eq!(c64.ram[0xD020], behind);
    c64.bus_write(0xDE00, 0x55);
    assert_eq!(c64.ram[0xDE00], 0);
    // Two sets of shapes, each with its second half swapped.
    c64.bus_write(1, 0x33);
    let shape = |number: u16| {
        (0..8)
            .map(|row| c64.peek(0xD000 + number * 8 + row))
            .collect::<Vec<_>>()
    };
    for set in [0, 256] {
        // The free ROM that comes with the emulator has nothing for the first "#".
        for number in (0..128).filter(|it| (set, *it) != (0, 35)) {
            let swapped: Vec<u8> = shape(set + number + 128).iter().map(|it| !it).collect();
            assert_eq!(shape(set + number), swapped, "{set} {number}");
        }
    }
    assert_eq!(shape(1), shape(256 + 65), "a capital A is in both");
    assert_ne!(shape(1), shape(256 + 1));
}

#[test]
fn an_nes_answers_as_the_entries_say() {
    // LDA $5000, then a store in 4014, and a JMP to itself.
    let mut board = cartridge(Board::Nrom);
    board.prg_ram.clear();
    let program = [0xAD, 0x00, 0x50, 0x8D, 0x14, 0x40, 0x4C, 0x06, 0x80];
    let mut rom = vec![0; 32 * KB];
    rom[..program.len()].copy_from_slice(&program);
    rom[0x7FFD] = 0x80;
    board.prg_rom = rom.into();
    let mut nes = Nes::new(board);
    while nes.cpu.pc != 0x8000 {
        nes.tick();
    }
    nes.step_instruction();
    assert_eq!(nes.cpu.a, 0x50);
    assert_eq!(nes.step_instruction(), 4, "the store itself");
    // The next instruction, a JMP that takes 3, has to wait for the copying.
    let waited = nes.step_instruction() - 3;
    assert!([513, 514].contains(&waited), "{waited}");
    // Its 2 KB, four times.
    nes.bus_write(0x0123, 0x77);
    for again in [0x0923, 0x1123, 0x1923] {
        assert_eq!(nes.peek(again), 0x77);
    }
    nes.bus_write(0x1923, 0x78);
    assert_eq!(nes.peek(0x0123), 0x78);
}

/// What tells the MMC2 and the MMC4 apart, besides the size of their program's pieces.
#[test]
fn the_mmc2_goes_by_one_line_of_a_shape_and_the_mmc4_by_any() {
    for (mapper, any) in [(9, false), (10, true)] {
        let mut it = cartridge(Board::new(mapper).unwrap());
        it.write(0xB000, 1, 0);
        it.write(0xC000, 2, 0);
        it.picture_was_read(0x0FE8);
        assert_eq!(it.picture_windows()[0].bank, 2);
        it.picture_was_read(0x0FDB);
        assert_eq!(it.picture_windows()[0].bank, if any { 1 } else { 2 });
        it.picture_was_read(0x0FD8);
        assert_eq!(it.picture_windows()[0].bank, 1);
    }
}
