//! What programs ask of DOS and the BIOS, by name.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use crate::text::{character, picture};
use crate::{Address, DosError, Pc};

/// Something that a program asks for with an `INT` instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Request {
    /// The interrupt, which is `21` for nearly everything that DOS does.
    pub interrupt: u8,
    /// What AH says, which tells the requests of one interrupt apart.
    pub number: u8,
}

/// What a request is about, to say more than its name.
#[derive(Clone, Copy, PartialEq)]
enum About {
    /// Nothing more to say.
    Nothing,
    /// The character in DL.
    Letter,
    /// Text at DS:DX, up to a `$`.
    Text,
    /// The file whose name is at DS:DX.
    File,
    /// The same, and what to do with it is in AL.
    FileAndMode,
    /// The file at DS:DX, and its new name at ES:DI.
    NewName,
    /// The open file in BX.
    Handle,
    /// The open file in BX, and how many bytes in CX.
    Bytes,
    /// The open file in BX, and how far in CX:DX.
    Position,
    /// The file that a block at DS:DX names.
    Block,
    /// The interrupt in AL.
    Vector,
    /// How many 16-byte pieces of memory, in BX.
    Amount,
    /// The part of memory in ES.
    Piece,
    /// The same, and how many 16-byte pieces it should have, in BX.
    PieceAndAmount,
    /// The code in AL.
    Code,
    /// The mode in AL.
    Mode,
    /// The character in AL.
    Shown,
}

/// What a request gives back when it works, to say how it went.
#[derive(Clone, Copy, PartialEq)]
enum Gives {
    Nothing,
    /// A handle, in AX.
    Handle,
    /// How many bytes, in AX.
    Count,
    /// A character, in AL.
    Letter,
    /// 0 in AL if it worked.
    Success,
    /// A part of memory, in AX.
    Piece,
    /// An address, in ES:BX.
    Place,
    /// How far into the file it is now, in DX:AX.
    Position,
    /// The number of a version, in AL and AH.
    Version,
}

type Row = (u8, &'static str, About, Gives);

/// The requests of `INT 21h`.
const DOS: &[Row] = &[
    (0x00, "end the program", About::Nothing, Gives::Nothing),
    (
        0x01,
        "wait for a key and print it",
        About::Nothing,
        Gives::Letter,
    ),
    (0x02, "print a character", About::Letter, Gives::Nothing),
    (
        0x06,
        "print a character, or look for a key",
        About::Letter,
        Gives::Nothing,
    ),
    (0x07, "wait for a key", About::Nothing, Gives::Letter),
    (0x08, "wait for a key", About::Nothing, Gives::Letter),
    (0x09, "print text", About::Text, Gives::Nothing),
    (0x0A, "read a line", About::Nothing, Gives::Nothing),
    (0x0B, "is there a key?", About::Nothing, Gives::Nothing),
    (
        0x0C,
        "forget earlier keys, then read",
        About::Nothing,
        Gives::Nothing,
    ),
    (
        0x0D,
        "finish writing to disks",
        About::Nothing,
        Gives::Nothing,
    ),
    (0x0E, "choose a drive", About::Nothing, Gives::Nothing),
    (
        0x0F,
        "open a file by its block",
        About::Block,
        Gives::Success,
    ),
    (
        0x10,
        "close a file by its block",
        About::Block,
        Gives::Success,
    ),
    (
        0x11,
        "find the first file by a block",
        About::Block,
        Gives::Success,
    ),
    (
        0x12,
        "find the next file by a block",
        About::Block,
        Gives::Success,
    ),
    (
        0x13,
        "delete files by a block",
        About::Block,
        Gives::Success,
    ),
    (0x14, "read the next record", About::Block, Gives::Success),
    (0x15, "write the next record", About::Block, Gives::Success),
    (
        0x16,
        "create a file by its block",
        About::Block,
        Gives::Success,
    ),
    (
        0x17,
        "rename files by a block",
        About::Block,
        Gives::Success,
    ),
    (0x19, "which drive is this?", About::Nothing, Gives::Nothing),
    (
        0x1A,
        "set where found files and records go",
        About::Nothing,
        Gives::Nothing,
    ),
    (0x21, "read any record", About::Block, Gives::Success),
    (0x22, "write any record", About::Block, Gives::Success),
    (
        0x23,
        "how many records are there?",
        About::Block,
        Gives::Success,
    ),
    (
        0x24,
        "set which record is any record",
        About::Block,
        Gives::Nothing,
    ),
    (
        0x25,
        "replace an interrupt's routine",
        About::Vector,
        Gives::Nothing,
    ),
    (
        0x26,
        "copy the program's first 256 bytes",
        About::Nothing,
        Gives::Nothing,
    ),
    (0x27, "read several records", About::Block, Gives::Success),
    (0x28, "write several records", About::Block, Gives::Success),
    (
        0x29,
        "turn a name into a block",
        About::Nothing,
        Gives::Nothing,
    ),
    (0x2A, "what is the date?", About::Nothing, Gives::Nothing),
    (0x2B, "set the date", About::Nothing, Gives::Success),
    (0x2C, "what is the time?", About::Nothing, Gives::Nothing),
    (0x2D, "set the time", About::Nothing, Gives::Success),
    (
        0x2E,
        "check what is written, or not",
        About::Nothing,
        Gives::Nothing,
    ),
    (
        0x2F,
        "where do found files and records go?",
        About::Nothing,
        Gives::Place,
    ),
    (
        0x30,
        "which version of DOS is this?",
        About::Nothing,
        Gives::Version,
    ),
    (
        0x31,
        "end the program, and stay in memory",
        About::Code,
        Gives::Nothing,
    ),
    (
        0x32,
        "how is a disk laid out?",
        About::Nothing,
        Gives::Nothing,
    ),
    (
        0x33,
        "when should Ctrl+C work?",
        About::Nothing,
        Gives::Nothing,
    ),
    (
        0x34,
        "where does DOS say that it is busy?",
        About::Nothing,
        Gives::Place,
    ),
    (
        0x35,
        "where is an interrupt's routine?",
        About::Vector,
        Gives::Place,
    ),
    (
        0x36,
        "how much room is on a disk?",
        About::Nothing,
        Gives::Nothing,
    ),
    (
        0x37,
        "which character starts an option?",
        About::Nothing,
        Gives::Nothing,
    ),
    (
        0x38,
        "how does this country write numbers?",
        About::Nothing,
        Gives::Nothing,
    ),
    (0x39, "make a folder", About::File, Gives::Nothing),
    (0x3A, "delete a folder", About::File, Gives::Nothing),
    (0x3B, "go to a folder", About::File, Gives::Nothing),
    (0x3C, "create a file", About::File, Gives::Handle),
    (0x3D, "open a file", About::FileAndMode, Gives::Handle),
    (0x3E, "close a file", About::Handle, Gives::Nothing),
    (0x3F, "read", About::Bytes, Gives::Count),
    (0x40, "write", About::Bytes, Gives::Count),
    (0x41, "delete a file", About::File, Gives::Nothing),
    (
        0x42,
        "move to a place in a file",
        About::Position,
        Gives::Position,
    ),
    (
        0x43,
        "look at or change what a file allows",
        About::File,
        Gives::Nothing,
    ),
    (0x44, "ask about a device", About::Handle, Gives::Nothing),
    (0x45, "copy a handle", About::Handle, Gives::Handle),
    (
        0x46,
        "make one handle mean another",
        About::Handle,
        Gives::Nothing,
    ),
    (
        0x47,
        "which folder is this?",
        About::Nothing,
        Gives::Nothing,
    ),
    (0x48, "ask for memory", About::Amount, Gives::Piece),
    (0x49, "give memory back", About::Piece, Gives::Nothing),
    (
        0x4A,
        "change how much memory it has",
        About::PieceAndAmount,
        Gives::Nothing,
    ),
    (0x4B, "run another program", About::File, Gives::Nothing),
    (0x4C, "end the program", About::Code, Gives::Nothing),
    (
        0x4D,
        "how did the other program end?",
        About::Nothing,
        Gives::Nothing,
    ),
    (0x4E, "find the first file", About::File, Gives::Nothing),
    (0x4F, "find the next file", About::Nothing, Gives::Nothing),
    (
        0x50,
        "say which program is running",
        About::Nothing,
        Gives::Nothing,
    ),
    (
        0x51,
        "which program is running?",
        About::Nothing,
        Gives::Nothing,
    ),
    (
        0x52,
        "where are DOS's own tables?",
        About::Nothing,
        Gives::Place,
    ),
    (
        0x54,
        "is what is written checked?",
        About::Nothing,
        Gives::Nothing,
    ),
    (0x56, "rename a file", About::NewName, Gives::Nothing),
    (
        0x57,
        "look at or change a file's date",
        About::Handle,
        Gives::Nothing,
    ),
    (
        0x58,
        "how is memory given out?",
        About::Nothing,
        Gives::Nothing,
    ),
    (0x59, "what went wrong?", About::Nothing, Gives::Nothing),
    (
        0x5A,
        "create a file with a new name",
        About::File,
        Gives::Handle,
    ),
    (
        0x5B,
        "create a file that isn't there yet",
        About::File,
        Gives::Handle,
    ),
    (
        0x62,
        "which program is running?",
        About::Nothing,
        Gives::Nothing,
    ),
    (
        0x63,
        "which bytes start a double character?",
        About::Nothing,
        Gives::Nothing,
    ),
    (
        0x67,
        "how many files may be open?",
        About::Nothing,
        Gives::Nothing,
    ),
    (0x68, "finish writing a file", About::Handle, Gives::Nothing),
    (
        0xFF,
        "is another DOS extender there?",
        About::Nothing,
        Gives::Nothing,
    ),
];

/// The requests of `INT 10h`.
const SCREEN: &[Row] = &[
    (0x00, "choose a mode", About::Mode, Gives::Nothing),
    (0x01, "shape the cursor", About::Nothing, Gives::Nothing),
    (0x02, "move the cursor", About::Nothing, Gives::Nothing),
    (0x03, "where is the cursor?", About::Nothing, Gives::Nothing),
    (
        0x04,
        "where is the light pen?",
        About::Nothing,
        Gives::Nothing,
    ),
    (0x05, "show another page", About::Nothing, Gives::Nothing),
    (0x06, "move text up", About::Nothing, Gives::Nothing),
    (0x07, "move text down", About::Nothing, Gives::Nothing),
    (
        0x08,
        "which character is at the cursor?",
        About::Nothing,
        Gives::Nothing,
    ),
    (
        0x09,
        "put characters and their color at the cursor",
        About::Shown,
        Gives::Nothing,
    ),
    (
        0x0A,
        "put characters at the cursor",
        About::Shown,
        Gives::Nothing,
    ),
    (
        0x0B,
        "choose a color for the oldest graphics",
        About::Nothing,
        Gives::Nothing,
    ),
    (0x0C, "draw a dot", About::Nothing, Gives::Nothing),
    (0x0D, "what color is a dot?", About::Nothing, Gives::Nothing),
    (0x0E, "print a character", About::Shown, Gives::Nothing),
    (0x0F, "which mode is it?", About::Nothing, Gives::Nothing),
    (
        0x10,
        "look at or change colors",
        About::Nothing,
        Gives::Nothing,
    ),
    (
        0x11,
        "look at or change the shapes of letters",
        About::Nothing,
        Gives::Nothing,
    ),
    (
        0x12,
        "ask about the card, or change its settings",
        About::Nothing,
        Gives::Nothing,
    ),
    (
        0x13,
        "put text on the screen",
        About::Nothing,
        Gives::Nothing,
    ),
    (0x1A, "which card is it?", About::Nothing, Gives::Nothing),
    (0x4F, "larger pictures", About::Nothing, Gives::Nothing),
    (
        0xFE,
        "is the screen copied to a window?",
        About::Nothing,
        Gives::Nothing,
    ),
    (
        0xFF,
        "copy the screen to its window",
        About::Nothing,
        Gives::Nothing,
    ),
];

/// Those of `INT 15h` that aren't answered with no.
const SYSTEM: &[Row] = &[
    (0x86, "wait for a while", About::Nothing, Gives::Nothing),
    (
        0x88,
        "how much memory is above 1 MB?",
        About::Nothing,
        Gives::Nothing,
    ),
];

/// The requests of `INT 67h` that only ask.
const EXTRA_MEMORY: &[Row] = &[(
    0xDE,
    "does another program hand out memory (VCPI)?",
    About::Nothing,
    Gives::Nothing,
)];

/// The requests of `INT 16h`.
const KEYS: &[Row] = &[
    (0x00, "wait for a key", About::Nothing, Gives::Nothing),
    (0x01, "is there a key?", About::Nothing, Gives::Nothing),
    (
        0x02,
        "are Shift, Ctrl or Alt down?",
        About::Nothing,
        Gives::Nothing,
    ),
    (
        0x03,
        "how fast does a key repeat?",
        About::Nothing,
        Gives::Nothing,
    ),
    (
        0x05,
        "add a key, as if someone pressed it",
        About::Nothing,
        Gives::Nothing,
    ),
    (
        0x10,
        "wait for a key, of 101",
        About::Nothing,
        Gives::Nothing,
    ),
    (
        0x11,
        "is there a key, of 101?",
        About::Nothing,
        Gives::Nothing,
    ),
    (
        0x12,
        "which Shift, Ctrl or Alt is down?",
        About::Nothing,
        Gives::Nothing,
    ),
];

/// The requests of `INT 1Ah`.
const CLOCK: &[Row] = &[
    (
        0x00,
        "how long is it since midnight?",
        About::Nothing,
        Gives::Nothing,
    ),
    (
        0x01,
        "set how long it is since midnight",
        About::Nothing,
        Gives::Nothing,
    ),
    (0x02, "what time is it?", About::Nothing, Gives::Nothing),
    (0x03, "set the time", About::Nothing, Gives::Nothing),
    (0x04, "what day is it?", About::Nothing, Gives::Nothing),
    (0x05, "set the date", About::Nothing, Gives::Nothing),
];

/// Other interrupts that ask for something, and those of the BIOS by themselves.
const OTHERS: &[Row] = &[
    (0x08, "the timer", About::Nothing, Gives::Nothing),
    (0x09, "a key", About::Nothing, Gives::Nothing),
    (0x10, "the screen", About::Nothing, Gives::Nothing),
    (0x11, "what is connected?", About::Nothing, Gives::Nothing),
    (
        0x12,
        "how much memory is there?",
        About::Nothing,
        Gives::Nothing,
    ),
    (0x13, "disks", About::Nothing, Gives::Nothing),
    (0x14, "the serial port", About::Nothing, Gives::Nothing),
    (0x15, "the system", About::Nothing, Gives::Nothing),
    (0x16, "the keyboard", About::Nothing, Gives::Nothing),
    (0x17, "the printer", About::Nothing, Gives::Nothing),
    (0x1A, "the clock", About::Nothing, Gives::Nothing),
    (
        0x1C,
        "the timer, for programs",
        About::Nothing,
        Gives::Nothing,
    ),
    (0x20, "end the program", About::Nothing, Gives::Nothing),
    (0x25, "read a disk directly", About::Nothing, Gives::Nothing),
    (
        0x26,
        "write a disk directly",
        About::Nothing,
        Gives::Nothing,
    ),
    (
        0x27,
        "end the program, and stay in memory",
        About::Nothing,
        Gives::Nothing,
    ),
    (
        0x28,
        "nothing to do for now",
        About::Nothing,
        Gives::Nothing,
    ),
    (
        0x29,
        "print a character quickly",
        About::Nothing,
        Gives::Nothing,
    ),
    (
        0x2F,
        "is another program there?",
        About::Nothing,
        Gives::Nothing,
    ),
    (0x33, "the mouse", About::Nothing, Gives::Nothing),
    (0x67, "extra memory", About::Nothing, Gives::Nothing),
];

impl Request {
    fn row(self) -> Option<&'static Row> {
        let rows = match self.interrupt {
            0x10 => SCREEN,
            0x15 => SYSTEM,
            0x16 => KEYS,
            0x1A => CLOCK,
            0x21 => DOS,
            0x67 => EXTRA_MEMORY,
            _ => &[],
        };
        let named = rows.iter().find(|row| row.0 == self.number);
        let others = OTHERS.iter().filter(|_| self.interrupt != 0x21);
        named.or_else(|| others.into_iter().find(|row| row.0 == self.interrupt))
    }

    /// What an interrupt is for, whatever AH says: `the screen` for 10h.
    pub fn name_of_all(interrupt: u8) -> Option<&'static str> {
        let mut others = OTHERS.iter();
        others.find(|row| row.0 == interrupt).map(|row| row.1)
    }

    /// What a breakpoint for requests waits for: `DOS 3D (open a file)`. Without a number, that is
    /// everything asked with an interrupt, and without that, everything.
    pub fn name_of_kind(interrupt: Option<u8>, number: Option<u8>) -> String {
        let Some(interrupt) = interrupt else {
            return "anything it asks of DOS or the BIOS".into();
        };
        let request = Self {
            interrupt,
            number: number.unwrap_or(0),
        };
        let name = match number {
            Some(_) => request.name(),
            None if interrupt == 0x21 => return "anything it asks of DOS".into(),
            None => Self::name_of_all(interrupt),
        };
        let name = name.map_or(String::new(), |it| format!(" ({it})"));
        match number {
            Some(_) => format!("{request}{name}"),
            None => format!("INT {interrupt:02X}{name}"),
        }
    }

    /// Whether AH says which request it is, as for `INT 21h`.
    pub fn has_number(self) -> bool {
        matches!(
            self.interrupt,
            0x10 | 0x13..=0x17 | 0x1A | 0x21 | 0x2F | 0x67
        )
    }

    /// Whether a chip leads to this, and not the program: the timer or the keyboard.
    pub fn is_from_chip(self) -> bool {
        matches!(self.interrupt, 0x08 | 0x09 | 0x1C)
    }

    /// Whether [`describe`](Self::describe) says more about it than its name.
    pub fn has_details(self) -> bool {
        self.row().is_some_and(|row| row.2 != About::Nothing)
    }

    /// What it does, in a few words. `None` if it isn't one that we have a name for.
    pub fn name(self) -> Option<&'static str> {
        self.row().map(|row| row.1)
    }

    /// What it does and with what, going by a PC that is about to do it: `open a file: DATA.TXT,
    /// to read`.
    pub fn describe(self, pc: &Pc) -> String {
        let Some((_, name, about, _)) = self.row() else {
            return "a request without a name here".into();
        };
        let details = self.details(pc, *about);
        if details.is_empty() {
            (*name).into()
        } else {
            format!("{name}: {details}")
        }
    }

    fn details(self, pc: &Pc, about: About) -> String {
        let cpu = &pc.cpu;
        let data = Address::real(cpu.ds(), cpu.dx());
        let handle = || match pc.dos.name_of(cpu.bx()) {
            Some(name) => format!("handle {}, {name}", cpu.bx()),
            None => format!("handle {}, which isn't open", cpu.bx()),
        };
        let name = |place| -> String { until(pc, place, 0).into_iter().map(picture).collect() };
        match about {
            About::Nothing => String::new(),
            About::Letter if self.number == 6 && cpu.dl() == 0xFF => "a key".into(),
            About::Letter => quote(&[cpu.dl()]),
            About::Text => quote(&until(pc, data, b'$')),
            About::File => name(data),
            About::FileAndMode => {
                let how = ["to read", "to write", "to read and write"];
                let how = how.get(cpu.al() as usize & 7).unwrap_or(&"in no known way");
                format!("{}, {how}", name(data))
            }
            About::NewName => {
                let new = Address::real(cpu.es(), cpu.di());
                format!("{} to {}", name(data), name(new))
            }
            About::Handle => handle(),
            About::Bytes => format!("{}, {} bytes", handle(), cpu.cx()),
            About::Position => {
                let distance = (cpu.cx() as i32) << 16 | cpu.dx() as i32;
                let from = ["the start", "here", "the end"];
                let from = from.get(cpu.al() as usize).unwrap_or(&"nowhere known");
                format!("{}, {distance} from {from}", handle())
            }
            About::Block => crate::dos::records::name_at(pc, data)
                .map_or(String::new(), |name| format!("{name}")),
            About::Vector => format!("{:02X}", cpu.al()),
            About::Amount => format!("{} bytes", cpu.bx() as u32 * 16),
            About::Piece => format!("at {:04X}", cpu.es()),
            About::PieceAndAmount => {
                format!("at {:04X}, {} bytes", cpu.es(), cpu.bx() as u32 * 16)
            }
            About::Code => format!("code {}", cpu.al()),
            About::Mode => format!("{:02X}", cpu.al() & 0x7F),
            About::Shown => quote(&[cpu.al()]),
        }
    }

    /// How it went, going by a PC that has just done it.
    pub fn result(self, pc: &Pc, how: Result<(), DosError>) -> String {
        if let Err(error) = how {
            return format!("failed: {error}");
        }
        let cpu = &pc.cpu;
        match self.row().map_or(Gives::Nothing, |row| row.3) {
            Gives::Nothing => "done".into(),
            Gives::Handle => format!("handle {}", cpu.ax()),
            Gives::Count => format!("{} bytes", cpu.ax()),
            Gives::Letter => quote(&[cpu.al()]),
            Gives::Success if cpu.al() == 0 => "done".into(),
            Gives::Success => format!("failed, with {:02X}", cpu.al()),
            Gives::Piece => format!("at {:04X}", cpu.ax()),
            Gives::Place => {
                let (segment, offset) = (cpu.es(), cpu.bx());
                format!("at {}", Address::real(segment, offset))
            }
            Gives::Position => format!("at {}", (cpu.dx() as u32) << 16 | cpu.ax() as u32),
            Gives::Version => format!("{}.{:02}", cpu.al(), cpu.ah()),
        }
    }
}

/// `DOS 3D` for DOS's own requests, and `INT 10, 0E` or `INT 33` for the rest.
impl fmt::Display for Request {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.interrupt {
            0x21 => write!(f, "DOS {:02X}", self.number),
            interrupt if self.has_number() => write!(f, "INT {interrupt:02X}, {:02X}", self.number),
            interrupt => write!(f, "INT {interrupt:02X}"),
        }
    }
}

/// The bytes from an address up to one that ends them. At most 256.
fn until(pc: &Pc, place: Address, end: u8) -> Vec<u8> {
    let bytes = (0..256).map(|offset| pc.peek(place.plus(offset).linear()));
    bytes.take_while(|&byte| byte != end).collect()
}

/// Text in quotes on one line, cut off if it is long.
fn quote(bytes: &[u8]) -> String {
    const MOST: usize = 40;
    let mut text = String::from("\"");
    for &byte in bytes.iter().take(MOST) {
        match byte {
            b'\r' => text += "\\r",
            b'\n' => text += "\\n",
            b'\t' => text += "\\t",
            0..=0x1F | 0x7F => text += &format!("\\x{byte:02X}"),
            _ => text.push(character(byte)),
        }
    }
    text.push('"');
    if bytes.len() > MOST {
        text += "...";
    }
    text
}
