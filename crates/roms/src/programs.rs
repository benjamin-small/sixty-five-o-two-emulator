//! The bundled programs, and the names their authors gave things.

/// What someone needs to use a program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Controls {
    /// A joystick in control port 2.
    Joystick,
    /// The C64's keyboard.
    Keyboard,
}

/// A C64 program that ships with the project.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Program {
    /// A short name with no spaces, for links and file names.
    pub id: &'static str,
    /// Its name, for showing to people.
    pub name: &'static str,
    /// What it is, in a sentence.
    pub description: &'static str,
    /// The contents of its `.prg` file, for [`C64::load_program`].
    ///
    /// [`C64::load_program`]: emu6502_c64::C64::load_program
    pub prg: &'static [u8],
    /// The names of its routines and variables, one to a line, each after its
    /// address in hexadecimal. After that is `code`, or else how many bytes it
    /// has. Easier to use through [`Program::names`].
    pub label_file: &'static str,
    /// A few debugger commands worth trying while it runs, for the web page's
    /// console. They use the program's own names, as in `break some_routine`.
    pub suggestions: &'static [&'static str],
    /// How it is meant to be used, so that an app can start it that way.
    pub controls: Controls,
}

impl Program {
    /// Every routine and variable with its address, lowest address first.
    pub fn labels(&self) -> impl Iterator<Item = (u16, &'static str)> {
        self.names().map(|(address, name, _)| (address, name))
    }

    /// Only the names that are code: routines, and places inside them. A
    /// debugger can find the rest of the code from these.
    pub fn routines(&self) -> impl Iterator<Item = (u16, &'static str)> {
        self.names()
            .filter(|&(_, _, size)| size.is_none())
            .map(|(address, name, _)| (address, name))
    }

    /// Every address with its name, lowest address first. Variables and tables
    /// have a size in bytes, and code has none.
    pub fn names(&self) -> impl Iterator<Item = (u16, &'static str, Option<u16>)> {
        self.label_file.lines().filter_map(|line| {
            let mut words = line.split(' ');
            let address = u16::from_str_radix(words.next()?, 16).ok()?;
            Some((address, words.next()?, words.next()?.parse().ok()))
        })
    }

    /// The name of whatever is at an address, if it has one.
    pub fn label_at(&self, address: u16) -> Option<&'static str> {
        self.labels()
            .find(|&(at, _)| at == address)
            .map(|(_, name)| name)
    }

    /// The address of a routine or variable.
    pub fn address_of(&self, name: &str) -> Option<u16> {
        self.labels()
            .find(|&(_, label)| label == name)
            .map(|(address, _)| address)
    }
}

/// Pellet Eater, our own maze game. Its source is in `roms/pellet-eater`.
pub const PELLET_EATER: Program = Program {
    id: "pellet-eater",
    name: "Pellet Eater",
    description: "Gather pellets into your cheeks and get them home before the owls get you.",
    prg: include_bytes!("../pellet-eater/pellet-eater.prg"),
    label_file: include_str!("../pellet-eater/pellet-eater.labels"),
    suggestions: &["poke lives 9", "break bank_pellets"],
    controls: Controls::Joystick,
};

/// Turnip Patrol, our own alien shooter. Its source is in `roms/turnip-patrol`.
pub const TURNIP_PATROL: Program = Program {
    id: "turnip-patrol",
    name: "Turnip Patrol",
    description: "Aliens are after your turnips. Shoot the thieves, and catch what they drop.",
    prg: include_bytes!("../turnip-patrol/turnip-patrol.prg"),
    label_file: include_str!("../turnip-patrol/turnip-patrol.labels"),
    suggestions: &["poke fleet_speed ff", "break take_turnip"],
    controls: Controls::Joystick,
};

/// BASIC, for writing programs, adapted from Microsoft's of 1978. Its source is
/// in `roms/basic`.
pub const MICROSOFT_BASIC: Program = Program {
    id: "basic",
    name: "BASIC",
    description: "Write a program of your own. Type RUN to try the one that's there.",
    prg: include_bytes!("../basic/basic.prg"),
    label_file: include_str!("../basic/basic.labels"),
    suggestions: &["break print", "watch curlin"],
    controls: Controls::Keyboard,
};

/// Every bundled program. The web page opens on the first.
pub const PROGRAMS: &[Program] = &[TURNIP_PATROL, PELLET_EATER, MICROSOFT_BASIC];
