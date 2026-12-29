//! A C64 with a plain screen and eight solid sprites, for trying things on.

use emu6502_c64::{Machine, Roms, C64, WIDTH};

/// The first line of the picture that shows.
pub const FIRST_LINE: usize = 16;
/// Where the left edge of the picture is, in sprites' own numbers for places.
pub const LEFT_EDGE: i32 = -8;
/// The color of the background.
pub const BACKGROUND: u8 = 6;
/// The color of the border.
pub const BORDER: u8 = 14;

/// Registers of the video chip, as addresses.
pub const HIGH_PLACES: u16 = 0xD010;
pub const CONTROL_1: u16 = 0xD011;
pub const ON: u16 = 0xD015;
pub const CONTROL_2: u16 = 0xD016;
pub const TALL: u16 = 0xD017;
pub const INTERRUPTS: u16 = 0xD019;
pub const BEHIND: u16 = 0xD01B;
pub const MULTICOLOR: u16 = 0xD01C;
pub const WIDE: u16 = 0xD01D;
pub const TOUCHED_SPRITES: u16 = 0xD01E;
pub const TOUCHED_PICTURE: u16 = 0xD01F;

/// A C64 with no ROMs whose processor does nothing but read, showing an empty
/// screen. Every sprite is a solid block, in a color one more than its number.
pub fn c64() -> C64 {
    let mut c64 = C64::new(Roms::default());
    c64.ram[0x8000..0xC000].fill(0xEA); // NOP, and at the end a jump back
    c64.ram[0xBFFD..0xC000].copy_from_slice(&[0x4C, 0x00, 0x80]);
    c64.cpu.jump_to(0x8000);
    c64.cpu.sp = 0xFF;
    for (address, value) in [
        (0xDD02, 3),
        (0xDD00, 3), // The first 16K
        (CONTROL_1, 0x1B),
        (CONTROL_2, 0x08),
        (0xD018, 0x18), // The screen at $0400, and shapes at $2000
        (0xD020, BORDER),
        (0xD021, BACKGROUND),
    ] {
        c64.bus_write(address, value);
    }
    c64.ram[0x3000..0x3040].fill(0xFF);
    for number in 0..8 {
        c64.ram[0x07F8 + number] = (0x3000 / 64) as u8;
        c64.bus_write(0xD027 + number as u16, number as u8 + 1);
    }
    c64
}

/// Put a sprite somewhere. The text area starts at 24, 50.
pub fn place(c64: &mut C64, number: u16, x: u16, y: u8) {
    c64.bus_write(0xD000 + number * 2, x as u8);
    c64.bus_write(0xD001 + number * 2, y);
    let high = c64.peek(HIGH_PLACES) & !(1 << number) | ((x >> 8) as u8) << number;
    c64.bus_write(HIGH_PLACES, high);
}

pub fn frames(c64: &mut C64, count: u32) {
    for _ in 0..count {
        c64.run_frame(|_| false);
    }
}

/// The color at a place, counted as sprites' places are. A sprite's first line
/// is drawn one line below the number it was given.
pub fn color(c64: &C64, x: i32, y: usize) -> u8 {
    c64.vic.picture[(y + 1 - FIRST_LINE) * WIDTH + (x - LEFT_EDGE) as usize]
}

/// Draw a solid character, in white, at the third place on the third row.
pub fn draw_a_block(c64: &mut C64) {
    c64.ram[0x2008..0x2010].fill(0xFF);
    c64.ram[0x0400 + 82] = 1;
    c64.color_memory[82] = 1;
}
