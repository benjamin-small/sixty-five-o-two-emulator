//! Memory, timers, keyboard, joysticks and loading programs.

use emu6502_c64::{Key, Machine, Roms, Stop, C64};
use emu6502_roms::open_roms;

/// A C64 with no ROMs, about to run machine code at $1000.
fn with_code(code: &[u8]) -> C64 {
    let mut c64 = C64::new(Roms::default());
    c64.load(0x1000, code).unwrap();
    c64.cpu.jump_to(0x1000);
    c64.cpu.sp = 0xFF;
    c64
}

/// A C64 with ROMs whose banking pins a program can set at `$0001`.
fn with_banking() -> C64 {
    let mut c64 = C64::new(open_roms());
    c64.bus_write(0, 0x2F);
    c64.bus_write(1, 0x37);
    c64
}

fn frames(c64: &mut C64, count: u32) {
    for _ in 0..count {
        c64.run_frame(|_| false);
    }
}

#[test]
fn writes_reach_the_ram_under_a_rom() {
    let mut c64 = with_banking();
    let rom_byte = emu6502_roms::KERNAL[0];
    assert_ne!(rom_byte, 0x42);
    c64.bus_write(0xE000, 0x42);
    assert_eq!(c64.bus_read(0xE000), rom_byte);
    c64.bus_write(0x0001, 0x35); // KERNAL and BASIC out, chips still in
    assert_eq!(c64.bus_read(0xE000), 0x42);
}

#[test]
fn the_banking_bits_choose_what_each_area_shows() {
    let mut c64 = with_banking();
    c64.ram[0xA000] = 1;
    c64.ram[0xD000] = 2;
    c64.ram[0xE000] = 3;
    c64.vic.registers[0] = 0x77;
    let basic = emu6502_roms::BASIC[0];
    let characters = emu6502_roms::CHARACTERS[0];
    let kernal = emu6502_roms::KERNAL[0];
    // From the C64 Programmer's Reference Guide, with no cartridge.
    let expected = [
        (0b000, [1, 2, 3]),
        (0b001, [1, characters, 3]),
        (0b010, [1, characters, kernal]),
        (0b011, [basic, characters, kernal]),
        (0b100, [1, 2, 3]),
        (0b101, [1, 0x77, 3]),
        (0b110, [1, 0x77, kernal]),
        (0b111, [basic, 0x77, kernal]),
    ];
    for (bits, seen) in expected {
        c64.bus_write(1, 0x30 | bits);
        let now = [0xA000, 0xD000, 0xE000].map(|address| c64.peek(address));
        assert_eq!(now, seen, "banking bits {bits:03b}");
    }
}

#[test]
fn memory_areas_follow_the_banking() {
    let mut c64 = with_banking();
    let name = |c64: &C64, address| c64.region_at(address).unwrap().name;
    assert_eq!(name(&c64, 0xE000), "KERNAL ROM");
    assert_eq!(name(&c64, 0xD012), "Video chip");
    c64.bus_write(1, 0x30);
    assert_eq!(name(&c64, 0xE000), "RAM");
    assert_eq!(name(&c64, 0xD012), "RAM");
    // Every address is in exactly one area, in order.
    let mut next = 0u32;
    for area in c64.regions() {
        assert_eq!(area.start as u32, next, "{}", area.name);
        next = area.end as u32 + 1;
    }
    assert_eq!(next, 0x10000);
}

#[test]
fn a_timer_interrupts_every_ten_thousand_cycles() {
    #[rustfmt::skip]
    let mut c64 = with_code(&[
        0xA9, 0x35, 0x85, 0x01,       // LDA #$35, STA $01: no KERNAL
        0xA9, 0x0F, 0x8D, 0x04, 0xDC, // LDA #<9999, STA $DC04
        0xA9, 0x27, 0x8D, 0x05, 0xDC, // LDA #>9999, STA $DC05
        0xA9, 0x81, 0x8D, 0x0D, 0xDC, // LDA #$81, STA $DC0D: allow timer A
        0xA9, 0x11, 0x8D, 0x0E, 0xDC, // LDA #$11, STA $DC0E: load and start
        0x58,                         // CLI
        0xEA, 0x4C, 0x19, 0x10,       // NOP, JMP back to the NOP
    ]);
    c64.ram[0xFFFE] = 0x00; // The handler: LDA $DC0D, RTI
    c64.ram[0xFFFF] = 0x20;
    c64.load(0x2000, &[0xAD, 0x0D, 0xDC, 0x40]).unwrap();

    let mut asserted = Vec::new();
    let mut before = false;
    for _ in 0..55_000 {
        c64.tick();
        if c64.cia1.interrupting && !before {
            asserted.push(c64.cpu.cycles);
        }
        before = c64.cia1.interrupting;
    }
    assert_eq!(asserted.len(), 5);
    for pair in asserted.windows(2) {
        assert_eq!(pair[1] - pair[0], 10_000);
    }
    assert_eq!(c64.activity.fetches[0x2000], 5);
}

#[test]
fn the_second_timer_chip_and_restore_trigger_nmis() {
    let mut c64 = with_code(&[0x4C, 0x00, 0x10]);
    c64.ram[0xFFFA] = 0x00; // INC $02, RTI
    c64.ram[0xFFFB] = 0x20;
    c64.load(0x2000, &[0xE6, 0x02, 0x40]).unwrap();
    c64.bus_write(0xDD04, 100);
    c64.bus_write(0xDD05, 0);
    c64.bus_write(0xDD0D, 0x81);
    c64.bus_write(0xDD0E, 0x19); // One shot
    c64.run_cycles(1_000);
    assert_eq!(c64.ram[2], 1);
    c64.bus_read(0xDD0D); // Acknowledge, or the line stays down
    c64.run_cycles(10);

    c64.keyboard.press(Key::Restore);
    c64.run_cycles(1_000);
    assert_eq!(c64.ram[2], 2, "one press is one interrupt");
}

#[test]
fn looking_at_an_interrupt_leaves_it_waiting() {
    let mut c64 = with_code(&[0x4C, 0x00, 0x10]);
    c64.cpu.flags.interrupt_disable = true;
    c64.bus_write(0xDC04, 10);
    c64.bus_write(0xDC05, 0);
    c64.bus_write(0xDC0D, 0x81);
    c64.bus_write(0xDC0E, 0x19);
    c64.run_cycles(50);
    assert_eq!(c64.peek(0xDC0D), 0x81);
    assert_eq!(c64.peek(0xDC0D), 0x81);
    assert!(c64.cia1.interrupting);
    assert_eq!(c64.bus_read(0xDC0D), 0x81);
    assert_eq!(c64.peek(0xDC0D), 0x00);
    assert!(!c64.cia1.interrupting);
}

#[test]
fn looking_at_every_address_changes_nothing() {
    let mut c64 = C64::new(open_roms());
    c64.run_cycles(200_000);
    let before = c64.clone();
    for address in 0..=0xFFFF {
        c64.peek(address);
    }
    assert!(c64 == before);
}

#[test]
fn a_scan_finds_the_pressed_key_and_no_others() {
    let mut c64 = C64::new(Roms::default());
    c64.keyboard.press(Key::A);
    c64.bus_write(0xDC02, 0xFF); // Columns out, rows in
    let mut found = Vec::new();
    for column in 0..8 {
        c64.bus_write(0xDC00, !(1 << column));
        let rows = !c64.bus_read(0xDC01);
        for row in 0..8 {
            if rows & (1 << row) != 0 {
                found.push((column, row));
            }
        }
    }
    assert_eq!(found, [(1, 2)]);
    c64.keyboard.release(Key::A);
    c64.bus_write(0xDC00, 0);
    assert_eq!(c64.bus_read(0xDC01), 0xFF);
}

#[test]
fn joysticks_pull_their_bits_low() {
    let mut c64 = C64::new(Roms::default());
    assert_eq!(c64.bus_read(0xDC00), 0xFF);
    c64.joystick2.left = true;
    assert_eq!(c64.bus_read(0xDC00), 0b1111_1011);
    c64.joystick1.fire = true;
    assert_eq!(c64.bus_read(0xDC01), 0b1110_1111);
}

#[test]
fn it_starts_up_to_a_prompt_and_takes_typing() {
    let mut c64 = C64::new(open_roms());
    let five_seconds = 5 * 985_248;
    assert!(c64.wait_for_prompt());
    assert!(c64.cpu.cycles < five_seconds);

    for key in [Key::H, Key::I] {
        c64.keyboard.press(key);
        for _ in 0..4 {
            c64.run_frame(|_| false);
        }
        c64.keyboard.release(key);
        for _ in 0..4 {
            c64.run_frame(|_| false);
        }
    }
    let text = c64.text();
    assert!(text.iter().any(|row| row.trim_end() == "HI"), "{text:#?}");
}

#[test]
fn a_program_with_a_basic_line_starts_at_its_sys_address() {
    // 10 SYS 2064, then INC $D020, RTS at $0810
    let mut program = vec![0x01, 0x08];
    program.extend([0x0B, 0x08, 0x0A, 0x00, 0x9E, b' ']);
    program.extend(b"2064");
    program.extend([0, 0, 0]);
    program.resize(2 + 0x0F, 0);
    program.extend([0xEE, 0x20, 0xD0, 0x60]);

    let mut c64 = C64::new(open_roms());
    assert_eq!(c64.load_program(&program), Ok(0x0810));
    assert_eq!(c64.cpu.next_instruction(), Some(0x0810));

    // Returning from it goes back to the prompt, as SYS does.
    let border = c64.peek(0xD020);
    for _ in 0..30 {
        c64.run_frame(|_| false);
    }
    assert_eq!(c64.peek(0xD020), border.wrapping_add(1) | 0xF0);
    c64.keyboard.press(Key::X);
    for _ in 0..4 {
        c64.run_frame(|_| false);
    }
    assert!(c64.text().iter().any(|row| row.trim_end() == "X"));
}

#[test]
fn other_programs_start_where_they_load() {
    let mut c64 = C64::new(Roms::default());
    assert_eq!(c64.load_program(&[0x00, 0xC0, 0xE8, 0x60]), Ok(0xC000));
    assert_eq!(c64.cpu.next_instruction(), Some(0xC000));
    assert!(c64.load_program(&[0x00]).is_err());
    assert!(c64.load_program(&[0xFF, 0xFF, 1, 2]).is_err());
}

#[test]
fn unsupported_hardware_is_noted() {
    // Turn a sprite on, then INC $02 forever
    let mut c64 = with_code(&[0xA9, 1, 0x8D, 0x15, 0xD0, 0xE6, 2, 0x4C, 5, 0x10]);
    assert_eq!(c64.unsupported.names().count(), 0);
    c64.run_cycles(1_000);
    assert!(c64.unsupported.sprites);
    assert_eq!(c64.unsupported.names().collect::<Vec<_>>(), ["sprites"]);
    assert!(c64.ram[2] > 10, "it keeps running");

    c64.bus_write(0xD011, 0x3B);
    c64.bus_write(0xD404, 0x11);
    assert!(c64.unsupported.bitmap && c64.unsupported.sound);
}

#[test]
fn the_clock_keeps_time_in_tenths_of_a_second() {
    let mut c64 = with_code(&[0x4C, 0x00, 0x10]);
    c64.bus_write(0xDC0E, 0x80); // 50 Hz mains
    for (register, value) in [(0x0B, 0x91), (0x0A, 0x59), (0x09, 0x59), (0x08, 0x05)] {
        c64.bus_write(0xDC00 + register, value); // 11:59:59.5 PM
    }
    c64.run_cycles(985_248);
    let time = [0xDC0B, 0xDC0A, 0xDC09, 0xDC08].map(|address| c64.bus_read(address));
    assert_eq!(time, [0x12, 0x00, 0x00, 0x05], "midnight and half a second");
}

#[test]
fn saving_and_going_back_gives_the_same_result() {
    let mut c64 = C64::new(open_roms());
    c64.run_cycles(500_000);
    let mut again = c64.clone();
    c64.run_cycles(300_000);
    again.run_cycles(300_000);
    assert!(c64 == again);
}

#[test]
fn a_frame_is_19656_cycles() {
    let mut c64 = C64::new(open_roms());
    assert_eq!(c64.run_frame(|_| false), Some(Stop::FrameDone));
    let before = c64.cpu.cycles;
    assert_eq!(c64.run_frame(|_| false), Some(Stop::FrameDone));
    assert_eq!(c64.cpu.cycles - before, 19_656);

    let stop = c64.run_frame(|c64| c64.vic.line == 100);
    assert_eq!(stop, Some(Stop::Condition));
    let screen = c64.screen().unwrap();
    assert_eq!((screen.width, screen.height), (384, 272));
    assert_eq!(screen.pixels.len(), 384 * 272);
    assert_eq!(screen.palette.len(), 16);
}

#[test]
fn every_character_types_as_itself() {
    let mut c64 = C64::new(open_roms());
    assert!(c64.wait_for_prompt());
    for typed in [
        "ABCDEFGHIJKLMNOPQRSTUVWXYZ",
        "0123456789+-*/=@.,:;",
        "!#$%&'()<>?[]£↑←",
    ] {
        for character in typed.chars() {
            let (key, shift) = Key::for_char(character).unwrap();
            if shift {
                c64.keyboard.press(Key::LeftShift);
            }
            c64.keyboard.press(key);
            frames(&mut c64, 4);
            c64.keyboard.release_all();
            frames(&mut c64, 4);
        }
        let text = c64.text();
        assert!(
            text.iter().any(|row| row.starts_with(typed)),
            "typed {typed} but got {text:#?}"
        );
        let (key, _) = Key::for_char('\n').unwrap();
        c64.keyboard.press(key);
        frames(&mut c64, 4);
        c64.keyboard.release(key);
        frames(&mut c64, 10);
    }
    assert_eq!(Key::for_char('é'), None);
}

#[test]
fn the_clock_counts_hours_from_12_to_11() {
    let mut c64 = with_code(&[0x4C, 0x00, 0x10]);
    c64.bus_write(0xDC0E, 0x80); // 50 Hz mains
    let am_pm = |hour: u8| hour | 0x80;
    for (hour, next) in [
        (0x12, 0x01),
        (0x01, 0x02),
        (0x09, 0x10),
        (0x10, 0x11),
        (0x11, am_pm(0x12)),
        (am_pm(0x12), am_pm(0x01)),
        (am_pm(0x09), am_pm(0x10)),
        (am_pm(0x11), 0x12),
    ] {
        // Set directly: a program would have to allow for AM and PM swapping
        // when it writes 12.
        c64.poke(0xDC0B, hour);
        c64.poke(0xDC0A, 0x59);
        c64.poke(0xDC09, 0x59);
        c64.poke(0xDC08, 0x09);
        c64.bus_write(0xDC08, 0x09); // Start it
        c64.run_cycles(985_248 / 8);
        assert_eq!(c64.peek(0xDC0B), next, "after {hour:02X}");
        assert_eq!(c64.peek(0xDC0A), 0x00);
    }
}

#[test]
fn poke_changes_a_running_timer() {
    let mut c64 = with_code(&[0x4C, 0x00, 0x10]);
    c64.bus_write(0xDC04, 0xFF);
    c64.bus_write(0xDC05, 0xFF);
    c64.bus_write(0xDC0E, 0x11); // Load and start timer A
    c64.run_cycles(100);
    c64.poke(0xDC05, 0x12);
    assert_eq!(c64.cia1.timer_a.counter >> 8, 0x12);
    assert_eq!(
        c64.cia1.timer_a.latch, 0xFFFF,
        "what it reloads is unchanged"
    );
    let before = c64.cia1.timer_a.counter;
    c64.run_cycles(10);
    assert_eq!(c64.cia1.timer_a.counter, before - 10, "it carries on");
    c64.poke(0xDC03, 0xF0);
    assert_eq!(c64.cia1.direction_b, 0xF0);
}
