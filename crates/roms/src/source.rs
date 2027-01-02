//! The source of the bundled programs, for apps that show it.
//!
//! A program's machine code has none of its comments, and few of its names. This says
//! which line each byte came from, so that a debugger can show the two together:
//!
//! ```
//! use emu6502_roms::TURNIP_PATROL;
//!
//! let source = TURNIP_PATROL.source();
//! let line = source.line_at(TURNIP_PATROL.file.len() / 2).unwrap();
//! println!("{line}: {}", line.text());
//! ```
//!
//! It takes about 200 KB, but only in apps that ask for it. To have the source of one
//! program and no other, use its constant, such as [`TURNIP_PATROL`].

use core::fmt;

/// One file of a program's source.
#[derive(Debug, PartialEq, Eq)]
pub struct SourceFile {
    /// Where it is in this project, such as `roms/turnip-patrol/raiders.s`.
    pub path: &'static str,
    /// What it says.
    pub text: &'static str,
}

/// A program's source, and which of its lines made which bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Source {
    /// The files, in the order the assembler read them.
    pub files: &'static [SourceFile],
    /// Which line each byte of the program's file came from. The names of the files
    /// come first, then an empty line, then the bytes: `0002+3 6:17` says that the 3
    /// bytes from 0002 came from line 17 of file 6, counting files from 0. Easier to
    /// use through [`Source::lines`].
    pub line_file: &'static str,
}

/// A line of source, and some bytes that it made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourceLine {
    /// The file it is in.
    pub file: &'static SourceFile,
    /// Its number there, from 1.
    pub number: usize,
    /// Where those bytes start in the program's file.
    pub first: usize,
    /// How many there are. An instruction has up to 3, and a line that uses a macro
    /// can make many instructions.
    pub len: usize,
}

impl Source {
    /// Every line that made something, in the order of the program's file. A line
    /// that is repeated comes up each time.
    pub fn lines(&self) -> impl Iterator<Item = SourceLine> {
        let files = self.files;
        let mut rest = self.line_file.lines();
        // Go past the names of the files.
        rest.find(|line| line.is_empty());
        rest.filter_map(move |line| {
            let (bytes, place) = line.split_once(' ')?;
            let (first, len) = bytes.split_once('+')?;
            let (file, number) = place.split_once(':')?;
            Some(SourceLine {
                file: files.get(file.parse::<usize>().ok()?)?,
                number: number.parse().ok()?,
                first: usize::from_str_radix(first, 16).ok()?,
                len: len.parse().ok()?,
            })
        })
    }

    /// The line that made a byte of the program's file, if one did.
    ///
    /// A `.prg` starts with two bytes that say where the rest goes, so the byte at an
    /// address is at `address - start + 2`. A `.nes` has 16 bytes before its first
    /// bank, so there it is at `16 + window.offset + address - window.start`, with the
    /// window that shows the address.
    pub fn line_at(&self, offset: usize) -> Option<SourceLine> {
        self.lines()
            .find(|line| (line.first..line.first + line.len).contains(&offset))
    }
}

impl SourceLine {
    /// What the line says.
    pub fn text(&self) -> &'static str {
        self.file.text.lines().nth(self.number - 1).unwrap_or("")
    }
}

/// `roms/turnip-patrol/raiders.s:174`
impl fmt::Display for SourceLine {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}:{}", self.file.path, self.number)
    }
}

/// Reads some files of source, by their paths in this project.
macro_rules! files {
    ($($path:literal),+ $(,)?) => {
        &[$(SourceFile {
            path: $path,
            text: include_str!(concat!("../../../", $path)),
        }),+]
    };
}

/// The source of Pellet Eater.
pub const PELLET_EATER: Source = Source {
    files: files!(
        "roms/pellet-eater/main.s",
        "roms/shared/hardware.inc",
        "roms/pellet-eater/memory.inc",
        "roms/pellet-eater/variables.inc",
        "roms/shared/sid.inc",
        "roms/shared/notes.inc",
        "roms/shared/start.s",
        "roms/pellet-eater/rules.s",
        "roms/pellet-eater/maze.s",
        "roms/pellet-eater/hamster.s",
        "roms/pellet-eater/owls.s",
        "roms/pellet-eater/demo.s",
        "roms/pellet-eater/draw.s",
        "roms/shared/pictures.s",
        "roms/pellet-eater/art.s",
        "roms/shared/pictures.inc",
        "roms/shared/letters.s",
        "roms/pellet-eater/status.s",
        "roms/shared/score.s",
        "roms/shared/say.s",
        "roms/pellet-eater/effects.s",
        "roms/shared/sid.s",
    ),
    line_file: include_str!("../pellet-eater/pellet-eater.lines"),
};

/// The source of Turnip Patrol.
pub const TURNIP_PATROL: Source = Source {
    files: files!(
        "roms/turnip-patrol/main.s",
        "roms/shared/hardware.inc",
        "roms/turnip-patrol/memory.inc",
        "roms/turnip-patrol/variables.inc",
        "roms/shared/sid.inc",
        "roms/shared/notes.inc",
        "roms/shared/start.s",
        "roms/turnip-patrol/rules.s",
        "roms/turnip-patrol/levels.s",
        "roms/turnip-patrol/mole.s",
        "roms/turnip-patrol/fleet.s",
        "roms/turnip-patrol/raiders.s",
        "roms/turnip-patrol/things.s",
        "roms/turnip-patrol/patch.s",
        "roms/turnip-patrol/demo.s",
        "roms/turnip-patrol/draw.s",
        "roms/shared/pictures.s",
        "roms/turnip-patrol/art.s",
        "roms/shared/pictures.inc",
        "roms/shared/letters.s",
        "roms/turnip-patrol/status.s",
        "roms/shared/score.s",
        "roms/shared/say.s",
        "roms/turnip-patrol/effects.s",
        "roms/shared/sid.s",
    ),
    line_file: include_str!("../turnip-patrol/turnip-patrol.lines"),
};

/// The source of Koi Pond.
pub const KOI_POND: Source = Source {
    files: files!(
        "roms/koi-pond/main.s",
        "roms/shared/hardware.inc",
        "roms/shared/pictures.inc",
        "roms/koi-pond/variables.inc",
        "roms/shared/sid.inc",
        "roms/shared/notes.inc",
        "roms/shared/start.s",
        "roms/koi-pond/art.s",
        "roms/koi-pond/memory.inc",
        "roms/koi-pond/shapes.s",
        "roms/koi-pond/paint.s",
        "roms/koi-pond/koi.s",
        "roms/koi-pond/duckling.s",
        "roms/koi-pond/show.s",
        "roms/shared/sid.s",
        "roms/koi-pond/music.s",
    ),
    line_file: include_str!("../koi-pond/koi-pond.lines"),
};

/// The source of BASIC.
pub const MICROSOFT_BASIC: Source = Source {
    files: files!(
        "roms/basic/main.s",
        "roms/basic/macros.inc",
        "roms/basic/constants.inc",
        "roms/basic/system.inc",
        "roms/basic/zero_page.inc",
        "roms/basic/words.s",
        "roms/basic/storage.s",
        "roms/basic/ready.s",
        "roms/basic/statements.s",
        "roms/basic/print.s",
        "roms/basic/input.s",
        "roms/basic/formulas.s",
        "roms/basic/variables.s",
        "roms/basic/strings.s",
        "roms/basic/memory.s",
        "roms/basic/arithmetic.s",
        "roms/basic/numbers.s",
        "roms/basic/functions.s",
        "roms/basic/begin.s",
        "roms/basic/c64.s",
    ),
    line_file: include_str!("../basic/basic.lines"),
};

/// The source of Deep Roots.
pub const DEEP_ROOTS: Source = Source {
    files: files!(
        "roms/deep-roots/main.s",
        "roms/shared/nes.inc",
        "roms/shared/sound.inc",
        "roms/shared/notes.inc",
        "roms/deep-roots/region.inc",
        "roms/deep-roots/variables.inc",
        "roms/deep-roots/art.s",
        "roms/shared/letters.s",
        "roms/deep-roots/cartridge.s",
        "roms/deep-roots/screens.s",
        "roms/deep-roots/mole.s",
        "roms/deep-roots/creatures.s",
        "roms/deep-roots/sprites.s",
        "roms/deep-roots/saving.s",
        "roms/deep-roots/title.s",
        "roms/deep-roots/demo.s",
        "roms/deep-roots/effects.s",
        "roms/shared/sound.s",
        "roms/deep-roots/garden.s",
        "roms/deep-roots/roots.s",
        "roms/deep-roots/cellar.s",
        "roms/deep-roots/caves.s",
    ),
    line_file: include_str!("../deep-roots/deep-roots.lines"),
};

/// The source of Night Train.
pub const NIGHT_TRAIN: Source = Source {
    files: files!(
        "roms/night-train/main.s",
        "roms/shared/nes.inc",
        "roms/shared/sound.inc",
        "roms/shared/notes.inc",
        "roms/night-train/variables.inc",
        "roms/night-train/sky-tiles.s",
        "roms/night-train/hill-tiles.s",
        "roms/night-train/train-tiles.s",
        "roms/night-train/wheel-tiles.s",
        "roms/night-train/ground-tiles.s",
        "roms/night-train/sprite-tiles.s",
        "roms/night-train/parts.s",
        "roms/night-train/line.s",
        "roms/night-train/driving.s",
        "roms/night-train/driver.s",
        "roms/night-train/people.s",
        "roms/night-train/ground.s",
        "roms/night-train/sky.s",
        "roms/night-train/scene.s",
        "roms/night-train/sprites.s",
        "roms/night-train/noises.s",
        "roms/shared/sound.s",
    ),
    line_file: include_str!("../night-train/night-train.lines"),
};

/// The source of Stained Glass.
pub const STAINED_GLASS: Source = Source {
    files: files!(
        "roms/stained-glass/main.s",
        "roms/shared/nes.inc",
        "roms/stained-glass/mmc5.inc",
        "roms/stained-glass/variables.inc",
        "roms/stained-glass/window.s",
        "roms/stained-glass/letters.s",
        "roms/stained-glass/draw.s",
        "roms/stained-glass/glass.s",
        "roms/stained-glass/alone.s",
        "roms/stained-glass/story.s",
        "roms/stained-glass/organ.s",
        "roms/shared/notes.inc",
    ),
    line_file: include_str!("../stained-glass/stained-glass.lines"),
};
