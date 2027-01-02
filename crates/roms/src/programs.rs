//! The bundled programs, and the names their authors gave things.

use crate::source::{self, Source};

/// What a program runs on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Computer {
    /// A Commodore 64.
    C64,
    /// A Nintendo Entertainment System.
    Nes,
}

/// What someone needs to use a program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Controls {
    /// A joystick in control port 2.
    Joystick,
    /// The C64's keyboard.
    Keyboard,
    /// An NES controller, as the first player.
    Controller,
}

/// Something a program's author gave a name to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Name {
    /// Where it is.
    pub address: u16,
    /// The only bank it is in, for a cartridge that has something else at the
    /// same address in others.
    pub bank: Option<u16>,
    /// What it is called.
    pub name: &'static str,
    /// How many bytes it has, or `None` if it is code.
    pub size: Option<u16>,
}

/// A program that ships with the project.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Program {
    /// A short name with no spaces, for links and file names.
    pub id: &'static str,
    /// Its name, for showing to people.
    pub name: &'static str,
    /// What it is, in a sentence.
    pub description: &'static str,
    /// The computer it is for.
    pub computer: Computer,
    /// Its file: a `.prg` for [`C64::load_program`], or a `.nes` for
    /// `Cartridge::from_file`.
    ///
    /// [`C64::load_program`]: emu6502_c64::C64::load_program
    pub file: &'static [u8],
    /// The names of its routines and variables, one to a line, each after its
    /// address in hexadecimal. A bank's number may come first, as in `2:8011`.
    /// After the name is `code`, or else how many bytes it has. Easier to use
    /// through [`Program::names`].
    pub label_file: &'static str,
    /// A few debugger commands worth trying while it runs, for the web page's
    /// console. They use the program's own names, as in `break some_routine`.
    pub suggestions: &'static [&'static str],
    /// How it is meant to be used, so that an app can start it that way.
    pub controls: Controls,
}

impl Program {
    /// Every address with its name. Those for one bank only come first, bank by
    /// bank, and each group has its lowest address first.
    pub fn names(&self) -> impl Iterator<Item = Name> {
        self.label_file.lines().filter_map(|line| {
            let mut words = line.split(' ');
            let (bank, address) = place(words.next()?)?;
            Some(Name {
                address,
                bank,
                name: words.next()?,
                size: words.next()?.parse().ok(),
            })
        })
    }

    /// Every routine and variable with its address, in the same order.
    pub fn labels(&self) -> impl Iterator<Item = (u16, &'static str)> {
        self.names().map(|it| (it.address, it.name))
    }

    /// Only the names that are code: routines, and places inside them. A
    /// debugger can find the rest of the code from these.
    pub fn routines(&self) -> impl Iterator<Item = (u16, &'static str)> {
        self.names()
            .filter(|it| it.size.is_none())
            .map(|it| (it.address, it.name))
    }

    /// The name of whatever is at an address, if it has one. For a cartridge
    /// with several there, look through [`Program::names`] instead.
    pub fn label_at(&self, address: u16) -> Option<&'static str> {
        self.labels()
            .find(|&(at, _)| at == address)
            .map(|(_, name)| name)
    }

    /// What it was made from. This brings along the source of every program. To have
    /// only one, use its constant in [`source`](crate::source).
    pub fn source(&self) -> Source {
        match self.id {
            "turnip-patrol" => source::TURNIP_PATROL,
            "pellet-eater" => source::PELLET_EATER,
            "koi-pond" => source::KOI_POND,
            "basic" => source::MICROSOFT_BASIC,
            "deep-roots" => source::DEEP_ROOTS,
            "night-train" => source::NIGHT_TRAIN,
            "stained-glass" => source::STAINED_GLASS,
            other => panic!("{other} isn't one of the bundled programs"),
        }
    }

    /// The address of a routine or variable. For one bank's, write its number
    /// first: `2:move`.
    pub fn address_of(&self, name: &str) -> Option<u16> {
        let (bank, name) = match name.split_once(':') {
            Some((bank, name)) => (Some(bank.parse().ok()?), name),
            None => (None, name),
        };
        self.names()
            .find(|it| it.name == name && (bank.is_none() || it.bank == bank))
            .map(|it| it.address)
    }
}

/// Reads `0810` or `2:8011`.
fn place(text: &str) -> Option<(Option<u16>, u16)> {
    let (bank, address) = match text.split_once(':') {
        Some((bank, address)) => (Some(bank.parse().ok()?), address),
        None => (None, text),
    };
    Some((bank, u16::from_str_radix(address, 16).ok()?))
}

/// Pellet Eater, our own maze game. Its source is in `roms/pellet-eater`.
pub const PELLET_EATER: Program = Program {
    id: "pellet-eater",
    name: "Pellet Eater",
    description: "Gather pellets into your cheeks and get them home before the owls get you.",
    computer: Computer::C64,
    file: include_bytes!("../pellet-eater/pellet-eater.prg"),
    label_file: include_str!("../pellet-eater/pellet-eater.labels"),
    suggestions: &["poke lives 9", "break bank_pellets"],
    controls: Controls::Joystick,
};

/// Turnip Patrol, our own alien shooter. Its source is in `roms/turnip-patrol`.
pub const TURNIP_PATROL: Program = Program {
    id: "turnip-patrol",
    name: "Turnip Patrol",
    description: "Aliens are after your turnips. Shoot the thieves, and catch what they drop.",
    computer: Computer::C64,
    file: include_bytes!("../turnip-patrol/turnip-patrol.prg"),
    label_file: include_str!("../turnip-patrol/turnip-patrol.labels"),
    suggestions: &["poke fleet_speed ff", "break take_turnip"],
    controls: Controls::Joystick,
};

/// Koi Pond, our own demonstration of the C64's sprites and bitmaps. Its source is
/// in `roms/koi-pond`.
pub const KOI_POND: Program = Program {
    id: "koi-pond",
    name: "Koi Pond",
    description: "Twelve koi at dusk, from only eight sprites. Steer the duckling among them.",
    computer: Computer::C64,
    file: include_bytes!("../koi-pond/koi-pond.prg"),
    label_file: include_str!("../koi-pond/koi-pond.labels"),
    suggestions: &["break change_koi", "poke duck_y 90"],
    controls: Controls::Joystick,
};

/// BASIC, for writing programs, adapted from Microsoft's of 1978. Its source is
/// in `roms/basic`.
pub const MICROSOFT_BASIC: Program = Program {
    id: "basic",
    name: "BASIC",
    description: "Write a program of your own. Type RUN to try the one that's there.",
    computer: Computer::C64,
    file: include_bytes!("../basic/basic.prg"),
    label_file: include_str!("../basic/basic.labels"),
    suggestions: &["break print", "watch curlin"],
    controls: Controls::Keyboard,
};

/// Deep Roots, our own small adventure for the NES, whose world is in four banks.
/// Its source is in `roms/deep-roots`.
pub const DEEP_ROOTS: Program = Program {
    id: "deep-roots",
    name: "Deep Roots",
    description: "Dig for eight lost seeds in a world too big to see at once.",
    computer: Computer::Nes,
    file: include_bytes!("../deep-roots/deep-roots.nes"),
    label_file: include_str!("../deep-roots/deep-roots.labels"),
    suggestions: &["break choose_bank", "watch bank"],
    controls: Controls::Controller,
};

/// Night Train, our own railway for the NES, whose cartridge counts the picture's
/// lines. Its source is in `roms/night-train`.
pub const NIGHT_TRAIN: Program = Program {
    id: "night-train",
    name: "Night Train",
    description: "Drive the last train of the day, and stop where people wait.",
    computer: Computer::Nes,
    file: include_bytes!("../night-train/night-train.nes"),
    label_file: include_str!("../night-train/night-train.labels"),
    suggestions: &["break new_part", "watch speed"],
    controls: Controls::Controller,
};

/// Stained Glass, a window, a story and an organ for the NES, which the chip in its cartridge
/// draws and plays most of. Its source is in `roms/stained-glass`.
pub const STAINED_GLASS: Program = Program {
    id: "stained-glass",
    name: "Stained Glass",
    description: "See what the chip in a cartridge adds. Press A to take it away.",
    computer: Computer::Nes,
    file: include_bytes!("../stained-glass/stained-glass.nes"),
    label_file: include_str!("../stained-glass/stained-glass.labels"),
    suggestions: &["break next_third", "watch story_line"],
    controls: Controls::Controller,
};

/// Every bundled program. The web page opens on the first.
pub const PROGRAMS: &[Program] = &[
    TURNIP_PATROL,
    PELLET_EATER,
    KOI_POND,
    MICROSOFT_BASIC,
    DEEP_ROOTS,
    NIGHT_TRAIN,
    STAINED_GLASS,
];
