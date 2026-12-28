//! The bundled programs, and the names their authors gave things.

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
    /// address in hexadecimal. Easier to use through [`Program::labels`].
    pub label_file: &'static str,
    /// A few debugger commands worth trying while it runs, for the web page's
    /// console. They use the program's own names, as in `break some_routine`.
    pub suggestions: &'static [&'static str],
}

impl Program {
    /// Every routine and variable with its address, lowest address first.
    pub fn labels(&self) -> impl Iterator<Item = (u16, &'static str)> {
        self.label_file.lines().filter_map(|line| {
            let (address, name) = line.split_once(' ')?;
            Some((u16::from_str_radix(address, 16).ok()?, name))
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
};

/// Turnip Patrol, our own alien shooter. Its source is in `roms/turnip-patrol`.
pub const TURNIP_PATROL: Program = Program {
    id: "turnip-patrol",
    name: "Turnip Patrol",
    description: "Aliens are after your turnips. Shoot the thieves, and catch what they drop.",
    prg: include_bytes!("../turnip-patrol/turnip-patrol.prg"),
    label_file: include_str!("../turnip-patrol/turnip-patrol.labels"),
    suggestions: &["poke fleet_speed ff", "break take_turnip"],
};

/// Every bundled program.
pub const PROGRAMS: &[Program] = &[PELLET_EATER, TURNIP_PATROL];
