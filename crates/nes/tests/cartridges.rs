//! Cartridge files, and the hardware in cartridges.

mod common;

use common::{numbered, picture_banks, program_banks};
use emu6502_nes::cartridge::{Board, Cartridge, Chip, FileError, Mirroring};
use emu6502_nes::machine::{Breakpoint, Debugger, Machine, Pause, When};
use emu6502_nes::Nes;

const KB: usize = 1024;

fn file(header: [u8; 12], contents: usize) -> Vec<u8> {
    let mut file = b"NES\x1A".to_vec();
    file.extend(header);
    file.extend((0..contents).map(|at| (at / 0x2000) as u8));
    file
}

const PLAIN: [u8; 12] = [2, 1, 0x01, 0, 0, 0, 0, 0, 0, 0, 0, 0];

#[test]
fn reads_a_plain_file() {
    let cartridge = Cartridge::from_file(&file(PLAIN, 0xA000)).unwrap();
    assert_eq!(cartridge.board, Board::Nrom);
    assert_eq!(cartridge.wiring, Mirroring::Vertical);
    assert_eq!(
        (cartridge.prg_rom.len(), cartridge.chr_rom.len()),
        (0x8000, 0x2000)
    );
    assert_eq!(
        (cartridge.peek(0xE000), cartridge.picture_byte(0)),
        (Some(3), 4)
    );
    assert!(!cartridge.battery);
}

#[test]
fn reads_the_newer_format() {
    // Mapper 1, a battery behind 8 KB, and 8 KB of memory for shapes.
    let header = [8, 0, 0x12, 0x08, 0, 0, 0x70, 0x07, 0, 0, 0, 0];
    let cartridge = Cartridge::from_file(&file(header, 0x20000)).unwrap();
    assert_eq!(cartridge.board.name(), "MMC1");
    assert!(cartridge.battery);
    assert_eq!(
        (cartridge.prg_ram.len(), cartridge.chr_ram.len()),
        (0x2000, 0x2000)
    );
}

#[test]
fn ignores_names_that_old_tools_wrote_over_the_header() {
    let mut header = [
        2, 1, 0x00, b'D', b'i', b's', b'k', b'D', b'u', b'd', b'e', b'!',
    ];
    assert_eq!(
        Cartridge::from_file(&file(header, 0xA000)).unwrap().board,
        Board::Nrom
    );
    header[2] = 0x20;
    let board = Cartridge::from_file(&file(header, 0xA000)).unwrap().board;
    assert_eq!(board.mapper(), 2);
}

#[test]
fn refuses_what_it_cannot_run_and_says_why() {
    let error = |file: &[u8]| Cartridge::from_file(file).unwrap_err();
    assert_eq!(error(b"NES"), FileError::NotACartridge);
    assert_eq!(error(&[0; 64]), FileError::NotACartridge);
    let short = error(&file(PLAIN, 0x9FFF));
    assert_eq!(
        short,
        FileError::TooShort {
            expected: 0xA010,
            actual: 0xA00F
        }
    );
    assert_eq!(
        short.to_string(),
        "it is cut short: it should have 40976 bytes and has 40975"
    );
    let mut header = PLAIN;
    header[0] = 0;
    assert_eq!(error(&file(header, 0x2000)), FileError::NoProgram);
    header = PLAIN;
    header[2] = 0xD0;
    assert_eq!(
        error(&file(header, 0xA000)).to_string(),
        "its cartridge has a board that isn't emulated yet (mapper 13)"
    );
}

#[test]
fn refuses_sizes_that_no_computer_could_hold() {
    // In the newer format, a size can be 1, 3, 5 or 7 times a power of two.
    for (program, shapes) in [(0xFF, 1), (1, 0xFF), (0xFF, 0xFF), (0xFC, 0xFC)] {
        let mut header = [0; 12];
        (header[0], header[1], header[3]) = (program, shapes, 0x08);
        header[5] = if program > 1 { 0x0F } else { 0 } | if shapes > 1 { 0xF0 } else { 0 };
        assert_eq!(
            Cartridge::from_file(&file(header, 0xA000)).unwrap_err(),
            FileError::ImpossibleSize,
            "{program:02X} {shapes:02X}"
        );
    }
    // One that is only longer than the file is an ordinary short file.
    let mut header = [0; 12];
    (header[0], header[3], header[5]) = (20 << 2, 0x08, 0x0F);
    assert_eq!(
        Cartridge::from_file(&file(header, 0xA000)).unwrap_err(),
        FileError::TooShort {
            expected: 16 + (1 << 20),
            actual: 16 + 0xA000
        }
    );
}

#[test]
fn survives_any_header() {
    for byte in 0..12 {
        for value in 0..=255 {
            for newer in [0, 8] {
                let mut header = PLAIN;
                header[3] = newer;
                header[byte] = value;
                if let Ok(cartridge) = Cartridge::from_file(&file(header, 0xA000)) {
                    let mut nes = Nes::new(cartridge);
                    nes.run_cycles(100);
                    nes.program_windows();
                }
            }
        }
    }
}

/// Send MMC1 a value the way programs do: a bit at a time, from the lowest.
fn send(cartridge: &mut Cartridge, address: u16, value: u8) {
    for bit in 0..5 {
        cartridge.write(address, value >> bit, 100 * bit);
    }
}

#[test]
fn mmc1_switches_on_the_fifth_write() {
    let mut cartridge = numbered(1, 128, 32);
    assert_eq!(program_banks(&cartridge), [0, 7]);
    for bit in 0..4 {
        assert!(cartridge.write(0xE000, 3 >> bit, bit * 10).is_empty());
        assert_eq!(program_banks(&cartridge), [0, 7]);
    }
    let changed = cartridge.write(0xE000, 0, 40);
    assert_eq!(program_banks(&cartridge), [3, 7]);
    assert_eq!(
        (changed.len(), changed[0].0.bank, changed[0].1.bank),
        (1, 0, 3)
    );
    assert_eq!(
        (cartridge.peek(0x8000), cartridge.peek(0xC000)),
        (Some(3), Some(7))
    );

    send(&mut cartridge, 0x8000, 0b0_10_10); // the first bank stays instead
    assert_eq!(program_banks(&cartridge), [0, 3]);
    assert_eq!(cartridge.mirroring(), Mirroring::Vertical);
    send(&mut cartridge, 0x8000, 0b1_00_00); // 32 KB at once, shapes in halves
    assert_eq!(program_banks(&cartridge), [2, 3]);
    assert_eq!(cartridge.mirroring(), Mirroring::FirstOnly);
    send(&mut cartridge, 0xA000, 5);
    send(&mut cartridge, 0xC000, 2);
    assert_eq!(picture_banks(&cartridge), [5, 2]);
    assert_eq!(
        (cartridge.picture_byte(0), cartridge.picture_byte(0x1000)),
        (5, 2)
    );
}

#[test]
fn mmc1_starts_over_when_told_and_misses_a_write_right_after_another() {
    let mut cartridge = numbered(1, 128, 8);
    cartridge.write(0xE000, 1, 0);
    cartridge.write(0xE000, 0x80, 10);
    send(&mut cartridge, 0xE000, 2);
    assert_eq!(program_banks(&cartridge), [2, 7]);
    // INC writes the old value and then the new one.
    for bit in 0..5 {
        cartridge.write(0xE000, 1, 1000 + bit * 10);
        cartridge.write(0xE000, 0, 1001 + bit * 10);
    }
    assert_eq!(program_banks(&cartridge), [15 % 8, 7]);
}

#[test]
fn the_simple_boards_switch_at_once() {
    let mut uxrom = numbered(2, 128, 0);
    uxrom.write(0x8000, 5, 0);
    assert_eq!(program_banks(&uxrom), [5, 7]);
    uxrom.write_picture(0x0123, 0x42);
    assert_eq!(uxrom.picture_byte(0x0123), 0x42);

    let mut cnrom = numbered(3, 32, 32);
    cnrom.write(0x8000, 2, 0);
    assert_eq!(
        (program_banks(&cnrom), picture_banks(&cnrom)),
        (vec![0, 1], vec![2])
    );
    cnrom.write_picture(0, 0x42);
    assert_eq!(cnrom.picture_byte(0), 2, "ROM stays as it is");

    let mut axrom = numbered(7, 128, 0);
    axrom.write(0x8000, 0x12, 0);
    assert_eq!(program_banks(&axrom), [2]);
    assert_eq!(axrom.mirroring(), Mirroring::SecondOnly);

    let mut gxrom = numbered(66, 128, 32);
    assert_eq!(gxrom.board.name(), "GxROM");
    let changed = gxrom.write(0xFFFF, 0x12, 0);
    assert_eq!(
        (program_banks(&gxrom), picture_banks(&gxrom)),
        (vec![1], vec![2])
    );
    assert_eq!(changed.len(), 2, "both, at once");
    gxrom.write(0x8000, 0xFF, 0);
    assert_eq!(
        (gxrom.peek(0x8000), gxrom.picture_byte(0)),
        (Some(3), 3),
        "four bits aren't connected"
    );
    assert_eq!(gxrom.mirroring(), Mirroring::Vertical, "as wired");
}

#[test]
fn color_dreams_is_gxrom_with_its_bits_the_other_way_around() {
    let mut cartridge = numbered(11, 64, 128);
    assert_eq!(cartridge.board.name(), "Color Dreams");
    let changed = cartridge.write(0x8000, 0xD1, 0);
    assert_eq!(
        (program_banks(&cartridge), picture_banks(&cartridge)),
        (vec![1], vec![13])
    );
    assert_eq!(changed.len(), 2);
    let was = cartridge.board.clone();
    cartridge.write(0xFFFF, 0xDD, 0);
    assert_eq!(cartridge.board, was, "two bits are for something else");
}

#[test]
fn dxrom_is_a_smaller_mmc3() {
    let mut cartridge = numbered(206, 128, 64);
    for (register, bank) in [10, 20, 30, 31, 32, 33, 4, 5].into_iter().enumerate() {
        // Only the last three bits say which, so there are no other layouts.
        cartridge.write(0x9FFE, 0xF8 | register as u8, 0);
        cartridge.write(0x8001, 0xC0 | bank, 0);
    }
    assert_eq!(program_banks(&cartridge), [4, 5, 14, 15]);
    assert_eq!(picture_banks(&cartridge), [10, 11, 20, 21, 30, 31, 32, 33]);
    // It has nothing at the MMC3's other addresses.
    let was = cartridge.board.clone();
    for address in 0xA000..=0xFFFF {
        cartridge.write(address, 1, 0);
    }
    assert_eq!(cartridge.board, was);
    assert_eq!(cartridge.mirroring(), Mirroring::Vertical, "as wired");
    assert!(!cartridge.interrupting());
}

#[test]
fn camerica_is_uxrom_at_other_addresses() {
    let mut cartridge = numbered(71, 256, 0);
    cartridge.write(0xC000, 0xF9, 0);
    assert_eq!(program_banks(&cartridge), [9, 15]);
    for address in [0x8000, 0x8FFF, 0xA000, 0xBFFF] {
        cartridge.write(address, 0x13, 0);
        assert_eq!(program_banks(&cartridge), [9, 15], "{address:04X}");
        assert_eq!(cartridge.mirroring(), Mirroring::Vertical, "{address:04X}");
    }
    // Only Fire Hawk does this, and only here.
    cartridge.write(0x9000, 0x10, 0);
    assert_eq!(cartridge.mirroring(), Mirroring::SecondOnly);
    cartridge.write(0x9FFF, 0xEF, 0);
    assert_eq!(cartridge.mirroring(), Mirroring::FirstOnly);
    assert_eq!(program_banks(&cartridge), [9, 15]);
    cartridge.switch_off();
    assert_eq!(
        cartridge.mirroring(),
        Mirroring::Vertical,
        "as wired, again"
    );
}

/// A file for mapper 34, with 64 KB of program.
fn file_34(submapper: Option<u8>, picture_kb: u8) -> Cartridge {
    let mut header = [4, picture_kb / 8, 0x21, 0x20, 0, 0, 0, 0, 0, 0, 0, 0];
    if let Some(submapper) = submapper {
        header[3] |= 0x08;
        header[4] = submapper << 4;
        header[6] = 0x07; // 8 KB of memory
        header[7] = 0x07;
    }
    let size = 0x10000 + picture_kb as usize * 1024;
    Cartridge::from_file(&file(header, size)).unwrap()
}

#[test]
fn mapper_34_is_two_boards() {
    for (submapper, picture_kb, name) in [
        (None, 0, "BNROM"),
        (None, 8, "BNROM"),
        (None, 16, "NINA-001"),
        (None, 64, "NINA-001"),
        (Some(0), 0, "BNROM"),
        (Some(0), 64, "NINA-001"),
        (Some(1), 8, "NINA-001"),
        (Some(2), 16, "BNROM"),
    ] {
        let mut cartridge = file_34(submapper, picture_kb);
        let about = format!("{submapper:?}, {picture_kb} KB");
        assert_eq!(cartridge.board.name(), name, "{about}");
        assert_eq!(cartridge.board.mapper(), 34);
        cartridge.write(0x8000, 1, 0);
        cartridge.write(0x7FFD, 1, 0);
        cartridge.switch_off();
        assert_eq!(cartridge.board.name(), name, "{about}, off and on");
        assert_eq!(program_banks(&cartridge), [0], "{about}, off and on");
    }
}

#[test]
fn bnrom_switches_the_whole_program() {
    let mut cartridge = numbered(34, 128, 0);
    cartridge.write(0x7FFD, 1, 0);
    assert_eq!(program_banks(&cartridge), [0]);
    cartridge.write(0xFFFF, 2, 0);
    assert_eq!(program_banks(&cartridge), [2]);
    cartridge.write_picture(0x0123, 0x42);
    assert_eq!(cartridge.picture_byte(0x0123), 0x42);
}

#[test]
fn nina_001_listens_on_top_of_its_memory() {
    let mut cartridge = file_34(None, 64);
    cartridge.write(0x8000, 1, 0);
    assert_eq!(program_banks(&cartridge), [0], "nothing listens up here");
    let changed = cartridge.write(0x7FFD, 0xFF, 0);
    assert_eq!(program_banks(&cartridge), [1]);
    assert_eq!((changed[0].0.bank, changed[0].1.bank), (0, 1));
    cartridge.write(0x7FFE, 0xF3, 0);
    cartridge.write(0x7FFF, 0x0A, 0);
    assert_eq!(picture_banks(&cartridge), [3, 10]);
    // The memory under them heard it too, and all of it.
    let memory: Vec<_> = (0x7FFC..=0x7FFF).map(|at| cartridge.peek(at)).collect();
    assert_eq!(memory, [Some(0), Some(0xFF), Some(0xF3), Some(0x0A)]);
    // An app changing the memory doesn't tell the board anything.
    cartridge.poke(0x7FFE, 7);
    assert_eq!(picture_banks(&cartridge), [3, 10]);
    assert_eq!(cartridge.show_bank(0).unwrap().bank, 0);
    // They still work with no memory there.
    cartridge.prg_ram.clear();
    cartridge.write(0x7FFE, 4, 0);
    assert_eq!(picture_banks(&cartridge), [4, 10]);
}

#[test]
fn mmc3_has_small_banks_and_two_layouts() {
    let mut cartridge = numbered(4, 128, 128);
    for (register, bank) in [10, 20, 30, 31, 32, 33, 4, 5].into_iter().enumerate() {
        cartridge.write(0x8000, register as u8, 0);
        cartridge.write(0x8001, bank, 0);
    }
    assert_eq!(program_banks(&cartridge), [4, 5, 14, 15]);
    assert_eq!(picture_banks(&cartridge), [10, 11, 20, 21, 30, 31, 32, 33]);
    cartridge.write(0x8000, 0xC0, 0);
    assert_eq!(program_banks(&cartridge), [14, 5, 4, 15]);
    assert_eq!(picture_banks(&cartridge), [30, 31, 32, 33, 10, 11, 20, 21]);
    assert_eq!(
        cartridge.mirroring(),
        Mirroring::Vertical,
        "as wired, until told"
    );
    cartridge.write(0xA000, 1, 0);
    assert_eq!(cartridge.mirroring(), Mirroring::Horizontal);
}

#[test]
fn extra_memory_can_be_kept() {
    let mut cartridge = numbered(1, 128, 0);
    assert_eq!(
        (cartridge.peek(0x6000), cartridge.saved_memory()),
        (None, None)
    );
    cartridge.prg_ram = vec![0; 0x2000];
    cartridge.battery = true;
    cartridge.write(0x6123, 0x42, 0);
    let saved = cartridge.saved_memory().unwrap().to_vec();
    assert_eq!(saved[0x123], 0x42);

    cartridge.switch_off();
    assert_eq!(cartridge.peek(0x6123), Some(0x42));
    let mut another = numbered(1, 128, 0);
    another.prg_ram = vec![0; 0x2000];
    assert!(!another.restore_memory(&saved), "it has no battery");
    another.battery = true;
    assert!(another.restore_memory(&saved));
    assert!(!another.restore_memory(&saved[1..]));
    assert_eq!(another.peek(0x6123), Some(0x42));
}

#[test]
fn windows_say_what_reads_give() {
    for (mapper, program, picture) in [
        (0, 16, 8),
        (1, 256, 0),
        (2, 128, 0),
        (3, 32, 32),
        (4, 256, 256),
        (7, 128, 0),
        (66, 64, 16),
        (66, 128, 32),
        (11, 64, 128),
        (34, 128, 0),
        (71, 256, 0),
        (206, 128, 64),
        (9, 128, 128),
        (10, 256, 128),
        (118, 128, 128),
        (119, 128, 64),
    ] {
        let mut cartridge = numbered(mapper, program, picture);
        cartridge.prg_ram = (0..0x2000).map(|at| at as u8).collect();
        for step in 0..200u64 {
            let address = 0x8000 | (step * 0x1357) as u16;
            cartridge.write(address, (step * 37) as u8 & 0x7F, step * 9);
            for window in cartridge.program_windows() {
                let bytes = match window.chip {
                    Chip::ProgramRam => &cartridge.prg_ram,
                    _ => &*cartridge.prg_rom,
                };
                let last = window.start + (window.size - 1) as u16;
                assert_eq!(cartridge.peek(window.start), Some(bytes[window.offset]));
                assert_eq!(
                    cartridge.peek(last),
                    Some(bytes[(window.offset + window.size - 1) % bytes.len()])
                );
            }
            for window in cartridge.picture_windows() {
                let bytes = match window.chip {
                    Chip::PictureRam => &cartridge.chr_ram,
                    _ => &*cartridge.chr_rom,
                };
                assert_eq!(cartridge.picture_byte(window.start), bytes[window.offset]);
            }
        }
    }
}

/// Two banks with a routine at $8000 each, and a loop that calls both.
fn two_routines() -> Nes {
    let mut cartridge = numbered(2, 64, 0);
    let rom = std::sync::Arc::make_mut(&mut cartridge.prg_rom);
    for bank in [1, 2] {
        rom[bank * 0x4000..][..2].copy_from_slice(&[0xE8, 0x60]); // INX, RTS
    }
    let code = [
        0xA9, 1, 0x8D, 0x00, 0x80, 0x20, 0x00, 0x80, // LDA #1, STA $8000, JSR $8000
        0xA9, 2, 0x8D, 0x00, 0x80, 0x20, 0x00, 0x80, // the same for bank 2
        0x4C, 0x00, 0xC0,
    ];
    rom[0xC000..][..code.len()].copy_from_slice(&code);
    rom[0xFFFC..0xFFFE].copy_from_slice(&[0x00, 0xC0]);
    Nes::new(cartridge)
}

#[test]
fn a_breakpoint_can_be_for_one_bank() {
    let mut nes = two_routines();
    let mut debugger = Debugger::default();
    debugger.add(Breakpoint {
        bank: Some(2),
        ..Breakpoint::new(0x8000, When::Run)
    });
    for _ in 0..3 {
        let (_, pause) = debugger.run(&mut nes, 1000);
        assert_eq!(
            pause,
            Pause::Reached {
                breakpoint: 0,
                address: 0x8000
            }
        );
        assert_eq!(nes.bank_at(0x8000), Some(2));
    }
    // Another bank at the same place is another breakpoint.
    debugger.add(Breakpoint {
        bank: Some(1),
        ..Breakpoint::new(0x8000, When::Run)
    });
    assert_eq!(debugger.breakpoints.len(), 2);
    debugger.run(&mut nes, 1000);
    assert_eq!(nes.bank_at(0x8000), Some(1));
}

#[test]
fn a_small_program_can_still_move() {
    // All of it fits, but which part is where can change.
    for mapper in [1, 2, 4, 9, 10, 71, 118, 119, 206] {
        let mut cartridge = numbered(mapper, 32, 8);
        for bank in 0..cartridge.program_banks() as u16 {
            let window = cartridge.show_bank(bank).unwrap();
            assert_eq!(
                cartridge.bank_at(window.start),
                Some(bank),
                "mapper {mapper}"
            );
        }
    }
    // Here there is only ever one thing at each address.
    for (mapper, program_kb) in [(0, 16), (0, 32), (3, 32), (7, 32), (66, 32), (2, 16)] {
        let cartridge = numbered(mapper, program_kb, 8);
        for address in [0x8000, 0xC000] {
            assert_eq!(cartridge.bank_at(address), None, "mapper {mapper}");
        }
    }

    // So a breakpoint can wait for one bank of a small one too.
    let mut rom = vec![0xEA; 0x8000];
    for bank in 0..4 {
        rom[bank * 0x2000 + 0x1000] = 0x60; // RTS
    }
    let program = [
        0xA9, 0x07, 0x8D, 0x00, 0x80, // LDA #7, STA $8000: the window at $A000
        0xA9, 0x01, 0x8D, 0x01, 0x80, 0x20, 0x00, 0xB0, // LDA #1, STA $8001, JSR $B000
        0xA9, 0x00, 0x8D, 0x01, 0x80, 0x20, 0x00, 0xB0, // the same with bank 0
        0x4C, 0x05, 0xE0, // JMP $E005
    ];
    rom[0x6000..][..program.len()].copy_from_slice(&program);
    rom[0x7FFC..0x7FFE].copy_from_slice(&[0x00, 0xE0]);
    let board = Board::new(206).unwrap();
    let mut nes = Nes::new(Cartridge::new(
        board,
        rom,
        vec![0; 0x2000],
        Mirroring::Vertical,
    ));
    let mut debugger = Debugger::default();
    debugger.add(Breakpoint {
        bank: Some(0),
        ..Breakpoint::new(0xB000, When::Run)
    });
    debugger.run(&mut nes, 10_000);
    assert_eq!((nes.cpu.pc, nes.bank_at(nes.cpu.pc)), (0xB000, Some(0)));
}

#[test]
fn switches_say_who_did_it() {
    let mut nes = two_routines();
    nes.run_cycles(60);
    let switches: Vec<_> = nes.cartridge.switches.iter().take(2).collect();
    assert_eq!((switches[0].from, switches[0].window.bank), (0, 1));
    assert_eq!((switches[1].from, switches[1].window.bank), (1, 2));
    assert_eq!(switches[1].instruction, 0xC00A);
    assert_eq!(switches[1].instruction_bank, Some(3));
    assert_eq!((switches[1].address, switches[1].value), (0x8000, 2));
}

#[test]
fn any_bank_can_be_put_in_view() {
    for (mapper, program_kb) in [
        (0, 32),
        (0, 16),
        (1, 128),
        (1, 512),
        (2, 128),
        (4, 256),
        (7, 128),
        (66, 64),
        (11, 128),
        (34, 128),
        (71, 256),
        (206, 128),
        (9, 128),
        (10, 256),
        (118, 256),
        (119, 128),
    ] {
        let mut cartridge = numbered(mapper, program_kb, 8);
        for bank in 0..cartridge.program_banks() as u16 {
            let window = cartridge.show_bank(bank).unwrap();
            assert_eq!(window.bank, bank as usize, "mapper {mapper}");
            assert_eq!(cartridge.peek(window.start), Some(bank as u8));
        }
        let banks = cartridge.program_banks() as u16;
        assert_eq!(cartridge.show_bank(banks), None);
    }
}

/// What each address keeps of a store, by the boards that listen there.
#[test]
fn a_board_says_what_its_register_at_an_address_holds() {
    let new = |mapper| Board::new(mapper).unwrap();
    // The board, an address, and the bits it keeps. `None` keeps nothing to read back.
    let cases = [
        (new(0), 0x8000, None),
        (new(2), 0xFFFF, Some(0xFF)),
        (new(3), 0x8000, Some(0xFF)),
        (new(7), 0x9000, Some(0x17)),
        (new(66), 0x8000, Some(0x33)),
        (new(11), 0x8000, Some(0xF3)),
        (new(34), 0x8000, Some(0xFF)),
        (Board::nina_001(), 0x7FFD, Some(0x01)),
        (Board::nina_001(), 0x7FFE, Some(0x0F)),
        (Board::nina_001(), 0x7FFF, Some(0x0F)),
        (Board::nina_001(), 0x7FFC, None),
        (Board::nina_001(), 0x8000, None),
        (new(71), 0x8000, None),
        (new(71), 0x9000, Some(0x10)),
        (new(71), 0xC000, Some(0x0F)),
        (new(206), 0x8000, Some(0x07)),
        (new(206), 0x9FFF, Some(0xFF)),
        (new(206), 0xA000, None),
        (new(9), 0x8000, None),
        (new(9), 0xA000, Some(0x0F)),
        (new(9), 0xB000, Some(0x1F)),
        (new(9), 0xC000, Some(0x1F)),
        (new(9), 0xD000, Some(0x1F)),
        (new(10), 0xE000, Some(0x1F)),
        (new(10), 0xF000, Some(0x01)),
        (new(4), 0x8000, Some(0xFF)),
        (new(4), 0x8001, Some(0xFF)),
        (new(4), 0xA000, Some(0x01)),
        (new(118), 0xBFFF, Some(0xC0)),
        (new(119), 0xC000, Some(0xFF)),
        (new(4), 0xC001, None),
        (new(4), 0xE000, None),
        (new(4), 0xE001, None),
    ];
    for (board, address, keeps) in cases {
        let name = board.name();
        let program = vec![0; 128 * KB];
        let mut cartridge = Cartridge::new(board, program, vec![0; 32 * KB], Mirroring::Vertical);
        for value in [0xFF, 0x00, 0x55, 0xAA] {
            cartridge.write(address, value, 0);
            let holds = cartridge.board.register_at(address);
            assert_eq!(
                holds,
                keeps.map(|bits| value & bits),
                "{name} at {address:04X}"
            );
        }
    }
}

#[test]
fn a_register_that_was_told_nothing_yet_says_so() {
    // The wires decide until a program does.
    for (mapper, address) in [(4, 0xA000), (9, 0xF000), (71, 0x9000)] {
        assert_eq!(Board::new(mapper).unwrap().register_at(address), None);
    }
}

#[test]
fn an_mmc1_says_what_it_holds_once_it_has_heard_five_bits() {
    let mut cartridge = Cartridge::new(
        Board::new(1).unwrap(),
        vec![0; 128 * KB],
        vec![0; 32 * KB],
        Mirroring::Vertical,
    );
    for (address, value) in [
        (0x8000, 0x1F),
        (0xA000, 0x05),
        (0xC000, 0x12),
        (0xE000, 0x03),
    ] {
        let before = cartridge.board.register_at(address);
        for bit in 0..5 {
            assert_eq!(cartridge.board.register_at(address), before);
            // It misses a store right after another.
            cartridge.write(address, value >> bit, bit * 2 + 10 * u64::from(address));
        }
        assert_eq!(cartridge.board.register_at(address), Some(value));
    }
}

#[test]
fn memory_that_a_program_switched_off_is_not_there_to_read() {
    let area = |nes: &Nes| nes.region_at(0x6000).unwrap().name;
    let with_memory = |mapper, battery| {
        let board = Board::new(mapper).unwrap();
        let program = vec![0; 32 * KB];
        let mut cartridge = Cartridge::new(board, program, vec![0; 8 * KB], Mirroring::Vertical);
        cartridge.prg_ram = vec![0x42; 8 * KB];
        cartridge.battery = battery;
        Nes::new(cartridge)
    };
    let mut nes = with_memory(4, true);
    assert_eq!((area(&nes), nes.peek(0x6000)), ("Saved memory", 0x42));
    nes.bus_write(0xA001, 0x00);
    assert_eq!(area(&nes), "Cartridge memory switched off");
    nes.bus_write(0xA001, 0x80);
    assert_eq!((area(&nes), nes.peek(0x6000)), ("Saved memory", 0x42));

    // An MMC1 takes one bit at a time, and the fifth of them switches it off.
    let mut nes = with_memory(1, false);
    assert_eq!(area(&nes), "Cartridge memory");
    for bit in [0, 0, 0, 0, 1] {
        nes.tick();
        nes.tick();
        nes.bus_write(0xE000, bit);
    }
    assert_eq!(area(&nes), "Cartridge memory switched off");
}
