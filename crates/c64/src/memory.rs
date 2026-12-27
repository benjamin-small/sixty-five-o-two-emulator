//! What the processor sees at each address.

use alloc::vec::Vec;

use emu6502_machine::Region;

/// The system software. Each ROM is optional: without it, the RAM underneath
/// shows through. A program that brings everything it needs runs without any.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Roms {
    /// 8K at `$E000`: the routines programs call for input and output.
    pub kernal: Option<Vec<u8>>,
    /// 8K at `$A000`: the BASIC language.
    pub basic: Option<Vec<u8>>,
    /// 4K of character shapes, which the video chip reads.
    pub characters: Option<Vec<u8>>,
}

/// The processor's own input and output pins, at addresses `$0000` and
/// `$0001`. The lowest three choose what the processor sees in memory.
///
/// After power on they are all inputs, so the three float high and the ROMs
/// are visible.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProcessorPort {
    /// `$0000`: which pins are outputs (1) and which are inputs (0).
    pub direction: u8,
    /// `$0001`: the values to put on the output pins.
    pub data: u8,
    /// The last value put on each pin. A pin that is turned into an input with
    /// nothing connected keeps its value for a while; here, for good.
    pub held: u8,
}

impl ProcessorPort {
    /// Pins that read as 1 when nothing drives them: the three banking pins
    /// and the cassette button.
    const PULLED_UP: u8 = 0b0001_0111;
    /// The cassette motor pin, which reads as 0 when nothing drives it.
    const PULLED_DOWN: u8 = 0b0010_0000;

    /// What reading `$0001` gives.
    pub fn read(&self) -> u8 {
        let inputs = (self.held | Self::PULLED_UP) & !Self::PULLED_DOWN;
        (self.data & self.direction) | (inputs & !self.direction)
    }

    /// Set one of the two registers.
    pub fn write(&mut self, address: u16, value: u8) {
        if address == 0 {
            self.direction = value;
        } else {
            self.data = value;
        }
        self.held = (self.held & !self.direction) | (self.data & self.direction);
    }

    /// Whether BASIC is visible at `$A000`.
    pub fn shows_basic(&self) -> bool {
        self.read() & 0b011 == 0b011
    }

    /// Whether the KERNAL is visible at `$E000`.
    pub fn shows_kernal(&self) -> bool {
        self.read() & 0b010 != 0
    }

    /// What is visible at `$D000` to `$DFFF`.
    pub fn at_d000(&self) -> Shown {
        match self.read() & 0b111 {
            0b000 | 0b100 => Shown::Ram,
            0b001..=0b011 => Shown::Characters,
            _ => Shown::Chips,
        }
    }
}

/// What the processor sees at `$D000` to `$DFFF`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shown {
    /// Plain memory.
    Ram,
    /// The character shapes.
    Characters,
    /// The registers of the video, sound and timer chips, and color memory.
    Chips,
}

const AREAS: usize = 15;

/// The named areas of memory for one setting of the banking pins.
const fn areas(basic: bool, kernal: bool, d000: Shown) -> [Region; AREAS] {
    const fn area(name: &'static str, start: u16, end: u16) -> Region {
        Region { name, start, end }
    }
    const fn pick(d000: Shown, chip: &'static str) -> &'static str {
        match d000 {
            Shown::Ram => "RAM",
            Shown::Characters => "Character ROM",
            Shown::Chips => chip,
        }
    }
    [
        area("Processor port", 0x0000, 0x0001),
        area("Zero page", 0x0002, 0x00FF),
        area("Stack", 0x0100, 0x01FF),
        area("System variables", 0x0200, 0x03FF),
        area("Screen memory", 0x0400, 0x07FF),
        area("Program memory", 0x0800, 0x9FFF),
        area(if basic { "BASIC ROM" } else { "RAM" }, 0xA000, 0xBFFF),
        area("RAM", 0xC000, 0xCFFF),
        area(pick(d000, "Video chip"), 0xD000, 0xD3FF),
        area(pick(d000, "Sound chip"), 0xD400, 0xD7FF),
        area(pick(d000, "Color memory"), 0xD800, 0xDBFF),
        area(pick(d000, "Timer chip 1"), 0xDC00, 0xDCFF),
        area(pick(d000, "Timer chip 2"), 0xDD00, 0xDDFF),
        area(pick(d000, "Expansion"), 0xDE00, 0xDFFF),
        area(if kernal { "KERNAL ROM" } else { "RAM" }, 0xE000, 0xFFFF),
    ]
}

const fn areas_for_each_d000(basic: bool, kernal: bool) -> [[Region; AREAS]; 3] {
    [
        areas(basic, kernal, Shown::Ram),
        areas(basic, kernal, Shown::Characters),
        areas(basic, kernal, Shown::Chips),
    ]
}

static REGIONS: [[[Region; AREAS]; 3]; 4] = [
    areas_for_each_d000(false, false),
    areas_for_each_d000(false, true),
    areas_for_each_d000(true, false),
    areas_for_each_d000(true, true),
];

/// The memory areas the processor sees right now.
pub(crate) fn regions(port: &ProcessorPort, roms: &Roms) -> &'static [Region] {
    let basic = port.shows_basic() && roms.basic.is_some();
    let kernal = port.shows_kernal() && roms.kernal.is_some();
    let d000 = match port.at_d000() {
        Shown::Characters if roms.characters.is_none() => Shown::Ram,
        shown => shown,
    };
    &REGIONS[basic as usize * 2 + kernal as usize][d000 as usize]
}
