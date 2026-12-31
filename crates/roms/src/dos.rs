//! Programs for a PC with DOS.
//!
//! [`COUNT`] is our own, and small enough to read. The rest are Microsoft's, from its MS-DOS
//! repository, under its MIT license. With [`MASM`] and [`LINK`] you can build DOS programs in
//! the emulator, which is how `COUNT` is made.

/// A DOS program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DosProgram {
    /// Its file's name.
    pub name: &'static str,
    /// What it does, in a sentence.
    pub description: &'static str,
    /// What to type after its name, such as `<file>`.
    pub arguments: &'static str,
    /// The file.
    pub file: &'static [u8],
}

/// Our own: counts the lines, words and bytes of a file. Its source is in `roms/dos`.
pub static COUNT: DosProgram = DosProgram {
    name: "COUNT.EXE",
    description: "Counts the lines, words and bytes of a file.",
    arguments: "<file>",
    file: include_bytes!("../dos/COUNT.EXE"),
};

/// Microsoft's `SORT`, from MS-DOS 2.0.
pub static SORT: DosProgram = DosProgram {
    name: "SORT.EXE",
    description: "Prints the lines that it reads in order.",
    arguments: "[/R] [/+column]",
    file: include_bytes!("../ms-dos/SORT.EXE"),
};

/// Microsoft's `FIND`, from MS-DOS 2.0.
pub static FIND: DosProgram = DosProgram {
    name: "FIND.EXE",
    description: "Prints the lines that have some text in them.",
    arguments: "[/V] [/C] [/N] \"text\" [file...]",
    file: include_bytes!("../ms-dos/FIND.EXE"),
};

/// Microsoft's `DEBUG`, from MS-DOS 2.0: a debugger from 1983, to run in this one.
pub static DEBUG: DosProgram = DosProgram {
    name: "DEBUG.COM",
    description: "Looks at memory, and assembles and runs small programs.",
    arguments: "",
    file: include_bytes!("../ms-dos/DEBUG.COM"),
};

/// Microsoft's Macro Assembler 5.10, which came with the source of MS-DOS 4.0.
pub static MASM: DosProgram = DosProgram {
    name: "MASM.EXE",
    description: "Turns assembly into an object file.",
    arguments: "<file>;",
    file: include_bytes!("../ms-dos/MASM.EXE"),
};

/// Microsoft's linker 3.65, which came with the source of MS-DOS 4.0.
pub static LINK: DosProgram = DosProgram {
    name: "LINK.EXE",
    description: "Turns object files into a program.",
    arguments: "<file>;",
    file: include_bytes!("../ms-dos/LINK.EXE"),
};

/// All of them.
pub static DOS_PROGRAMS: [&DosProgram; 6] = [&COUNT, &SORT, &FIND, &DEBUG, &MASM, &LINK];
