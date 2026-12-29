//! Names for the areas of memory.

use emu6502_machine::Region;

use crate::cartridge::Cartridge;

const fn regions_with(memory: &'static str) -> [Region; 9] {
    const fn region(name: &'static str, start: u16, end: u16) -> Region {
        Region { name, start, end }
    }
    [
        region("Zero page", 0x0000, 0x00FF),
        region("Stack", 0x0100, 0x01FF),
        region("Memory", 0x0200, 0x07FF),
        region("The same memory again", 0x0800, 0x1FFF),
        region("Video chip", 0x2000, 0x3FFF),
        region("Sound and controllers", 0x4000, 0x401F),
        region("Nothing", 0x4020, 0x5FFF),
        region(memory, 0x6000, 0x7FFF),
        region("Cartridge program", 0x8000, 0xFFFF),
    ]
}

static PLAIN: [Region; 9] = regions_with("Nothing");
static WITH_MEMORY: [Region; 9] = regions_with("Cartridge memory");
static WITH_BATTERY: [Region; 9] = regions_with("Saved memory");

pub(crate) fn regions(cartridge: &Cartridge) -> &'static [Region] {
    match (cartridge.prg_ram.is_empty(), cartridge.battery) {
        (true, _) => &PLAIN,
        (_, true) => &WITH_BATTERY,
        _ => &WITH_MEMORY,
    }
}
