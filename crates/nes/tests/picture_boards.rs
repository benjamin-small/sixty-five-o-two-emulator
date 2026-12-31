//! Boards that do more to the picture than choose banks.

mod common;

use common::{numbered, picture_banks, program_banks};
use emu6502_nes::cartridge::{Board, Cartridge, Chip, Mirroring};
use emu6502_nes::machine::Machine;
use emu6502_nes::Nes;

const MMC2: u16 = 9;
const MMC4: u16 = 10;
const TXSROM: u16 = 118;
const TQROM: u16 = 119;

/// Tell an MMC2 or MMC4 its four banks of shapes: the left half's two, then the
/// right's.
fn choose_shapes(cartridge: &mut Cartridge, banks: [u8; 4]) {
    for (register, bank) in banks.into_iter().enumerate() {
        cartridge.write(0xB000 + register as u16 * 0x1000, bank, 0);
    }
}

#[test]
fn mmc2_and_mmc4_switch_program_banks_of_their_own_size() {
    let mut mmc2 = numbered(MMC2, 128, 128);
    assert_eq!(mmc2.board.name(), "MMC2");
    mmc2.write(0xAFFF, 0xF5, 0);
    assert_eq!(program_banks(&mmc2), [5, 13, 14, 15]);
    let mut mmc4 = numbered(MMC4, 256, 128);
    assert_eq!(mmc4.board.name(), "MMC4");
    mmc4.write(0xA000, 0xF5, 0);
    assert_eq!(program_banks(&mmc4), [5, 15]);
    for mut cartridge in [mmc2, mmc4] {
        let was = cartridge.board.clone();
        cartridge.write(0x9FFF, 1, 0);
        assert_eq!(cartridge.board, was, "nothing listens below $A000");
        assert_eq!(cartridge.mirroring(), Mirroring::Vertical, "as wired");
        cartridge.write(0xF000, 1, 0);
        assert_eq!(cartridge.mirroring(), Mirroring::Horizontal);
        cartridge.write(0xFFFF, 0, 0);
        assert_eq!(cartridge.mirroring(), Mirroring::Vertical);
    }
}

#[test]
fn only_certain_addresses_switch_the_shapes() {
    for (mapper, left_ends) in [(MMC2, 0), (MMC4, 7)] {
        let mut cartridge = numbered(mapper, 128, 128);
        choose_shapes(&mut cartridge, [0xE1, 2, 3, 4]);
        assert_eq!(picture_banks(&cartridge), [2, 4], "the second of each");
        for address in 0..0x4000 {
            // Whichever was picked before, or nothing would show that it listened.
            for second in [false, true] {
                if let Board::Mmc2(chip) | Board::Mmc4(chip) = &mut cartridge.board {
                    chip.second = [second; 2];
                }
                let mut expected = if second { [2, 4] } else { [1, 3] };
                match address {
                    0x0FD8..=0x0FDF if address - 0x0FD8 <= left_ends => expected[0] = 1,
                    0x0FE8..=0x0FEF if address - 0x0FE8 <= left_ends => expected[0] = 2,
                    0x1FD8..=0x1FDF => expected[1] = 3,
                    0x1FE8..=0x1FEF => expected[1] = 4,
                    _ => {}
                }
                cartridge.picture_was_read(address);
                let about = format!("mapper {mapper}, {address:04X} after {second}");
                assert_eq!(picture_banks(&cartridge), expected, "{about}");
            }
        }
        assert!(cartridge.switches.is_empty(), "no instruction did it");
    }
}

/// A console that shows one row of the background, drawn with the shapes in
/// `$0000` or `$1000`. Shape `$FD` is in column 5, and `$FE` in column 10. Each
/// bank is a solid color with the bank's number.
fn drawing(mapper: u16, right_half: bool) -> Nes {
    let mut program = vec![0xEA; 0x20000];
    // Every bank goes round in a loop, whichever is in view.
    for bank in program.chunks_mut(0x2000) {
        bank[..3].copy_from_slice(&[0x4C, 0x00, 0xE0]);
        bank[0x1FFA..].copy_from_slice(&[0x00, 0xE0, 0x00, 0xE0, 0x00, 0xE0]);
    }
    let mut shapes = vec![0; 0x20000];
    for (bank, bytes) in shapes.chunks_mut(0x1000).enumerate().take(4) {
        for (at, byte) in bytes.iter_mut().enumerate() {
            let plane = at >> 3 & 1;
            *byte = if bank >> plane & 1 != 0 { 0xFF } else { 0 };
        }
    }
    let board = Board::new(mapper).unwrap();
    let mut cartridge = Cartridge::new(board, program, shapes, Mirroring::Vertical);
    let banks = if right_half {
        [0, 0, 1, 2]
    } else {
        [1, 2, 0, 0]
    };
    choose_shapes(&mut cartridge, banks);
    let mut nes = Nes::new(cartridge);
    nes.run_frame(|_| false);
    nes.run_frame(|_| false);
    nes.ppu.screens.fill(0);
    nes.ppu.screens[32 * 2 + 5] = 0xFD;
    nes.ppu.screens[32 * 2 + 10] = 0xFE;
    nes.ppu.palette = core::array::from_fn(|index| index as u8);
    nes.ppu.sprites.fill(0xFF);
    (nes.ppu.address, nes.ppu.next_address) = (0, 0);
    nes.poke(0x2000, if right_half { 0x10 } else { 0 });
    nes.poke(0x2001, 0x0A);
    nes.run_frame(|_| false);
    nes.run_frame(|_| false);
    nes
}

/// The color in the middle of each column, in one line of the picture.
fn columns(nes: &Nes, line: usize) -> Vec<u8> {
    (0..32)
        .map(|column| nes.ppu.picture[line * 256 + column * 8 + 4])
        .collect()
}

#[test]
fn a_shape_that_switches_banks_is_drawn_from_the_old_one() {
    let switched: Vec<u8> = (0..32)
        .map(|column| if (6..=10).contains(&column) { 1 } else { 2 })
        .collect();
    let not_switched = vec![2; 32];
    for (mapper, right_half) in [(MMC2, false), (MMC2, true), (MMC4, false), (MMC4, true)] {
        let nes = drawing(mapper, right_half);
        for row in 0..8 {
            // MMC2 only listens for the first row of the left half's.
            let expected = if mapper == MMC2 && !right_half && row > 0 {
                &not_switched
            } else {
                &switched
            };
            let about = format!("mapper {mapper}, right {right_half}, row {row}");
            assert_eq!(&columns(&nes, 16 + row), expected, "{about}");
        }
    }
}

#[test]
fn looking_at_shapes_does_not_switch_them() {
    let mut nes = drawing(MMC4, false);
    let was = nes.cartridge.clone();
    for address in 0..0x3000 {
        nes.ppu.peek_memory(&nes.cartridge, address);
    }
    assert_eq!(nes.cartridge, was);
    // A program reading them through the video chip does.
    nes.poke(0x2001, 0);
    nes.ppu.address = 0x0FD8;
    nes.bus_read(0x2007);
    assert_eq!(picture_banks(&nes.cartridge)[0], 1);
}

#[test]
fn every_arrangement_says_which_screen_is_where() {
    for (wiring, screens) in [
        (Mirroring::Horizontal, [0, 0, 1, 1]),
        (Mirroring::Vertical, [0, 1, 0, 1]),
        (Mirroring::FirstOnly, [0, 0, 0, 0]),
        (Mirroring::SecondOnly, [1, 1, 1, 1]),
        (Mirroring::FourScreens, [0, 1, 2, 3]),
    ] {
        let board = Board::new(0).unwrap();
        let cartridge = Cartridge::new(board, vec![0; 0x8000], vec![0; 0x2000], wiring);
        assert_eq!(cartridge.screens(), screens, "{wiring:?}");
        assert_eq!(cartridge.mirroring(), wiring);
    }
}

/// Give an MMC3, or a board with one, a bank number.
fn set_bank(cartridge: &mut Cartridge, select: u8, bank: u8) {
    cartridge.write(0x8000, select, 0);
    cartridge.write(0x8001, bank, 0);
}

#[test]
fn txsrom_picks_a_screen_with_each_bank() {
    let mut cartridge = numbered(TXSROM, 128, 128);
    assert_eq!(cartridge.board.name(), "TxSROM");
    // With the small windows first, there is one for each place.
    for (register, screen) in [(2, 0), (3, 1), (4, 1), (5, 0)] {
        set_bank(&mut cartridge, 0x80 | register, screen << 7 | register);
    }
    assert_eq!(cartridge.screens(), [0, 1, 1, 0]);
    assert_eq!(cartridge.mirroring(), Mirroring::Chosen);
    assert_eq!(picture_banks(&cartridge)[..4], [2, 3, 4, 5]);
    // The MMC3's own way isn't wired to anything.
    cartridge.write(0xA000, 1, 0);
    assert_eq!(cartridge.screens(), [0, 1, 1, 0]);
    // With the large ones first, each does two.
    set_bank(&mut cartridge, 0, 0x00);
    set_bank(&mut cartridge, 1, 0x82);
    assert_eq!(cartridge.screens(), [0, 0, 1, 1]);
    assert_eq!(
        cartridge.mirroring(),
        Mirroring::Horizontal,
        "it has a name"
    );

    // What is drawn follows.
    set_bank(&mut cartridge, 0x82, 0x80);
    let mut nes = Nes::new(cartridge);
    (nes.ppu.screens[0], nes.ppu.screens[0x400]) = (0xAA, 0xBB);
    let screens = nes.cartridge.screens();
    for (place, screen) in screens.into_iter().enumerate() {
        let seen = nes
            .ppu
            .peek_memory(&nes.cartridge, 0x2000 + place as u16 * 0x400);
        assert_eq!(seen, [0xAA, 0xBB][screen as usize], "place {place}");
    }
}

#[test]
fn txsrom_picks_other_screens_for_the_second_time_around() {
    // The screens show again from $3000. The chip answers there with the banks
    // of the other four windows.
    let mut cartridge = numbered(TXSROM, 128, 128);
    set_bank(&mut cartridge, 0, 0x00);
    set_bank(&mut cartridge, 2, 0x80);
    let mut nes = Nes::new(cartridge);
    assert_eq!(nes.cartridge.screens(), [0; 4]);
    nes.ppu.poke_memory(&mut nes.cartridge, 0x2000, 0xAA);
    nes.ppu.poke_memory(&mut nes.cartridge, 0x3000, 0xBB);
    assert_eq!((nes.ppu.screens[0], nes.ppu.screens[0x400]), (0xAA, 0xBB));
    let seen = [0x2000, 0x3000].map(|address| nes.ppu.peek_memory(&nes.cartridge, address));
    assert_eq!(seen, [0xAA, 0xBB]);
    // On other boards the second time is the same as the first.
    let mut nes = Nes::new(numbered(4, 128, 128));
    nes.ppu.poke_memory(&mut nes.cartridge, 0x2400, 0xCC);
    assert_eq!(nes.ppu.peek_memory(&nes.cartridge, 0x3400), 0xCC);
}

#[test]
fn tqrom_shows_rom_and_memory_at_once() {
    let mut cartridge = numbered(TQROM, 128, 64);
    assert_eq!(cartridge.board.name(), "TQROM");
    assert_eq!(cartridge.chr_ram.len(), 0x2000);
    set_bank(&mut cartridge, 2, 0x21);
    set_bank(&mut cartridge, 3, 0x43);
    let windows = cartridge.picture_windows();
    let describe = |at: usize| (windows[at].chip, windows[at].bank, windows[at].offset);
    assert_eq!(describe(4), (Chip::PictureRom, 0x21, 0x8400));
    assert_eq!(describe(5), (Chip::PictureRam, 3, 0x0C00));
    cartridge.write_picture(0x1005, 0x99);
    cartridge.write_picture(0x1405, 0x99);
    assert_eq!(cartridge.picture_byte(0x1005), 0x21, "ROM can't change");
    assert_eq!(cartridge.picture_byte(0x1405), 0x99);
    assert_eq!(cartridge.chr_ram[0x0C05], 0x99);
    // The same byte, wherever it is in view.
    set_bank(&mut cartridge, 4, 0x4B);
    assert_eq!(cartridge.picture_byte(0x1805), 0x99);
    // Going from one chip to the other is a switch too.
    cartridge.write(0x8000, 3, 0);
    let changed = cartridge.write(0x8001, 0x03, 0);
    assert_eq!(changed.len(), 1);
    let (was, now) = changed[0];
    assert_eq!((was.chip, was.bank), (Chip::PictureRam, 3));
    assert_eq!((now.chip, now.bank), (Chip::PictureRom, 3));
}

#[test]
fn tqrom_files_do_not_mention_its_memory() {
    let mut file = vec![0; 16 + 0x8000 + 0x10000];
    file[..8].copy_from_slice(&[b'N', b'E', b'S', 0x1A, 2, 8, 0x70, 0x70]);
    let cartridge = Cartridge::from_file(&file).unwrap();
    assert_eq!(cartridge.board.mapper(), TQROM);
    assert_eq!(
        (cartridge.chr_rom.len(), cartridge.chr_ram.len()),
        (0x10000, 0x2000)
    );
}

#[test]
fn boards_with_an_mmc3_still_count_lines() {
    for mapper in [4, TXSROM, TQROM] {
        let mut cartridge = numbered(mapper, 128, 64);
        cartridge.write(0xC000, 0, 0);
        cartridge.write(0xC001, 0, 0);
        cartridge.write(0xE001, 0, 0);
        cartridge.hear_picture_address(0x0000, 0);
        cartridge.hear_picture_address(0x1000, 100);
        assert!(cartridge.interrupting(), "mapper {mapper}");
        // And its extra memory can be locked.
        cartridge.prg_ram = vec![0; 0x2000];
        cartridge.write(0xA001, 0xC0, 0);
        cartridge.write(0x6000, 1, 0);
        assert_eq!(cartridge.peek(0x6000), Some(0), "mapper {mapper}");
        cartridge.write(0xA001, 0x00, 0);
        assert_eq!(cartridge.peek(0x6000), None, "mapper {mapper}");
    }
}
