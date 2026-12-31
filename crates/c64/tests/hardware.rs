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
fn a_program_uses_every_chip_and_keeps_running() {
    // Turn a sprite on, start a note, then INC $02 forever
    let code = [
        0xA9, 0x11, 0x8D, 0x15, 0xD0, 0x8D, 0x04, 0xD4, 0xE6, 2, 0x4C, 8, 0x10,
    ];
    let mut c64 = with_code(&code);
    c64.run_cycles(1_000);
    assert_eq!(c64.peek(0xD015), 0x11);
    assert!(c64.sid.voices[0].envelope.held);
    assert!(c64.ram[2] > 10, "it keeps running");
}

#[test]
fn a_bitmap_is_not_text() {
    let mut c64 = C64::new(open_roms());
    assert!(c64.wait_for_prompt());
    assert!(!c64.vic.shows_bitmap());
    c64.bus_write(0xD011, 0x3B);
    for _ in 0..3 {
        c64.run_frame(|_| false);
    }
    assert!(c64.vic.shows_bitmap() && !c64.vic.shows_text());
    assert_eq!(c64.text(), vec![" ".repeat(40); 25]);

    // A picture above and words below. The numbers of A and B are colors above.
    c64.ram[0x0400..0x07E8].fill(1);
    c64.ram[0x0400 + 20 * 40..0x07E8].fill(2);
    c64.run_frame(|c64| c64.vic.line == 150);
    c64.bus_write(0xD011, 0x1B);
    c64.run_frame(|_| false);
    assert!(c64.vic.shows_bitmap() && c64.vic.shows_text());
    let text = c64.text();
    assert!(text[..12].iter().all(|row| *row == " ".repeat(40)));
    assert_eq!(text[13], "A".repeat(40));
    assert_eq!(text[24], "B".repeat(40));

    // Then all of it is words again.
    c64.run_frame(|_| false);
    c64.run_frame(|_| false);
    assert_eq!(c64.text()[0], "A".repeat(40));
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
    for frame in 1..=3 {
        assert_eq!(c64.run_frame(|_| false), Some(Stop::FrameDone));
        assert_eq!(c64.cpu.cycles, frame * 19_656, "after frame {frame}");
    }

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

#[test]
fn a_paused_read_waits_for_the_bus_before_reaching_a_chip() {
    // LDA $DC0D, JMP back to it, with the screen on so that the video chip
    // pauses the processor
    let mut c64 = with_code(&[0xAD, 0x0D, 0xDC, 0x4C, 0x00, 0x10]);
    c64.cpu.flags.interrupt_disable = true;
    c64.bus_write(0xD011, 0x1B);
    let polling = |c64: &C64| c64.cpu.next_access().address == 0xDC0D;

    // While the video chip is still waiting for the bus, repeated reads count.
    c64.run_until(100_000, |c64| c64.vic.bus_requested == 1 && polling(c64));
    c64.cia1.events = 1;
    assert!(c64.tick().stalled);
    assert_eq!(c64.cia1.events, 0);

    // Once it has the bus, they don't.
    c64.run_until(100_000, |c64| c64.vic.bus_requested == 10 && polling(c64));
    c64.cia1.events = 1;
    let read = loop {
        let cycle = c64.tick();
        if !cycle.stalled {
            break cycle;
        }
        assert_eq!(c64.cia1.events, 1, "still waiting to be read");
    };
    assert_eq!((read.address, read.value), (0xDC0D, 1));
    assert_eq!(c64.cia1.events, 0);
}

#[test]
fn machine_code_that_looks_like_a_sys_line_starts_where_it_loads() {
    // JMP $C009, an unused byte, then what would be SYS 2064 in BASIC
    let mut code = vec![0x4C, 0x09, 0xC0, 0xFF, 0x9E];
    code.extend(b"2064");
    let at = |address: u16| [&address.to_le_bytes()[..], &code].concat();
    let mut c64 = C64::new(Roms::default());
    assert_eq!(c64.load_program(&at(0xC000)), Ok(0xC000));

    // Even where BASIC lines go, one can't link to an address below 256.
    code[1] = 0;
    let at = |address: u16| [&address.to_le_bytes()[..], &code].concat();
    assert_eq!(c64.load_program(&at(0x0801)), Ok(0x0801));
}

#[test]
fn a_program_under_a_rom_or_the_chips_is_uncovered_to_run() {
    for start in [0xA000u16, 0xBFF0, 0xD000, 0xE000, 0xFF00] {
        // INX, JMP back to it
        let [low, high] = start.to_le_bytes();
        let mut c64 = C64::new(open_roms());
        let program = [low, high, 0xE8, 0x4C, low, high];
        assert_eq!(c64.load_program(&program), Ok(start));
        assert_eq!(c64.peek(start), 0xE8, "at ${start:04X}");
        let x = c64.cpu.x;
        c64.step_instruction();
        assert_eq!(c64.cpu.x, x.wrapping_add(1), "at ${start:04X}");

        // The KERNAL's timer must not send it somewhere else.
        c64.activity.clear();
        c64.run_cycles(100_000);
        assert!(
            c64.activity.fetches[start as usize] > 10_000,
            "at ${start:04X}"
        );
    }
    // Anywhere else, the ROMs stay.
    let mut c64 = C64::new(open_roms());
    c64.load_program(&[0x00, 0xC0, 0x60]).unwrap();
    assert_eq!(c64.peek(1) & 0b111, 0b111);
}

#[test]
fn any_value_can_be_put_in_the_clock() {
    let mut c64 = with_code(&[0x4C, 0x00, 0x10]);
    c64.bus_write(0xDC08, 0); // Start it
    for address in 0xDC08..=0xDC0B {
        c64.poke(address, 0xFF);
    }
    c64.run_cycles(985_248 / 8);
    assert_eq!(c64.peek(0xDC08), 0);
    assert_eq!(c64.peek(0xDC09), 0);
    assert_eq!(c64.peek(0xDC0A), 0);
}

#[test]
fn writing_12_to_the_clock_swaps_am_and_pm() {
    let mut c64 = C64::new(Roms::default());
    for (written, kept) in [(0x12, 0x92), (0x92, 0x12), (0x11, 0x11), (0x81, 0x81)] {
        c64.bus_write(0xDC0B, written);
        assert_eq!(c64.cia1.clock.time.hours, kept, "after {written:02X}");
        c64.poke(0xDC0B, written);
        assert_eq!(c64.cia1.clock.time.hours, written, "poke sets it exactly");
    }
    c64.bus_write(0xDC0F, 0x80); // Set the alarm instead
    c64.bus_write(0xDC0B, 0x12);
    assert_eq!(c64.cia1.clock.alarm.hours, 0x12, "the alarm doesn't swap");
}

#[test]
fn text_is_only_what_the_screen_shows() {
    let mut c64 = C64::new(open_roms());
    let ready = |c64: &C64| c64.text().iter().any(|row| row.starts_with("READY."));
    assert!(!ready(&c64));
    assert!(c64.wait_for_prompt());
    // Halfway through a frame, before it reaches the text, the last one shows.
    c64.run_until(20_000, |c64| c64.vic.line == 20);
    assert!(ready(&c64));

    c64.bus_write(0xD011, 0x0B); // Screen off
    frames(&mut c64, 2);
    assert_eq!(c64.text(), vec![" ".repeat(40); 25]);
    c64.bus_write(0xD011, 0x1B);
    frames(&mut c64, 2);
    assert!(ready(&c64));
}

/// What reading a register gives, and what the chip was last told there.
fn register(c64: &C64, address: u16) -> (Option<u8>, Option<u8>) {
    let it = c64.register_at(address).unwrap();
    (it.reads, it.stored)
}

#[test]
fn a_register_can_read_something_else_than_was_stored() {
    let mut c64 = with_banking();
    // Reading gives the line being drawn, and storing sets the one to interrupt at.
    c64.bus_write(0xD011, 0x1B);
    c64.bus_write(0xD012, 0xFA);
    c64.vic.line = 0x123;
    assert_eq!(register(&c64, 0xD012), (Some(0x23), Some(0xFA)));
    assert_eq!(register(&c64, 0xD011), (Some(0x9B), Some(0x1B)));
    // Again every 64 addresses.
    assert_eq!(register(&c64, 0xD3D2), (Some(0x23), Some(0xFA)));
    // Reading a color gives four more bits that aren't connected.
    c64.bus_write(0xD020, 0x06);
    assert_eq!(register(&c64, 0xD020), (Some(0xF6), Some(0x06)));

    // A timer reads its count, and was told where to start from.
    c64.bus_write(0xDC04, 0x25);
    c64.bus_write(0xDC05, 0x40);
    c64.cia1.timer_a.counter = 0x1234;
    assert_eq!(register(&c64, 0xDC04), (Some(0x34), Some(0x25)));
    assert_eq!(register(&c64, 0xDC15), (Some(0x12), Some(0x40)));
    // Reading says what has happened, and storing says what may interrupt.
    c64.bus_write(0xDD0D, 0x82);
    c64.cia2.events = 0x01;
    assert_eq!(register(&c64, 0xDD0D), (Some(0x01), Some(0x02)));

    assert_eq!(register(&c64, 0x0001), (Some(0x37), Some(0x37)));
    assert_eq!(register(&c64, 0x0000), (Some(0x2F), Some(0x2F)));
}

#[test]
fn most_of_the_sound_chip_can_only_be_told() {
    let mut c64 = with_banking();
    c64.bus_write(0xD418, 0x1F);
    c64.bus_write(0xD404, 0x21);
    assert_eq!(register(&c64, 0xD418), (None, Some(0x1F)));
    assert_eq!(register(&c64, 0xD438), (None, Some(0x1F)));
    // Two that can only be read.
    c64.sid.voices[2].wave = 0xAB0;
    assert_eq!(register(&c64, 0xD41B), (Some(0xAB), None));
    assert_eq!(register(&c64, 0xD41C), (Some(0), None));
}

#[test]
fn what_is_stored_in_some_registers_is_not_kept() {
    let mut c64 = with_banking();
    // Clearing what has happened, writing over what sprites touched, and setting a clock that then runs.
    for address in [0xD013, 0xD019, 0xD01E, 0xD01F, 0xDC08, 0xDD0B] {
        c64.bus_write(address, 0x01);
        let it = c64.register_at(address).unwrap();
        assert_eq!((it.reads, it.stored), (Some(c64.peek(address)), None));
    }
}

#[test]
fn a_clock_keeps_the_alarm_that_was_stored() {
    let mut c64 = with_banking();
    for (address, now, alarm) in [
        (0xDC0B, 0x03, 0x84),
        (0xDC0A, 0x10, 0x20),
        (0xDC09, 0x15, 0x30),
        (0xDC08, 0x02, 0x05),
    ] {
        // What is stored there sets the time, or the alarm if timer B's control register says so.
        c64.bus_write(0xDC0F, 0x00);
        c64.bus_write(address, now);
        assert_eq!(c64.register_at(address).unwrap().stored, None);
        c64.bus_write(0xDC0F, 0x80);
        c64.bus_write(address, alarm);
        assert_eq!(register(&c64, address), (Some(now), Some(alarm)));
    }
    assert_eq!(c64.register_at(0xDD09).unwrap().stored, None);
}

#[test]
fn only_a_chip_that_is_in_view_has_registers() {
    let mut c64 = with_banking();
    for address in [0x0002, 0x0400, 0xA000, 0xD800, 0xDE00, 0xE000] {
        assert_eq!(c64.register_at(address), None, "{address:04X}");
    }
    // Nor do the addresses after the last one.
    assert_eq!(c64.register_at(0xD02F), None);
    assert_eq!(c64.register_at(0xD41D), None);
    for port in [0x33, 0x34] {
        c64.bus_write(1, port);
        assert_eq!(c64.register_at(0xD020), None);
        assert!(c64.register_at(0x0001).is_some());
    }
}
