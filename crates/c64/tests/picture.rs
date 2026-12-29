//! How drawing the picture unfolds over time, and what it does to the
//! processor. `video.rs` checks what the pictures look like.

use emu6502_c64::{Machine, Roms, C64, CYCLES_PER_LINE, WIDTH};
use emu6502_roms::open_roms;

/// The first line of the picture that shows, and the first of the text.
const FIRST_LINE: usize = 16;
const FIRST_TEXT_LINE: usize = 51;

/// A C64 with no ROMs, running machine code at $1000 with the screen on.
fn with_code(code: &[u8]) -> C64 {
    let mut c64 = C64::new(Roms::default());
    c64.load(0x1000, code).unwrap();
    c64.cpu.jump_to(0x1000);
    c64.cpu.sp = 0xFF;
    c64.vic.registers[0x11] = 0x1B;
    c64.vic.registers[0x16] = 0x08;
    c64
}

fn frames(c64: &mut C64, count: u32) {
    for _ in 0..count {
        c64.run_frame(|_| false);
    }
}

/// The color in the middle of the left border on a line of the picture.
fn border_at(c64: &C64, line: usize) -> u8 {
    c64.vic.picture[(line - FIRST_LINE) * WIDTH + 12]
}

#[test]
fn a_paused_machine_shows_a_half_drawn_picture() {
    let mut c64 = with_code(&[0x4C, 0x00, 0x10]);
    c64.vic.registers[0x20] = 2;
    frames(&mut c64, 2);
    c64.vic.registers[0x20] = 5;
    c64.run_frame(|c64| c64.vic.line == 150);
    assert_eq!(border_at(&c64, 149), 5, "this frame");
    assert_eq!(border_at(&c64, 151), 2, "still the frame before");
}

#[test]
fn a_color_changed_at_line_150_shows_from_there_down() {
    #[rustfmt::skip]
    let mut c64 = with_code(&[
        0xA9, 150,              // loop: LDA #150
        0xCD, 0x12, 0xD0,       // wait: CMP $D012
        0xD0, 0xFB,             //       BNE wait
        0xA9, 0x07,             //       LDA #7
        0x8D, 0x21, 0xD0,       //       STA $D021
        0xA9, 10,               //       LDA #10
        0xCD, 0x12, 0xD0,       // top:  CMP $D012
        0xD0, 0xFB,             //       BNE top
        0xA9, 0x02,             //       LDA #2
        0x8D, 0x21, 0xD0,       //       STA $D021
        0x4C, 0x00, 0x10,       //       JMP loop
    ]);
    frames(&mut c64, 3);
    let middle = |line: usize| c64.vic.picture[(line - FIRST_LINE) * WIDTH + WIDTH / 2];
    assert!((60..150).all(|line| middle(line) == 2));
    assert!((151..240).all(|line| middle(line) == 7));
}

#[test]
fn fetching_characters_slows_the_processor() {
    // INC $02, BNE, INC $03, JMP: count rounds in 16 bits
    let code = [0xE6, 2, 0xD0, 2, 0xE6, 3, 0x4C, 0x00, 0x10];
    let paused_cycles = |control: u8| {
        let mut c64 = with_code(&code);
        c64.vic.registers[0x11] = control;
        frames(&mut c64, 2);
        let (mut paused, mut rounds) = (0u32, 0u32);
        let frame = c64.vic.frame;
        while c64.vic.frame == frame {
            if c64.tick().stalled {
                paused += 1;
            } else if c64.cpu.next_instruction() == Some(0x1000) {
                rounds += 1;
            }
        }
        (paused, rounds)
    };
    let (paused, rounds) = paused_cycles(0x1B);
    let (never_paused, more_rounds) = paused_cycles(0x0B);
    assert_eq!(never_paused, 0);
    // 25 rows, each pausing it for 40 to 43 cycles
    assert!((25 * 40..=25 * 43).contains(&paused), "{paused}");
    // A round takes 11 cycles, or a few more now and then
    let lost = more_rounds - rounds;
    assert!(lost.abs_diff(paused / 11) <= 2, "{lost} for {paused}");
}

#[test]
fn a_line_interrupt_arrives_once_a_frame_at_its_line() {
    let mut c64 = with_code(&[0x58, 0x4C, 0x01, 0x10]);
    // The handler acknowledges the interrupt: LSR $D019, RTI
    c64.load(0x2000, &[0x4E, 0x19, 0xD0, 0x40]).unwrap();
    c64.ram[0xFFFE..].copy_from_slice(&[0x00, 0x20]);
    c64.bus_write(0xD012, 100);
    c64.bus_write(0xD01A, 1);
    frames(&mut c64, 1);

    let mut arrivals = Vec::new();
    for _ in 0..3 * 312 * CYCLES_PER_LINE as u32 {
        let was_asking = c64.cpu.irq;
        c64.tick();
        if c64.cpu.irq && !was_asking {
            arrivals.push((c64.vic.line, c64.vic.cycle));
        }
    }
    assert_eq!(arrivals, [(100, 1); 3]);
}

#[test]
fn changing_one_character_changes_it_everywhere() {
    let mut c64 = with_code(&[0x4C, 0x00, 0x10]);
    c64.bus_write(0xDD00, 3); // The first 16K
    c64.bus_write(0xDD02, 3);
    c64.vic.registers[0x18] = 0x1C; // Characters at $3000
    c64.ram[0x0400] = 1;
    c64.ram[0x0400 + 41] = 1;
    c64.color_memory.fill(5);
    frames(&mut c64, 2);
    let lit = |c64: &C64| {
        let pixels = c64.vic.picture.iter().enumerate();
        let lit: Vec<(usize, usize)> = pixels
            .filter(|(_, &color)| color == 5)
            .map(|(at, _)| (at % WIDTH - 32, at / WIDTH + FIRST_LINE - FIRST_TEXT_LINE))
            .collect();
        lit
    };
    assert_eq!(lit(&c64), []);
    c64.ram[0x3000 + 8] = 0b1000_0001; // The top line of character 1
    frames(&mut c64, 2);
    assert_eq!(lit(&c64), [(0, 0), (7, 0), (8, 8), (15, 8)]);
}

/// Run on to a moment, and then change one of the video chip's registers.
fn at(c64: &mut C64, line: u16, cycle: u8, register: u16, value: u8) {
    c64.run_frame(|c64| (c64.vic.line, c64.vic.cycle) == (line, cycle));
    c64.bus_write(0xD000 + register, value);
}

#[test]
fn rows_switched_for_a_moment_still_close_the_bottom_border() {
    let middle_below = |line: u16, for_a_moment: bool| {
        let mut c64 = with_code(&[0x4C, 0x00, 0x10]);
        c64.vic.registers[0x20] = 14;
        c64.vic.registers[0x21] = 6;
        frames(&mut c64, 2);
        // Going to 24 rows here is too late to end them, and too early to end 25.
        at(&mut c64, 249, 1, 0x11, 0x13);
        if for_a_moment {
            at(&mut c64, 251, 30, 0x11, 0x1B);
            at(&mut c64, 251, 36, 0x11, 0x13);
        }
        c64.run_frame(|_| false);
        c64.vic.picture[(line as usize - FIRST_LINE) * WIDTH + WIDTH / 2]
    };
    assert_eq!(middle_below(260, false), 6, "the border stays open");
    assert_eq!(middle_below(251, true), 6, "not yet, on the line itself");
    assert_eq!(middle_below(252, true), 14, "from the line after");
}

#[test]
fn a_late_switch_to_40_columns_keeps_the_right_border_back() {
    let mut c64 = with_code(&[0x4C, 0x00, 0x10]);
    c64.vic.registers[0x16] = 0x00; // 38 columns
    c64.vic.registers[0x20] = 14;
    c64.vic.registers[0x21] = 6;
    frames(&mut c64, 2);
    // The next cycle draws the last dot before the border of 38 columns.
    at(&mut c64, 100, 55, 0x16, 0x08);
    c64.run_frame(|c64| c64.vic.line == 101);
    let line = &c64.vic.picture[(100 - FIRST_LINE) * WIDTH..][..WIDTH];
    assert_eq!(line.iter().rposition(|&color| color == 6), Some(32 + 319));
}

/// A C64 showing a bitmap from $2000, with colors from $0400.
fn with_bitmap() -> C64 {
    let mut c64 = with_code(&[0x4C, 0x00, 0x10]);
    c64.bus_write(0xDD00, 3); // The first 16K
    c64.bus_write(0xDD02, 3);
    c64.vic.registers[0x11] = 0x3B;
    c64.vic.registers[0x18] = 0x18;
    c64.vic.registers[0x21] = 6;
    c64
}

/// Eight pixels of the picture, from the start of a place on the screen.
fn eight_pixels(c64: &C64, column: usize, line: usize) -> &[u8] {
    let start = (FIRST_TEXT_LINE + line - FIRST_LINE) * WIDTH + 32 + column * 8;
    &c64.vic.picture[start..start + 8]
}

#[test]
fn a_bitmap_is_drawn_dot_by_dot() {
    let mut c64 = with_bitmap();
    c64.ram[0x0400 + 41] = 0x25; // Lit dots red, others green, in the second row
    c64.ram[0x2000 + 41 * 8 + 3] = 0b1010_0001;
    frames(&mut c64, 2);
    assert_eq!(eight_pixels(&c64, 1, 8 + 3), [2, 5, 2, 5, 5, 5, 5, 2]);
    assert_eq!(eight_pixels(&c64, 1, 8 + 4), [5; 8]);
}

#[test]
fn a_bitmap_can_have_four_colors_in_each_place() {
    let mut c64 = with_bitmap();
    c64.vic.registers[0x16] = 0x18;
    c64.ram[0x0400] = 0x25;
    c64.color_memory[0] = 7;
    c64.ram[0x2000] = 0b00_01_10_11;
    frames(&mut c64, 2);
    assert_eq!(eight_pixels(&c64, 0, 0), [6, 6, 2, 2, 5, 5, 7, 7]);
}

#[test]
fn a_row_forced_late_takes_colors_from_the_processors_wires() {
    // Nothing but NOPs, so all that is ever on the wires is $EA.
    let mut c64 = with_code(&[0xEA; 0x8000]);
    c64.vic.registers[0x11] = 0x1C;
    c64.color_memory.fill(5);
    at(&mut c64, 51, 14, 0x11, 0x1B); // This line needs a row after all
    c64.run_frame(|c64| c64.vic.line == 52);
    assert_eq!(c64.vic.row_characters[..4], [0xFF, 0xFF, 0xFF, 0]);
    assert_eq!(c64.vic.row_colors[..4], [0xA, 0xA, 0xA, 5]);
}

#[test]
fn open_roms_draw_their_prompt() {
    let mut c64 = C64::new(open_roms());
    assert!(c64.wait_for_prompt());
    let border = c64.vic.registers[0x20] & 0x0F;
    assert_eq!(border_at(&c64, 100), border);
    assert!(c64.vic.picture.iter().any(|&color| color != border));
}
