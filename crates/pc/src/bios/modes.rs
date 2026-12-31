//! What the BIOS puts in the video card for each of its modes.

use crate::Video;

/// How a mode keeps its picture in the card's memory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Text,
    /// Two bits for each dot, side by side.
    Pairs,
    /// One bit for each dot in each plane that it uses.
    Planes,
    /// A byte for each dot.
    Bytes,
}

/// One of the BIOS's modes.
#[derive(Debug, Clone, Copy)]
pub(super) struct Mode {
    pub number: u8,
    pub kind: Kind,
    /// How many letters fit, across and down.
    pub columns: u16,
    pub rows: u8,
    /// How many lines a letter has.
    pub letter: u8,
    /// How much memory one page takes.
    pub page_size: u16,
    /// How many pages there are.
    pub pages: u8,
    general: u8,
    sequencer: [u8; 5],
    controller: [u8; 25],
    graphics: [u8; 9],
    attributes: Attributes,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Attributes {
    /// The usual 16 colors of the 64 that an EGA card has.
    Usual,
    /// The same, by the numbers that modes with 200 lines have for them.
    Simple,
    /// Cyan, magenta and white.
    Four,
    /// Black, and one more, by its number.
    TwoOf(u8),
    /// Each color stands for itself.
    Same,
}

impl Attributes {
    fn registers(self) -> [u8; 21] {
        let mut all = [0; 21];
        for (index, color) in (0_u8..16).zip(&mut all) {
            *color = match self {
                Self::Usual if index == 6 => 0x14,
                Self::Usual if index >= 8 => 0x30 + index,
                Self::Usual | Self::Same => index,
                Self::Simple => index & 7 | (index & 8) << 1,
                Self::Four => [0, 0x13, 0x15, 0x17, 2, 4, 6, 7]
                    .get(index as usize)
                    .copied()
                    .unwrap_or(index + 8),
                Self::TwoOf(color) => color * (index != 0) as u8,
            };
        }
        // Graphics, and every plane counts.
        all[16] = 1;
        all[18] = 15;
        match self {
            Self::Four => all[18] = 3,
            Self::TwoOf(0x17) => all[18] = 1,
            Self::Same => all[16] = 0x41,
            _ => {}
        }
        all
    }
}

/// 200 lines, each of which is drawn twice, in 40 or 80 columns.
const fn lines_200(is_wide: bool) -> [u8; 25] {
    let mut all = if is_wide { WIDE } else { NARROW };
    let ends = [
        (6, 0xBF),
        (7, 0x1F),
        (9, 0xC0),
        (16, 0x9C),
        (17, 0x8E),
        (18, 0x8F),
        (21, 0x96),
        (22, 0xB9),
        (23, 0xE3),
    ];
    let mut index = 0;
    while index < ends.len() {
        all[ends[index].0] = ends[index].1;
        index += 1;
    }
    all
}

const fn with<const N: usize>(mut all: [u8; 25], changes: [(usize, u8); N]) -> [u8; 25] {
    let mut index = 0;
    while index < N {
        all[changes[index].0] = changes[index].1;
        index += 1;
    }
    all
}

/// The columns of a line, for 80 and for 40 letters.
const WIDE: [u8; 25] = with(
    [0; 25],
    [
        (0, 0x5F),
        (1, 79),
        (2, 80),
        (3, 0x82),
        (4, 0x54),
        (5, 0x80),
        (19, 40),
        (24, 0xFF),
    ],
);
const NARROW: [u8; 25] = with(
    [0; 25],
    [
        (0, 0x2D),
        (1, 39),
        (2, 40),
        (3, 0x90),
        (4, 0x2B),
        (5, 0x80),
        (19, 20),
        (24, 0xFF),
    ],
);
/// 480 lines.
const TALL: [u8; 25] = with(
    WIDE,
    [
        (6, 0x0B),
        (7, 0x3E),
        (9, 0x40),
        (16, 0xEA),
        (17, 0x8C),
        (18, 0xDF),
        (21, 0xE7),
        (22, 0x04),
        (23, 0xE3),
    ],
);
/// Letters of 16 lines, in 400.
const fn text(is_wide: bool) -> [u8; 25] {
    with(
        lines_200(is_wide),
        [
            (4, if is_wide { 0x55 } else { 0x2B }),
            (5, if is_wide { 0x81 } else { 0xA0 }),
            (9, 0x4F),
            (10, 13),
            (11, 14),
            (20, 0x1F),
            (23, 0xA3),
        ],
    )
}

const PLANES: [u8; 9] = [0, 0, 0, 0, 0, 0, 5, 15, 0xFF];

const TEXT: Mode = Mode {
    number: 3,
    kind: Kind::Text,
    columns: 80,
    rows: 25,
    letter: 16,
    page_size: 0x1000,
    pages: 8,
    general: 0x67,
    sequencer: [3, 0, 3, 0, 2],
    controller: text(true),
    graphics: [0, 0, 0, 0, 0, 0x10, 0x0E, 0, 0xFF],
    attributes: Attributes::Usual,
};
const NARROW_TEXT: Mode = Mode {
    number: 1,
    columns: 40,
    page_size: 0x800,
    sequencer: [3, 8, 3, 0, 2],
    controller: text(false),
    ..TEXT
};
const FOUR_COLORS: Mode = Mode {
    number: 4,
    kind: Kind::Pairs,
    columns: 40,
    rows: 25,
    letter: 8,
    page_size: 0x4000,
    pages: 1,
    general: 0x63,
    sequencer: [3, 9, 3, 0, 2],
    controller: with(lines_200(false), [(9, 0xC1), (23, 0xA2)]),
    graphics: [0, 0, 0, 0, 0, 0x30, 0x0F, 0, 0xFF],
    attributes: Attributes::Four,
};
const EGA: Mode = Mode {
    number: 0x0D,
    kind: Kind::Planes,
    columns: 40,
    rows: 25,
    letter: 8,
    page_size: 0x2000,
    pages: 8,
    general: 0x63,
    sequencer: [3, 9, 15, 0, 6],
    controller: lines_200(false),
    graphics: PLANES,
    attributes: Attributes::Simple,
};
const VGA: Mode = Mode {
    number: 0x12,
    columns: 80,
    rows: 30,
    letter: 16,
    page_size: 0xA000,
    pages: 1,
    general: 0xE3,
    sequencer: [3, 1, 15, 0, 6],
    controller: TALL,
    attributes: Attributes::Usual,
    ..EGA
};

const MODES: [Mode; 13] = [
    // On a color screen, these first two only differ from the next in name.
    Mode {
        number: 0,
        ..NARROW_TEXT
    },
    NARROW_TEXT,
    Mode { number: 2, ..TEXT },
    TEXT,
    FOUR_COLORS,
    Mode {
        number: 5,
        ..FOUR_COLORS
    },
    Mode {
        number: 6,
        kind: Kind::Planes,
        columns: 80,
        sequencer: [3, 1, 1, 0, 6],
        controller: with(lines_200(true), [(9, 0xC1), (23, 0xC2)]),
        graphics: [0, 0, 0, 0, 0, 0, 0x0D, 0, 0xFF],
        attributes: Attributes::TwoOf(0x17),
        ..FOUR_COLORS
    },
    EGA,
    Mode {
        number: 0x0E,
        columns: 80,
        page_size: 0x4000,
        pages: 4,
        sequencer: [3, 1, 15, 0, 6],
        controller: lines_200(true),
        ..EGA
    },
    Mode {
        number: 0x10,
        rows: 25,
        letter: 14,
        page_size: 0x8000,
        pages: 2,
        general: 0xA3,
        controller: with(
            lines_200(true),
            [
                (9, 0x40),
                (16, 0x83),
                (17, 0x85),
                (18, 0x5D),
                (20, 0x0F),
                (21, 0x63),
                (22, 0xBA),
            ],
        ),
        ..VGA
    },
    Mode {
        number: 0x11,
        controller: with(TALL, [(23, 0xC3)]),
        graphics: [0, 0, 0, 0, 0, 0, 5, 1, 0xFF],
        attributes: Attributes::TwoOf(0x3F),
        ..VGA
    },
    VGA,
    Mode {
        number: 0x13,
        kind: Kind::Bytes,
        columns: 40,
        general: 0x63,
        page_size: 0x2000,
        sequencer: [3, 1, 15, 0, 14],
        controller: with(lines_200(true), [(9, 0x41), (20, 0x40), (23, 0xA3)]),
        graphics: [0, 0, 0, 0, 0, 0x40, 5, 15, 0xFF],
        attributes: Attributes::Same,
        ..EGA
    },
];

impl Mode {
    /// The mode with a number, if there is one.
    pub fn numbered(number: u8) -> Option<&'static Self> {
        MODES.iter().find(|mode| mode.number == number)
    }

    /// Set the card up for it.
    pub fn choose(&self, video: &mut Video) {
        video.general = self.general;
        video.sequencer = self.sequencer;
        video.controller = self.controller;
        video.graphics = self.graphics;
        video.attributes = self.attributes.registers();
        if self.kind == Kind::Text {
            // Blinking, and lines that join.
            video.attributes[16] = 0x0C;
            video.attributes[19] = 8;
        }
        video.color_mask = 0xFF;
        video.latches = [0; 4];
        video.chosen = crate::video::Chosen {
            attribute: 0x20,
            ..Default::default()
        };
        video.ignored.clear();
    }

    /// The colors that it starts with.
    pub fn colors(&self) -> [[u8; 3]; 256] {
        let mut all = [[0; 3]; 256];
        match self.attributes {
            Attributes::Same => {
                for (index, color) in all.iter_mut().enumerate() {
                    *color = one_of_256(index as u8);
                }
            }
            Attributes::Usual | Attributes::TwoOf(0x3F) => {
                for (index, color) in (0..64).zip(&mut all) {
                    *color = one_of_64(index);
                }
            }
            _ => {
                for (index, color) in (0..64).zip(&mut all) {
                    *color = one_of_16(index & 7 | index >> 1 & 8);
                }
            }
        }
        all
    }
}

/// An EGA card's colors: two bits each for red, green and blue.
fn one_of_64(index: u8) -> [u8; 3] {
    [2, 1, 0].map(|bit| (index >> bit & 1) * 42 + (index >> (bit + 3) & 1) * 21)
}

/// The first color card's colors. Its dark yellow was made brown.
fn one_of_16(index: u8) -> [u8; 3] {
    if index == 6 {
        return [42, 21, 0];
    }
    [2, 1, 0].map(|bit| (index >> bit & 1) * 42 + (index >> 3) * 21)
}

/// A VGA card's colors: those 16, then grays, then 24 around the color wheel, in three
/// strengths, bright, dimmer and dark.
fn one_of_256(index: u8) -> [u8; 3] {
    const GRAYS: [u8; 16] = [0, 5, 8, 11, 14, 17, 20, 24, 28, 32, 36, 40, 45, 50, 56, 63];
    const STEPS: [[u8; 5]; 9] = [
        [0, 16, 31, 47, 63],
        [31, 39, 47, 55, 63],
        [45, 49, 54, 58, 63],
        [0, 7, 14, 21, 28],
        [14, 17, 21, 24, 28],
        [20, 22, 24, 26, 28],
        [0, 4, 8, 12, 16],
        [8, 10, 12, 14, 16],
        [11, 12, 13, 15, 16],
    ];
    match index {
        0..=15 => return one_of_16(index),
        16..=31 => return [GRAYS[index as usize - 16]; 3],
        248.. => return [0; 3],
        _ => {}
    }
    let (steps, hue) = (&STEPS[(index as usize - 32) / 24], (index - 32) % 24);
    // Each part goes up for four, stays for eight, goes down for four and stays away for eight.
    // Blue is at its best at the start.
    [0, 8, 16].map(|start| {
        let along = (hue + 24 - start) as usize % 24;
        steps[match along {
            0..=3 => along,
            4..=12 => 4,
            13..=15 => 16 - along,
            _ => 0,
        }]
    })
}
