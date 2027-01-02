//! The MMC5: its banks, its own memory, the line it counts to, and its multiplier.

mod common;

use common::program_banks;
use emu6502_nes::cartridge::{Board, Cartridge, Chip, Mirroring, Mmc5, Reader, Window};
use emu6502_nes::machine::{Breakpoint, Debugger, History, Machine, Pause, Register, When};
use emu6502_nes::Nes;

const KB: usize = 0x400;
const MMC5: u16 = 5;

/// What each piece of 8 KB of memory is filled with, besides its number.
const IN_MEMORY: u8 = 0x80;

/// A cartridge with the most there can be: 1 MB of program and of shapes, and 64 KB of
/// memory. Each piece of 8 KB has its own number in every byte. So has each 1 KB of shapes, whose
/// numbers take two bytes.
fn largest() -> Cartridge {
    let program = (0..1024 * KB).map(|at| (at / (8 * KB)) as u8).collect();
    let shapes = (0..1024 * KB).map(|at| (at / KB).to_le_bytes()[at & 1]);
    let board = Board::new(MMC5).expect("the MMC5");
    let mut cartridge = Cartridge::new(board, program, shapes.collect(), Mirroring::Vertical);
    cartridge.prg_ram = (0..64 * KB)
        .map(|at| IN_MEMORY | (at / (8 * KB)) as u8)
        .collect();
    cartridge
}

fn chip(cartridge: &Cartridge) -> &Mmc5 {
    match &cartridge.board {
        Board::Mmc5(chip) => chip,
        other => panic!("{}", other.name()),
    }
}

fn chip_mut(cartridge: &mut Cartridge) -> &mut Mmc5 {
    match &mut cartridge.board {
        Board::Mmc5(chip) => chip,
        other => panic!("{}", other.name()),
    }
}

fn tell(cartridge: &mut Cartridge, orders: &[(u16, u8)]) {
    for &(address, value) in orders {
        cartridge.write(address, value, 0);
    }
}

fn banks(windows: &[Window]) -> Vec<usize> {
    windows.iter().map(|window| window.bank).collect()
}

/// The number that a bank of shapes has in its bytes.
fn shape_bank(cartridge: &Cartridge, address: u16) -> usize {
    let bytes = [0, 1].map(|half| cartridge.picture_byte(address + half));
    usize::from(u16::from_le_bytes(bytes))
}

/// Let writes reach the cartridge's memory.
const UNPROTECT: [(u16, u8); 2] = [(0x5102, 2), (0x5103, 1)];

// Banks of the program

#[test]
fn it_starts_with_its_last_bank_where_a_program_begins() {
    let cartridge = largest();
    assert_eq!(cartridge.board.name(), "MMC5");
    assert_eq!(cartridge.board.mapper(), MMC5);
    assert_eq!(cartridge.peek(0xFFFC), Some(127));
    let last = cartridge.program_windows().pop().unwrap();
    assert_eq!((last.start, last.size, last.bank), (0xE000, 8 * KB, 127));
}

/// Every number in every register, for each of the four sizes.
#[test]
fn the_program_has_banks_of_four_sizes() {
    let mut cartridge = largest();
    // For each size: the register of each 8 KB from $8000, and how many of those it fills.
    let sizes: [[(u16, u8); 4]; 4] = [
        [(0x5117, 4); 4],
        [(0x5115, 2), (0x5115, 2), (0x5117, 2), (0x5117, 2)],
        [(0x5115, 2), (0x5115, 2), (0x5116, 1), (0x5117, 1)],
        [(0x5114, 1), (0x5115, 1), (0x5116, 1), (0x5117, 1)],
    ];
    for (size, registers) in (0..).zip(sizes) {
        // Only two bits choose the size.
        tell(&mut cartridge, &[(0x5100, 0xFC | size)]);
        for number in 0..=0xFF {
            for (register, apart) in [(0x5114, 0), (0x5115, 1), (0x5116, 2), (0x5117, 3)] {
                tell(&mut cartridge, &[(register, number ^ apart)]);
            }
            for (piece, (register, pieces)) in registers.into_iter().enumerate() {
                let told = number ^ (register - 0x5114) as u8;
                let first = told & 0x7F & !(pieces - 1);
                let bank = first + piece as u8 % pieces;
                let is_rom = told & 0x80 != 0 || register == 0x5117;
                let expected = if is_rom { bank } else { IN_MEMORY | bank & 7 };
                let start = 0x8000 + piece as u16 * 0x2000;
                let about = format!("size {size}, {start:04X} told {told:02X}");
                assert_eq!(cartridge.peek(start), Some(expected), "{about}");
                assert_eq!(cartridge.peek(start + 0x1FFF), Some(expected), "{about}");
                let windows = cartridge.program_windows();
                let window = windows.iter().find(|it| it.start == start).unwrap();
                let (chip, bank) = if is_rom {
                    (Chip::ProgramRom, bank)
                } else {
                    (Chip::ProgramRam, bank & 7)
                };
                assert_eq!((window.chip, window.bank), (chip, bank.into()), "{about}");
                assert_eq!(window.size, 8 * KB);
                assert_eq!(window.offset, window.bank * 8 * KB);
                let bank = is_rom.then_some(bank.into());
                assert_eq!(cartridge.bank_at(start), bank, "{about}");
            }
        }
    }
}

/// A program with a routine in bank 4, which it calls with the program in pieces of 16 KB and then
/// of 8 KB.
#[test]
fn a_bank_keeps_its_number_when_the_size_changes() {
    let mut program = vec![0xEA; 64 * KB];
    program[4 * 8 * KB] = 0x60; // RTS
    let code = [
        0xA9, 0x01, 0x8D, 0x00, 0x51, // LDA #1, STA $5100: pieces of 16 KB
        0xA9, 0x84, 0x8D, 0x15, 0x51, // LDA #$84, STA $5115
        0x8D, 0x14, 0x51, // STA $5114, which does nothing yet
        0x20, 0x00, 0x80, // JSR $8000
        0xA9, 0x03, 0x8D, 0x00, 0x51, // LDA #3, STA $5100: pieces of 8 KB
        0x20, 0x00, 0x80, // JSR $8000
        0x4C, 0x18, 0xE0, // JMP to itself
    ];
    program[56 * KB..][..code.len()].copy_from_slice(&code);
    program[64 * KB - 4..][..2].copy_from_slice(&[0x00, 0xE0]);
    let board = Board::new(MMC5).unwrap();
    let mut nes = Nes::new(Cartridge::new(board, program, vec![], Mirroring::Vertical));
    let mut debugger = Debugger::default();
    debugger.add(Breakpoint {
        bank: Some(4),
        ..Breakpoint::new(0x8000, When::Run)
    });
    for first_banks in [[4, 5], [4, 0x84 % 8]] {
        let (_, pause) = debugger.run(&mut nes, 1_000);
        assert!(matches!(
            pause,
            Pause::Reached {
                address: 0x8000,
                ..
            }
        ));
        assert_eq!(program_banks(&nes.cartridge)[..2], first_banks);
    }
}

#[test]
fn any_bank_of_an_mmc5_can_be_put_in_view() {
    for size in 0..4 {
        for bank in 0..128 {
            let mut cartridge = largest();
            tell(&mut cartridge, &[(0x5100, size)]);
            let always = cartridge.peek(0xE000);
            let window = cartridge.show_bank(bank).unwrap();
            assert_eq!(window.bank, usize::from(bank), "size {size}");
            assert_eq!(cartridge.peek(window.start), Some(bank as u8));
            if size > 0 {
                assert_eq!(cartridge.peek(0xE000), always, "the rest stays");
            }
        }
        assert_eq!(largest().show_bank(128), None);
    }
}

// Memory for the program

#[test]
fn memory_can_be_among_the_program() {
    let mut cartridge = largest();
    tell(&mut cartridge, &UNPROTECT);
    tell(&mut cartridge, &[(0x5113, 6), (0x5114, 3), (0x5115, 0x83)]);
    let windows = cartridge.program_windows();
    let seen: Vec<_> = windows
        .iter()
        .map(|it| (it.start, it.chip, it.bank))
        .collect();
    assert_eq!(
        seen[..3],
        [
            (0x6000, Chip::ProgramRam, 6),
            (0x8000, Chip::ProgramRam, 3),
            (0xA000, Chip::ProgramRom, 3),
        ]
    );
    tell(
        &mut cartridge,
        &[(0x6001, 0x11), (0x8002, 0x22), (0xA003, 0x33)],
    );
    assert_eq!(cartridge.prg_ram[6 * 8 * KB + 1], 0x11);
    assert_eq!(cartridge.prg_ram[3 * 8 * KB + 2], 0x22);
    assert_eq!(cartridge.peek(0x8002), Some(0x22));
    assert_eq!(cartridge.peek(0xA003), Some(3), "ROM stays as it is");
    // An app can change either.
    assert!(cartridge.poke(0x8002, 0x44) && cartridge.poke(0xA003, 0x55));
    assert_eq!(cartridge.prg_ram[3 * 8 * KB + 2], 0x44);
    assert_eq!(cartridge.prg_rom[3 * 8 * KB + 3], 0x55);
}

#[test]
fn memory_is_protected_unless_both_registers_say_otherwise() {
    for (first, second) in (0..16).map(|both| (both >> 2, both & 3)) {
        let mut cartridge = largest();
        tell(
            &mut cartridge,
            &[(0x5102, 0xFC | first), (0x5103, 0xFC | second), (0x5114, 1)],
        );
        let protected = (first, second) != (2, 1);
        for address in [0x6000, 0x8000] {
            let before = cartridge.peek(address).unwrap();
            tell(&mut cartridge, &[(address, 0x42)]);
            let expected = if protected { before } else { 0x42 };
            assert_eq!(cartridge.peek(address), Some(expected), "{first}, {second}");
        }
    }
    let mut cartridge = largest();
    tell(&mut cartridge, &[(0x6000, 0x42)]);
    assert_eq!(cartridge.peek(0x6000), Some(IN_MEMORY), "nor at the start");
}

/// Boards with one chip of memory leave half of the numbers empty, and those with two small
/// ones have the second there.
#[test]
fn how_much_memory_there_is_decides_which_numbers_have_some() {
    let empty = None;
    for (size, pages) in [
        (0, [empty; 8]),
        (
            8,
            [
                Some(0),
                Some(0),
                Some(0),
                Some(0),
                empty,
                empty,
                empty,
                empty,
            ],
        ),
        (
            16,
            [
                Some(0),
                Some(0),
                Some(0),
                Some(0),
                Some(1),
                Some(1),
                Some(1),
                Some(1),
            ],
        ),
        (
            32,
            [
                Some(0),
                Some(1),
                Some(2),
                Some(3),
                empty,
                empty,
                empty,
                empty,
            ],
        ),
        (64, [0, 1, 2, 3, 4, 5, 6, 7].map(Some)),
    ] {
        let mut cartridge = largest();
        cartridge.prg_ram.truncate(size * KB);
        for (bank, page) in (0..).zip(pages) {
            // The four bits above do nothing at $6000.
            tell(&mut cartridge, &[(0x5113, 0xF0 | bank), (0x5114, bank)]);
            for start in [0x6000, 0x8000] {
                let seen = cartridge.peek(start);
                let about = format!("{size} KB, {bank} at {start:04X}");
                assert_eq!(seen, page.map(|it| IN_MEMORY | it), "{about}");
                let windows = cartridge.program_windows();
                let window = windows.iter().find(|it| it.start == start);
                assert_eq!(window.map(|it| it.bank as u8), page, "{about}");
            }
        }
    }
    // The largest there could have been, with one more bit.
    let mut cartridge = largest();
    cartridge.prg_ram = (0..128 * KB).map(|at| (at / (8 * KB)) as u8).collect();
    for bank in 0..16 {
        tell(&mut cartridge, &[(0x5113, bank)]);
        assert_eq!(cartridge.peek(0x6000), Some(bank));
    }
}

/// A file with a program of 32 KB and no shapes.
fn file(changes: &[(usize, u8)]) -> Cartridge {
    let mut bytes = vec![0; 16 + 32 * KB];
    bytes[..8].copy_from_slice(&[b'N', b'E', b'S', 0x1A, 2, 0, 0x50, 0x00]);
    for &(at, byte) in changes {
        bytes[at] = byte;
    }
    Cartridge::from_file(&bytes).unwrap()
}

#[test]
fn a_file_that_does_not_say_gets_all_the_memory_there_can_be() {
    let cartridge = file(&[]);
    assert_eq!(cartridge.board.name(), "MMC5");
    assert_eq!(cartridge.prg_ram.len(), 64 * KB);
    assert_eq!(cartridge.extra_screens.len(), KB);
    assert_eq!(
        file(&[(8, 1)]).prg_ram.len(),
        64 * KB,
        "or says something small"
    );
    assert!(cartridge.saved_memory().is_none());

    let mut with_battery = file(&[(6, 0x52)]);
    tell(&mut with_battery, &UNPROTECT);
    tell(&mut with_battery, &[(0x5113, 7), (0x7FFF, 0x42)]);
    let saved = with_battery.saved_memory().unwrap().to_vec();
    assert_eq!((saved.len(), saved.last()), (64 * KB, Some(&0x42)));

    // The newer format does say: 8 KB with a battery and 8 KB without, and then none.
    let newer = file(&[(7, 0x08), (10, 0x77)]);
    assert_eq!(newer.prg_ram.len(), 16 * KB);
    assert!(file(&[(7, 0x08)]).prg_ram.is_empty());
}

// Banks of shapes

/// Every register with each of its ten bits, in each of the four sizes, for sprites and the
/// background.
#[test]
fn shapes_have_banks_of_four_sizes_in_two_sets() {
    let mut cartridge = largest();
    for size in 0..4 {
        let in_one = 8 >> size;
        tell(&mut cartridge, &[(0x5101, 0xFC | size)]);
        cartridge.hear_store(0x2000, 0x20);
        cartridge.hear_store(0x2001, 0x18);
        for bit in 0..10 {
            // Each register has a number of its own, with this bit turned round.
            let number = |register: usize| ((register * 37) ^ (1 << bit)) & 0x3FF;
            for register in 0..12 {
                let [low, high] = (number(register) as u16).to_le_bytes();
                tell(
                    &mut cartridge,
                    &[(0x5130, 0xFC | high), (0x5120 + register as u16, low)],
                );
            }
            let sprites = cartridge.picture_windows();
            let background = cartridge.background_windows();
            for window in 0..8 {
                let last = window | (in_one - 1);
                let within = window % in_one;
                let about = format!("size {size}, bit {bit}, window {window}");
                let of_sprites = (number(last) * in_one + within) % 1024;
                let of_background = (number(8 + last % 4) * in_one + within) % 1024;
                assert_eq!(sprites[window].bank, of_sprites, "{about}");
                assert_eq!(background[window].bank, of_background, "{about}");
                for it in [&sprites[window], &background[window]] {
                    assert_eq!((usize::from(it.start), it.size), (window * KB, KB));
                    assert_eq!((it.chip, it.offset), (Chip::PictureRom, it.bank * KB));
                }
                // The last it was told was the background's.
                assert_eq!(shape_bank(&cartridge, (window * KB) as u16), of_background);
            }
            tell(&mut cartridge, &[(0x5120, number(0) as u8)]);
            for window in 0..8 {
                let seen = shape_bank(&cartridge, (window * KB) as u16);
                assert_eq!(seen, cartridge.picture_windows()[window].bank);
            }
        }
    }
}

/// The chip keeps where a bank is, and not the number. So that stays when the size changes, and only
/// the lowest bits give way to the place within a larger piece.
#[test]
fn a_bank_stays_where_it_is_when_the_size_changes() {
    let mut cartridge = largest();
    for stored_in in 0..4 {
        for seen_in in 0..4 {
            tell(&mut cartridge, &[(0x5101, stored_in), (0x5130, 1)]);
            for register in 0x5120..0x512C {
                tell(&mut cartridge, &[(register, 0x96 + register as u8)]);
            }
            tell(&mut cartridge, &[(0x5101, seen_in), (0x5130, 2)]);
            let in_one = 8 >> seen_in;
            for window in 0..8 {
                let register = window | (in_one - 1);
                let number = 0x100 + usize::from(0xB6 + register as u8);
                let first = (number * (8 >> stored_in)) & 0x3FF;
                let expected = first - first % in_one + window % in_one;
                let about = format!("{stored_in}, then {seen_in}: window {window}");
                assert_eq!(
                    cartridge.picture_windows()[window].bank,
                    expected,
                    "{about}"
                );
            }
            // It still says what it was told.
            assert_eq!(cartridge.board.register_at(0x5123), Some(0xB9));
        }
    }
}

#[test]
fn the_highest_bits_wait_for_the_next_register() {
    let mut cartridge = largest();
    tell(
        &mut cartridge,
        &[(0x5101, 3), (0x5130, 2), (0x5120, 7), (0x5130, 1)],
    );
    assert_eq!(cartridge.picture_windows()[0].bank, 0x207);
    tell(&mut cartridge, &[(0x5121, 7)]);
    assert_eq!(cartridge.picture_windows()[1].bank, 0x107);
}

#[test]
fn small_sprites_share_their_shapes_with_the_background() {
    let mut cartridge = largest();
    tell(&mut cartridge, &[(0x5101, 3), (0x5120, 3), (0x5128, 8)]);
    assert_eq!(cartridge.background_windows(), cartridge.picture_windows());
    assert_eq!(shape_bank(&cartridge, 0), 3);
    // It only hears the real address, and not the others where the video chip answers too.
    cartridge.hear_store(0x2008, 0x20);
    assert!(!chip(&cartridge).tall);
    cartridge.hear_store(0x2000, 0x20);
    assert_eq!(cartridge.background_windows()[0].bank, 8);
    assert_eq!(cartridge.picture_windows()[0].bank, 3);
}

#[test]
fn on_other_boards_sprites_and_the_background_see_the_same() {
    for mapper in [0, 1, 2, 3, 4, 7, 9, 10, 11, 34, 66, 71, 118, 119, 206] {
        let mut cartridge = common::numbered(mapper, 128, 64);
        tell(&mut cartridge, &[(0x8000, 0x82), (0x8001, 5), (0xB000, 3)]);
        assert_eq!(cartridge.background_windows(), cartridge.picture_windows());
    }
}

#[test]
fn switches_are_noted_for_each_view() {
    let mut nes = going_round();
    nes.bus_write(0x2000, 0x20);
    for (address, value, expected) in [
        (0x5115, 0x85, vec![(0xA000, 5)]),
        (0x5115, 0x85, vec![]),
        (0x5113, 2, vec![(0x6000, 2)]),
        (0x5120, 9, vec![(0x0000, 9)]),
        (0x5128, 9, vec![(0x0000, 9), (0x1000, 9)]),
        (0x5203, 9, vec![]),
        (0x5C00, 9, vec![]),
        (0x6000, 9, vec![]),
    ] {
        nes.cartridge.switches.clear();
        nes.bus_write(address, value);
        let noted = nes.cartridge.switches.iter();
        let noted: Vec<_> = noted
            .map(|it| {
                assert_eq!((it.address, it.value), (address, value));
                (it.window.start, it.window.bank)
            })
            .collect();
        assert_eq!(noted, expected, "{address:04X}");
    }
}

// Machines that draw

/// An NES with an MMC5 that goes round in a circle, with a picture on. Bank 1 to 3 of 4 KB is a
/// solid color with its number.
fn going_round() -> Nes {
    let mut program = vec![0xEA; 64 * KB];
    program[56 * KB..][..3].copy_from_slice(&[0x4C, 0x00, 0xE0]);
    program[64 * KB - 6..].copy_from_slice(&[0x00, 0xE0, 0x00, 0xE0, 0x00, 0xE0]);
    let mut shapes = vec![0; 64 * KB];
    for (at, byte) in shapes.iter_mut().enumerate() {
        let (bank, plane) = (at / (4 * KB), at >> 3 & 1);
        *byte = if bank >> plane & 1 != 0 { 0xFF } else { 0 };
    }
    let board = Board::new(MMC5).unwrap();
    let mut cartridge = Cartridge::new(board, program, shapes, Mirroring::Vertical);
    cartridge.prg_ram = vec![0; 64 * KB];
    let mut nes = Nes::new(cartridge);
    nes.run_frame(|_| false);
    nes.run_frame(|_| false);
    nes.ppu.palette = core::array::from_fn(|index| index as u8);
    nes.ppu.sprites.fill(0xFF);
    (nes.ppu.address, nes.ppu.next_address) = (0, 0);
    nes.bus_write(0x2001, 0x1E);
    nes.run_frame(|_| false);
    nes.run_frame(|_| false);
    nes
}

fn board(nes: &Nes) -> &Mmc5 {
    chip(&nes.cartridge)
}

/// Run until something is so, and say where the picture is then. `None` if it never is.
fn run_until(nes: &mut Nes, is_so: impl Fn(&Nes) -> bool) -> Option<(u16, u16)> {
    for _ in 0..3 * 29_781 {
        nes.tick();
        if is_so(nes) {
            return Some((nes.ppu.line, nes.ppu.dot));
        }
    }
    None
}

#[test]
fn sprites_and_the_background_are_drawn_with_their_own() {
    let mut nes = going_round();
    // Pieces of 4 KB: bank 2 for tall sprites in both halves, and bank 1 for the background.
    for (address, value) in [(0x5101, 1), (0x5123, 2), (0x5127, 2), (0x512B, 1)] {
        nes.bus_write(address, value);
    }
    for (number, x) in [(0, 40), (1, 200)] {
        let sprite = [99, number as u8, 0, x];
        nes.ppu.sprites[number * 4..][..4].copy_from_slice(&sprite);
    }
    nes.bus_write(0x2000, 0x20);
    nes.run_frame(|_| false);
    nes.run_frame(|_| false);
    for line in 0..240 {
        for x in 0..256 {
            let on_sprite =
                (100..116).contains(&line) && [40, 200].iter().any(|&at| (at..at + 8).contains(&x));
            // The first two tiles of the picture are read before the chip knows that it began. They
            // are from the set that the program used last, which is the background's.
            let expected = if on_sprite { 0x12 } else { 1 };
            assert_eq!(nes.ppu.picture[line * 256 + x], expected, "{x}, {line}");
        }
    }
    // While sprites are small, all are from the first set.
    nes.bus_write(0x2000, 0);
    nes.run_frame(|_| false);
    nes.run_frame(|_| false);
    assert_eq!(nes.ppu.picture[120 * 256 + 100], 2);
}

/// A program can switch the picture on where the chip doesn't hear it. Then it goes on counting
/// lines, and the background has to do with the sprites' shapes.
#[test]
fn a_picture_it_was_not_told_about_has_one_set_of_shapes() {
    let mut nes = going_round();
    for (address, value) in [(0x5101, 1), (0x5123, 2), (0x5127, 2), (0x512B, 1)] {
        nes.bus_write(address, value);
    }
    for (address, value) in [(0x2000, 0x20), (0x2001, 0), (0x2009, 0x1E)] {
        nes.bus_write(address, value);
    }
    nes.run_frame(|_| false);
    nes.run_frame(|_| false);
    assert_eq!(nes.ppu.picture[120 * 256 + 100], 2);
    assert_eq!(nes.background_windows(), nes.picture_windows());
    run_until(&mut nes, |nes| board(nes).drawing && board(nes).line == 7).unwrap();
    // What an app changes, it does hear.
    nes.poke(0x2001, 0x1E);
    assert_ne!(nes.background_windows(), nes.picture_windows());
    nes.run_frame(|_| false);
    nes.run_frame(|_| false);
    assert_eq!(nes.ppu.picture[120 * 256 + 100], 1);
    // With the picture off, they say what it would be drawn with.
    nes.bus_write(0x2001, 0);
    assert_ne!(nes.background_windows(), nes.picture_windows());
}

/// In each line there are 128 reads for the background, 32 for sprites, and 10 for the next line.
#[test]
fn it_works_out_who_reads_by_counting() {
    let mut nes = going_round();
    run_until(&mut nes, |nes| nes.ppu.line == 50 && nes.ppu.dot < 3).unwrap();
    // Three lines, as each cycle is three dots and so each line has others.
    for _ in 0..3 * 113 {
        nes.tick();
        // The chip goes by reads, which begin on even dots.
        let expected = match nes.ppu.dot {
            2..=257 | 322.. => Reader::Background,
            258..=321 => Reader::Sprites,
            _ => continue,
        };
        assert_eq!(board(&nes).reader(), expected, "dot {}", nes.ppu.dot);
    }
    nes.bus_write(0x2001, 0);
    assert_eq!(board(&nes).reader(), Reader::Program);
    // A program's reads count too, and keep it from thinking that all is quiet.
    nes.run_cycles(10);
    nes.bus_read(0x2007);
    assert_eq!(board(&nes).quiet_for, 0);
}

// Screens

#[test]
fn each_place_shows_one_of_four_things() {
    let mut nes = going_round();
    nes.ppu.screens[..KB].fill(0x11);
    nes.ppu.screens[KB..].fill(0x22);
    nes.cartridge.extra_screens.fill(0x33);
    let console = nes.ppu.screens.clone();
    nes.bus_write(0x5104, 0);
    nes.bus_write(0x5106, 37);
    nes.bus_write(0x5107, 0xFF);
    for choice in 0..=0xFF_u8 {
        nes.bus_write(0x5105, choice);
        let picks: [usize; 4] =
            core::array::from_fn(|place| usize::from(choice >> (place * 2) & 3));
        let numbers = picks.map(|it| [0, 1, 2, 4][it]);
        assert_eq!(nes.cartridge.screens(), numbers);
        for (place, pick) in (0..).zip(picks) {
            // The last is a tile everywhere, and below it colors 3 for every quarter.
            let [tile, colors] = [[0x11; 2], [0x22; 2], [0x33; 2], [37, 0xFF]][pick];
            let start = 0x2000 + place * 0x400;
            for (address, expected) in [(0, tile), (0x3BF, tile), (0x3C0, colors), (0x3EF, colors)]
            {
                let seen = nes.ppu.peek_memory(&nes.cartridge, start + address);
                assert_eq!(seen, expected, "{choice:02X} at {:04X}", start + address);
            }
        }
    }
    assert_eq!(nes.ppu.screens, console, "no memory has changed");
    for (choice, name) in [
        (0x50, Mirroring::Horizontal),
        (0x44, Mirroring::Vertical),
        (0x00, Mirroring::FirstOnly),
        (0x55, Mirroring::SecondOnly),
        (0xE4, Mirroring::Chosen),
        (0xAA, Mirroring::Chosen),
    ] {
        nes.bus_write(0x5105, choice);
        assert_eq!(nes.cartridge.mirroring(), name, "{choice:02X}");
    }
}

#[test]
fn a_screen_can_be_filled_with_one_tile() {
    let mut nes = going_round();
    // Tile 37 has one dot, in the middle of its fourth line. The colors are the fourth set.
    let shapes = std::sync::Arc::make_mut(&mut nes.cartridge.chr_rom);
    shapes[..4 * KB].fill(0);
    shapes[37 * 16 + 3] = 0x10;
    for (address, value) in [
        (0x5105, 0xFF),
        (0x5106, 37),
        (0x5107, 3),
        (0x5101, 1),
        (0x5123, 0),
    ] {
        nes.bus_write(address, value);
    }
    nes.run_frame(|_| false);
    nes.run_frame(|_| false);
    for (at, &color) in nes.ppu.picture.iter().enumerate() {
        let (x, line) = (at % 256, at / 256);
        let expected = if (x % 8, line % 8) == (3, 3) { 13 } else { 0 };
        assert_eq!(color, expected, "{x}, {line}");
    }
}

/// Point the video chip at an address, and write a byte there.
fn draw(nes: &mut Nes, address: u16, value: u8) {
    let [low, high] = address.to_le_bytes();
    nes.bus_read(0x2002);
    for (register, value) in [(0x2006, high), (0x2006, low), (0x2007, value)] {
        nes.bus_write(register, value);
    }
}

#[test]
fn a_program_draws_on_the_chips_memory_as_on_any_screen() {
    for use_for in 0..4 {
        let mut nes = going_round();
        nes.bus_write(0x2001, 0);
        nes.bus_write(0x5105, 0xE4); // First, second, its own, filled
        nes.bus_write(0x5104, use_for);
        draw(&mut nes, 0x2812, 0x42);
        draw(&mut nes, 0x2C12, 0x43);
        let is_screen = use_for < 2;
        let expected = if is_screen { 0x42 } else { 0 };
        let about = format!("use {use_for}");
        assert_eq!(nes.cartridge.extra_screens[0x12], expected, "{about}");
        nes.cartridge.extra_screens[0x13] = 0x44;
        let seen = nes.ppu.peek_memory(&nes.cartridge, 0x2813);
        assert_eq!(seen, if is_screen { 0x44 } else { 0 }, "{about}");
        assert_eq!(nes.ppu.peek_memory(&nes.cartridge, 0x2C12), 0, "{about}");
    }
}

// The chip's own memory

/// A program reads and writes it in some of its uses, and in some only while a picture is drawn.
#[test]
fn what_its_memory_is_for_decides_who_reaches_it() {
    for use_for in 0..4 {
        for drawing in [false, true] {
            let mut nes = going_round();
            run_until(&mut nes, |nes| board(nes).drawing == drawing).unwrap();
            nes.cartridge.extra_screens.fill(0x77);
            nes.bus_write(0x5104, 0xFC | use_for);
            nes.bus = 0x12;
            let about = format!("use {use_for}, drawing {drawing}");
            let reads = if use_for >= 2 { 0x77 } else { 0x12 };
            assert_eq!(nes.peek(0x5FFF), reads, "{about}");
            assert_eq!(nes.bus_read(0x5FFF), reads, "{about}");
            nes.bus_write(0x5FFF, 0x42);
            let holds = match (use_for, drawing) {
                (2, _) | (0 | 1, true) => 0x42,
                // Too early or too late, and what was there is lost.
                (0 | 1, false) => 0,
                _ => 0x77,
            };
            assert_eq!(nes.cartridge.extra_screens[0x3FF], holds, "{about}");
            // An app can look at it and change it at any time.
            assert!(nes.cartridge.poke(0x5FFF, 0x99));
            assert_eq!(nes.cartridge.extra_screens[0x3FF], 0x99, "{about}");
        }
    }
}

#[test]
fn a_program_can_run_from_its_memory() {
    let mut program = vec![0xEA; 32 * KB];
    let code = [
        0xA9, 0x02, 0x8D, 0x04, 0x51, // LDA #2, STA $5104: for data
        0xA9, 0xE8, 0x8D, 0x00, 0x5C, // LDA #$E8, STA $5C00: INX
        0xA9, 0x60, 0x8D, 0x01, 0x5C, // LDA #$60, STA $5C01: RTS
        0x20, 0x00, 0x5C, // JSR $5C00
        0x4C, 0x12, 0xE0, // JMP to itself
    ];
    program[24 * KB..][..code.len()].copy_from_slice(&code);
    program[32 * KB - 4..][..2].copy_from_slice(&[0x00, 0xE0]);
    let board = Board::new(MMC5).unwrap();
    let mut nes = Nes::new(Cartridge::new(board, program, vec![], Mirroring::Vertical));
    let mut debugger = Debugger::default();
    debugger.add(Breakpoint::new(0x5C00, When::Run));
    debugger.run(&mut nes, 1_000);
    assert_eq!(nes.cpu.pc, 0x5C00);
    assert_eq!([nes.peek(0x5C00), nes.peek(0x5C01)], [0xE8, 0x60]);
    assert_eq!(nes.bank_at(0x5C00), None);
    assert_eq!(nes.region_at(0x5C00).unwrap().name, "The chip's own memory");
    let x = nes.cpu.x;
    nes.run_cycles(20);
    assert_eq!((nes.cpu.pc & 0xFFF0, nes.cpu.x), (0xE010, x + 1));
}

#[test]
fn the_map_of_memory_names_the_chip() {
    let nes = going_round();
    for (address, name) in [
        (0x4FFF, "Nothing in this cartridge"),
        (0x5000, "The cartridge's chip"),
        (0x5BFF, "The cartridge's chip"),
        (0x5C00, "The chip's own memory"),
        (0x6000, "Cartridge memory"),
    ] {
        assert_eq!(nes.region_at(address).unwrap().name, name, "{address:04X}");
    }
}

// The line

/// Every line, in two pictures or more, with the program moving the video chip's address between
/// pictures and without.
#[test]
fn it_interrupts_at_the_line_a_program_asks_for() {
    let mut dots = std::collections::BTreeSet::new();
    for moves in [false, true] {
        let mut nes = going_round();
        nes.bus_write(0x5204, 0x80);
        for target in 0..=0xFF {
            nes.bus_write(0x5203, target);
            let pictures = if matches!(target, 1 | 2 | 120 | 239) {
                4
            } else {
                1
            };
            for picture in 0..pictures {
                let about = format!("line {target}, picture {picture}, moves {moves}");
                let is_done = |nes: &Nes| nes.cartridge.interrupting() || nes.ppu.line == 245;
                let found = run_until(&mut nes, is_done).unwrap();
                if !(1..240).contains(&target) {
                    assert!(!nes.cartridge.interrupting(), "{about}");
                } else {
                    // The chip hears that a line began by its second read, which is at dot 4. The
                    // processor gets to see it in the cycle that it is in by then.
                    assert_eq!(found.0, target.into(), "{about}");
                    assert!((4..=6).contains(&found.1), "{about}: dot {}", found.1);
                    dots.insert(found.1);
                    assert!(nes.cpu.irq && board(&nes).line == target, "{about}");
                    assert_eq!(nes.bus_read(0x5204), 0xC0, "{about}");
                    assert!(!nes.cartridge.interrupting(), "{about}");
                    run_until(&mut nes, |nes| nes.ppu.line == 245).unwrap();
                }
                if moves {
                    nes.bus_read(0x2002);
                    for (register, value) in
                        [(0x2006, 0x21), (0x2006, 0x08), (0x2005, 0), (0x2005, 0)]
                    {
                        nes.bus_write(register, value);
                    }
                }
                run_until(&mut nes, |nes| nes.ppu.line == 250).unwrap();
            }
        }
    }
    assert_eq!(dots.len(), 3, "a cycle can end at any of the three");
}

#[test]
fn it_knows_when_a_picture_is_drawn() {
    let mut nes = going_round();
    run_until(&mut nes, |nes| !board(nes).drawing).unwrap();
    for _ in 0..3 {
        let (line, dot) = run_until(&mut nes, |nes| board(nes).drawing).unwrap();
        assert!(
            line == 0 && (4..=6).contains(&dot),
            "line {line}, dot {dot}"
        );
        assert_eq!((board(&nes).line, nes.peek(0x5204)), (0, 0x40));
        let (line, _) = run_until(&mut nes, |nes| !board(nes).drawing).unwrap();
        assert_eq!(line, 240);
        assert_eq!(nes.peek(0x5204), 0);
    }
}

#[test]
fn each_way_a_picture_can_end() {
    let halfway = || {
        let mut nes = going_round();
        run_until(&mut nes, |nes| nes.ppu.line == 100 && nes.ppu.dot > 20).unwrap();
        chip_mut(&mut nes.cartridge).interrupting = true;
        assert!(board(&nes).drawing);
        nes
    };
    let state = |nes: &Nes| (board(nes).drawing, board(nes).interrupting);

    // Switching off the sprites or the background isn't enough.
    for value in [0x08, 0x10] {
        let mut nes = halfway();
        nes.bus_write(0x2001, value);
        assert_eq!(state(&nes), (true, true));
    }
    let mut nes = halfway();
    nes.bus_write(0x2001, 0xE7);
    assert_eq!(state(&nes), (false, true), "what it asked for still waits");
    // Switched on again, it starts counting from the next line that it sees, as for a new picture.
    nes.bus_write(0x2001, 0x1E);
    let (line, _) = run_until(&mut nes, |nes| board(nes).drawing).unwrap();
    assert!((101..=102).contains(&line), "{line}");
    assert_eq!((board(&nes).line, state(&nes)), (0, (true, false)));

    // It only hears the real address, and then finds out by itself after three cycles.
    let mut nes = halfway();
    nes.bus_write(0x2009, 0);
    assert_eq!(state(&nes), (true, true));
    nes.run_cycles(4);
    assert_eq!(state(&nes), (false, true));

    // The processor reads this when the picture has ended and the video chip interrupts.
    for address in [0xFFFA, 0xFFFB] {
        let mut nes = halfway();
        nes.peek(address);
        assert_eq!(state(&nes), (true, true), "looking doesn't count");
        nes.bus_read(address);
        assert_eq!(state(&nes), (false, false));
        assert_eq!(board(&nes).line, 0);
    }
    let mut nes = halfway();
    nes.bus_read(0xFFFC);
    assert_eq!(state(&nes), (true, true));
}

/// The console never draws that many, but something else on the wires could look like it.
#[test]
fn a_picture_has_no_more_than_240_lines() {
    let mut cartridge = largest();
    let line = |cartridge: &mut Cartridge| {
        for address in [0x2000, 0x2000, 0x2000, 0x23C0, 0x0000, 0x0008] {
            cartridge.picture_read_begins(address);
        }
    };
    tell(&mut cartridge, &[(0x5203, 239), (0x5204, 0x80)]);
    for number in 0..240 {
        assert!(!cartridge.interrupting());
        line(&mut cartridge);
        assert_eq!(
            (chip(&cartridge).drawing, chip(&cartridge).line),
            (true, number)
        );
    }
    assert!(cartridge.interrupting());
    tell(&mut cartridge, &[(0x5203, 240)]);
    line(&mut cartridge);
    assert!(!chip(&cartridge).drawing && !cartridge.interrupting());
    line(&mut cartridge);
    assert_eq!((chip(&cartridge).drawing, chip(&cartridge).line), (true, 0));
}

#[test]
fn it_asks_only_while_it_may_and_waits_otherwise() {
    let mut nes = going_round();
    nes.bus_write(0x5203, 50);
    run_until(&mut nes, |nes| nes.ppu.line == 60).unwrap();
    assert!(board(&nes).interrupting && !nes.cartridge.interrupting());
    nes.bus_write(0x5204, 0x7F);
    assert!(!nes.cartridge.interrupting());
    nes.bus_write(0x5204, 0x80);
    assert!(nes.cartridge.interrupting(), "it was waiting");
    // If nobody answers, it goes on until the next picture begins.
    run_until(&mut nes, |nes| !board(nes).drawing).unwrap();
    nes.run_cycles(1_000);
    assert!(nes.cartridge.interrupting());
    run_until(&mut nes, |nes| board(nes).drawing).unwrap();
    assert!(!nes.cartridge.interrupting());
    run_until(&mut nes, |nes| nes.cartridge.interrupting()).unwrap();
    assert_eq!(board(&nes).line, 50);
}

/// Moving the video chip's address isn't a read, and neither is anything that an app does.
#[test]
fn looking_does_not_disturb_the_count() {
    let mut nes = going_round();
    nes.bus_write(0x5203, 200);
    nes.bus_write(0x5204, 0x80);
    let mut looked_at = nes.clone();
    for _ in 0..29_781 / 7 {
        for it in [&mut nes, &mut looked_at] {
            it.run_cycles(7);
        }
        for address in (0x2000..=0xFFFF)
            .step_by(0x101)
            .chain([0x5204, 0xFFFA, 0x2007])
        {
            looked_at.peek(address);
        }
        looked_at.ppu.peek_memory(&looked_at.cartridge, 0x2000);
        looked_at.ppu.peek_memory(&looked_at.cartridge, 0x0FF0);
        looked_at.cartridge.background_windows();
    }
    assert!(board(&nes).interrupting);
    assert!(looked_at == nes);

    let mut nes = going_round();
    nes.bus_write(0x2001, 0);
    nes.bus_read(0x2002);
    for _ in 0..8 {
        nes.bus_write(0x2006, 0x20);
        nes.bus_write(0x2006, 0x00);
    }
    assert!(!board(&nes).drawing);
}

/// What a debugger needs, to say which instruction changed something.
#[test]
fn it_says_which_reads_change_what() {
    let nes = going_round();
    for (read, shown, expected) in [
        (0x5204, 0x5204, true),
        (0xFFFA, 0x5204, true),
        (0xFFFB, 0x5204, true),
        (0xFFFC, 0x5204, false),
        (0x5205, 0x5205, false),
        (0x5204, 0x5205, false),
    ] {
        assert_eq!(
            nes.read_changes(read, shown),
            expected,
            "{read:04X}, {shown:04X}"
        );
    }
    assert!(!common::running(&[0x4C, 0x00, 0x80]).read_changes(0x5204, 0x5204));
    let mut nes = nes;
    nes.bus_write(0x5104, 2);
    assert!(nes.shows_writes(0x5C00) && !nes.shows_writes(0x5204));
}

// Multiplying

#[test]
fn it_multiplies_any_two_bytes() {
    let mut cartridge = largest();
    for (first, second) in (0..=0xFFFF_u16).map(|both| (both >> 8, both & 0xFF)) {
        tell(
            &mut cartridge,
            &[(0x5205, first as u8), (0x5206, second as u8)],
        );
        let product = [0x5205, 0x5206].map(|address| cartridge.peek(address).unwrap());
        assert_eq!(
            u16::from_le_bytes(product),
            first * second,
            "{first} × {second}"
        );
    }
}

// Registers

#[test]
fn it_says_what_each_register_holds() {
    let keeps = [
        (0x5100, 0x03),
        (0x5101, 0x03),
        (0x5102, 0x03),
        (0x5103, 0x03),
        (0x5104, 0x03),
        (0x5105, 0xFF),
        (0x5106, 0xFF),
        (0x5107, 0x03),
        (0x5113, 0x0F),
        (0x5130, 0x03),
        (0x5200, 0xFF),
        (0x5201, 0xFF),
        (0x5202, 0xFF),
        (0x5203, 0xFF),
        (0x5204, 0x80),
        (0x5205, 0xFF),
        (0x5206, 0xFF),
    ];
    let whole = (0x5114..=0x5117)
        .chain(0x5120..=0x512B)
        .map(|address| (address, 0xFF));
    for (address, bits) in keeps.into_iter().chain(whole) {
        for value in [0xFF, 0x00, 0x55, 0xAA] {
            let mut nes = going_round();
            nes.bus_write(address, value);
            let about = format!("{address:04X} told {value:02X}");
            assert_eq!(
                nes.cartridge.board.register_at(address),
                Some(value & bits),
                "{about}"
            );
            let register = nes.register_at(address).unwrap();
            assert_eq!(register.stored, Some(value & bits), "{about}");
            let answers = match address {
                0x5204 => 0xC0,
                0x5205 | 0x5206 => 0xFF,
                _ => 0,
            };
            let reads = (answers != 0).then(|| nes.peek(address));
            assert_eq!(
                (register.answers, register.reads),
                (answers, reads),
                "{about}"
            );
            // An app can set it without a program.
            let mut poked = going_round();
            poked.poke(address, value);
            assert_eq!(poked.cartridge.board, nes.cartridge.board, "{about}");
        }
    }
    let nes = going_round();
    for address in [
        0x5108, 0x5112, 0x5118, 0x511F, 0x512C, 0x512F, 0x5131, 0x5C00, 0x8000,
    ] {
        assert_eq!(
            nes.cartridge.board.register_at(address),
            None,
            "{address:04X}"
        );
        assert_eq!(nes.register_at(address), None, "{address:04X}");
    }
    let other = common::running(&[0x4C, 0x00, 0x80]);
    assert_eq!(other.register_at(0x5204), None::<Register>);
}

// The switches on the console

#[test]
fn the_reset_button_puts_some_of_it_back() {
    let mut nes = going_round();
    for address in (0x5100..=0x5107)
        .chain(0x5113..=0x5117)
        .chain(0x5120..=0x5130)
        .chain(0x5200..=0x5206)
    {
        nes.bus_write(address, 0x85);
    }
    chip_mut(&mut nes.cartridge).interrupting = true;
    nes.reset();
    let it = |address| nes.cartridge.board.register_at(address);
    // Enough for a program to start and find its memory safe.
    for (address, value) in [
        (0x5100, 3),
        (0x5102, 1),
        (0x5103, 2),
        (0x5104, 3),
        (0x5117, 0xFF),
        (0x5130, 0),
        (0x5200, 0),
        (0x5201, 0),
        (0x5204, 0),
    ] {
        assert_eq!(it(address), Some(value), "{address:04X}");
    }
    for (address, value) in [
        (0x5101, 1),
        (0x5105, 0x85),
        (0x5114, 0x85),
        (0x5120, 0x85),
        (0x5202, 0x85),
        (0x5203, 0x85),
    ] {
        assert_eq!(it(address), Some(value), "{address:04X}");
    }
    assert!(!nes.cartridge.interrupting());
    nes.run_cycles(8);
    assert_eq!(nes.cpu.pc & 0xFFF0, 0xE000, "the program starts");
}

#[test]
fn switching_off_forgets_all_but_what_the_battery_keeps() {
    let mut nes = going_round();
    for (address, value) in [
        (0x5104, 2),
        (0x5C00, 9),
        (0x5102, 2),
        (0x5103, 1),
        (0x6000, 9),
        (0x5117, 0x80),
    ] {
        nes.bus_write(address, value);
    }
    let mut with_battery = nes.clone();
    with_battery.cartridge.battery = true;
    for (nes, kept) in [(&mut nes, 0), (&mut with_battery, 9)] {
        nes.switch_off_and_on();
        assert_eq!(nes.cartridge.board, Board::new(MMC5).unwrap());
        assert_eq!(nes.cartridge.extra_screens, [0; KB]);
        assert_eq!(nes.peek(0x6000), kept);
    }
}

#[test]
fn going_back_in_time_takes_the_chip_along() {
    let mut nes = going_round();
    nes.bus_write(0x5104, 2);
    nes.bus_write(0x5203, 120);
    let (mut debugger, mut history) = (Debugger::default(), History::default());
    history.every = 10_000;
    let mut earlier = Vec::new();
    nes.step_instruction();
    for _ in 0..300 {
        earlier.push(nes.cartridge.clone());
        // Its program is one instruction of three cycles.
        history.run(&mut debugger, &mut nes, 3 * 50);
    }
    for cartridge in earlier.iter().rev() {
        assert_eq!(history.back(&mut debugger, &mut nes, 50), 50);
        assert!(nes.cartridge == *cartridge);
    }
}

// Apps can put anything in any field.

#[test]
fn it_goes_on_whatever_is_in_it() {
    let survives = |change: &dyn Fn(&mut Nes)| {
        let mut nes = going_round();
        nes.bus_write(0x2000, 0x20);
        change(&mut nes);
        nes.run_cycles(40_000);
        for address in 0x5000..=0xFFFF {
            nes.peek(address);
            nes.cartridge.write(address, 0xA5, 0);
        }
        nes.cartridge.background_windows();
        nes.cartridge.program_windows();
        nes.run_cycles(40_000);
    };
    for value in [0, 1, 3, 4, 127, 128, 255] {
        survives(&|nes| {
            let chip = chip_mut(&mut nes.cartridge);
            (chip.program_mode, chip.picture_mode, chip.extra_mode) = (value, value, value);
            (chip.same, chip.quiet_for, chip.line, chip.fill_colors) = (value, value, value, value);
            (chip.program_banks, chip.picture_banks) = ([value; 5], [u16::from(value) * 257; 12]);
            chip.reads = u16::from(value) * 257;
        });
    }
    survives(&|nes| nes.cartridge.extra_screens = vec![]);
    survives(&|nes| nes.cartridge.extra_screens = vec![0; 3]);
    survives(&|nes| nes.cartridge.prg_ram = vec![0; 5]);
    survives(&|nes| nes.cartridge.prg_ram = vec![0; 40 * KB]);
    survives(&|nes| nes.cartridge.prg_rom = Default::default());
    survives(&|nes| nes.cartridge.chr_rom = Default::default());
    survives(&|nes| nes.cartridge.wiring = Mirroring::FourScreens);
}

#[test]
fn banks_are_listed_in_the_smallest_size() {
    let cartridge = largest();
    assert_eq!(cartridge.board.program_bank_size(), 8 * KB);
    assert_eq!(cartridge.board.picture_bank_size(), KB);
    assert_eq!(cartridge.program_banks(), 128);
    assert_eq!(banks(&cartridge.picture_windows()).len(), 8);
}
