//! Programs for a PC with DOS.
//!
//! [`KEEPERS_LIGHT`] is a game, [`COUNT`] a small tool, and [`CROSSING`] shows what 32-bit
//! programs do. They are our own, and written to be read. The rest are Microsoft's, from its MS-DOS repository, under its MIT license. With
//! [`MASM`] and [`LINK`] you can build DOS programs in the emulator, which is how ours are made.

/// A DOS program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DosProgram {
    /// A short name with no spaces, for links.
    pub id: &'static str,
    /// What to call it.
    pub title: &'static str,
    /// Its file's name.
    pub name: &'static str,
    /// What it does, in a sentence.
    pub description: &'static str,
    /// What to type after its name, such as `<file>`.
    pub arguments: &'static str,
    /// The file.
    pub file: &'static [u8],
    /// What the linker wrote about where its routines and variables are, if we have that.
    pub map: Option<&'static str>,
}

impl DosProgram {
    /// Where a routine or variable is: its segment, counted from the program's first one, and
    /// its offset there. Add the segment that the program was loaded at.
    pub fn address_of(&self, name: &str) -> Option<(u16, u16)> {
        // Lines such as ` 0077:09C2       turn`.
        self.map?.lines().find_map(|line| {
            let mut words = line.split_whitespace();
            let (segment, offset) = words.next()?.split_once(':')?;
            if words.next() != Some(name) {
                return None;
            }
            let number = |digits| u16::from_str_radix(digits, 16).ok();
            Some((number(segment)?, number(offset)?))
        })
    }
}

/// Our own: a game for a VGA card, in which you keep a lighthouse. Its source is in
/// `roms/keepers-light`.
pub static KEEPERS_LIGHT: DosProgram = DosProgram {
    id: "keepers-light",
    title: "Keeper's Light",
    name: "KEEPER.EXE",
    description: "Light the way home for boats at night.",
    arguments: "",
    file: include_bytes!("../keepers-light/KEEPER.EXE"),
    map: Some(include_str!("../keepers-light/KEEPER.MAP")),
};

/// Our own: counts the lines, words and bytes of a file. Its source is in `roms/dos`.
pub static COUNT: DosProgram = DosProgram {
    id: "count",
    title: "Count",
    name: "COUNT.EXE",
    description: "Counts the lines, words and bytes of a file.",
    arguments: "<file>",
    file: include_bytes!("../dos/COUNT.EXE"),
    map: None,
};

/// Our own: goes to protected mode and back, as 32-bit programs for DOS do, and prints each step.
/// Its source is in `roms/crossing`.
pub static CROSSING: DosProgram = DosProgram {
    id: "crossing",
    title: "Crossing",
    name: "CROSSING.COM",
    description: "Crosses to 32-bit protected mode and back.",
    arguments: "",
    file: include_bytes!("../crossing/CROSSING.COM"),
    map: None,
};

/// Microsoft's `SORT`, from MS-DOS 2.0.
pub static SORT: DosProgram = DosProgram {
    id: "sort",
    title: "Sort",
    name: "SORT.EXE",
    description: "Prints the lines that it reads in order.",
    arguments: "[/R] [/+column]",
    file: include_bytes!("../ms-dos/SORT.EXE"),
    map: None,
};

/// Microsoft's `FIND`, from MS-DOS 2.0.
pub static FIND: DosProgram = DosProgram {
    id: "find",
    title: "Find",
    name: "FIND.EXE",
    description: "Prints the lines that have some text in them.",
    arguments: "[/V] [/C] [/N] \"text\" [file...]",
    file: include_bytes!("../ms-dos/FIND.EXE"),
    map: None,
};

/// Microsoft's `DEBUG`, from MS-DOS 2.0: a debugger from 1983, to run in this one.
pub static DEBUG: DosProgram = DosProgram {
    id: "debug",
    title: "Debug",
    name: "DEBUG.COM",
    description: "Looks at memory, and assembles and runs small programs.",
    arguments: "",
    file: include_bytes!("../ms-dos/DEBUG.COM"),
    map: None,
};

/// Microsoft's Macro Assembler 5.10, which came with the source of MS-DOS 4.0.
pub static MASM: DosProgram = DosProgram {
    id: "masm",
    title: "Macro Assembler",
    name: "MASM.EXE",
    description: "Turns assembly into an object file.",
    arguments: "<file>;",
    file: include_bytes!("../ms-dos/MASM.EXE"),
    map: None,
};

/// Microsoft's linker 3.65, which came with the source of MS-DOS 4.0.
pub static LINK: DosProgram = DosProgram {
    id: "link",
    title: "Linker",
    name: "LINK.EXE",
    description: "Turns object files into a program.",
    arguments: "<file>;",
    file: include_bytes!("../ms-dos/LINK.EXE"),
    map: None,
};

/// All of them.
pub static DOS_PROGRAMS: [&DosProgram; 8] = [
    &KEEPERS_LIGHT,
    &COUNT,
    &CROSSING,
    &SORT,
    &FIND,
    &DEBUG,
    &MASM,
    &LINK,
];
