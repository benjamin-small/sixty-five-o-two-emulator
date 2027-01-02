//! Names for the areas of memory.

use emu6502_machine::Region;

use crate::cartridge::{Board, Cartridge};

/// Everything from 4020 on is for the cartridge, which may leave some of it empty.
const NOTHING: &str = "Nothing in this cartridge";

const fn region(name: &'static str, start: u16, end: u16) -> Region {
    Region { name, start, end }
}

const fn regions_with(memory: &'static str) -> [Region; 9] {
    [
        region("Zero page", 0x0000, 0x00FF),
        region("Stack", 0x0100, 0x01FF),
        region("Memory", 0x0200, 0x07FF),
        region("The same memory again", 0x0800, 0x1FFF),
        region("Video chip", 0x2000, 0x3FFF),
        region("Sound, sprites and controllers", 0x4000, 0x401F),
        region(NOTHING, 0x4020, 0x5FFF),
        region(memory, 0x6000, 0x7FFF),
        region("Cartridge program", 0x8000, 0xFFFF),
    ]
}

/// The same for an MMC5, which listens and has memory below the rest.
const fn regions_of_mmc5(memory: &'static str) -> [Region; 11] {
    let [zero, stack, ram, again, video, sound, _, memory, program] = regions_with(memory);
    [
        zero,
        stack,
        ram,
        again,
        video,
        sound,
        region(NOTHING, 0x4020, 0x4FFF),
        region("The cartridge's chip", 0x5000, 0x5BFF),
        region("The chip's own memory", 0x5C00, 0x5FFF),
        memory,
        program,
    ]
}

static PLAIN: [Region; 9] = regions_with(NOTHING);
static WITH_MEMORY: [Region; 9] = regions_with("Cartridge memory");
static WITH_BATTERY: [Region; 9] = regions_with("Saved memory");
/// The cartridge has memory, but it doesn't answer now.
static MEMORY_OFF: [Region; 9] = regions_with("Cartridge memory switched off");

static MMC5_PLAIN: [Region; 11] = regions_of_mmc5(NOTHING);
static MMC5_WITH_MEMORY: [Region; 11] = regions_of_mmc5("Cartridge memory");
static MMC5_WITH_BATTERY: [Region; 11] = regions_of_mmc5("Saved memory");
static MMC5_MEMORY_OFF: [Region; 11] = regions_of_mmc5("Cartridge memory switched off");

pub(crate) fn regions(cartridge: &Cartridge) -> &'static [Region] {
    let is_mmc5 = matches!(cartridge.board, Board::Mmc5(_));
    let (usual, mmc5): (&[Region], &[Region]) = if cartridge.prg_ram.is_empty() {
        (&PLAIN, &MMC5_PLAIN)
    } else if cartridge.ram_offset(0x6000).is_none() {
        (&MEMORY_OFF, &MMC5_MEMORY_OFF)
    } else if cartridge.battery {
        (&WITH_BATTERY, &MMC5_WITH_BATTERY)
    } else {
        (&WITH_MEMORY, &MMC5_WITH_MEMORY)
    };
    if is_mmc5 {
        mmc5
    } else {
        usual
    }
}
