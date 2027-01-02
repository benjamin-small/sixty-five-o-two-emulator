//! Putting a program in memory, as DOS does.

use alloc::vec::Vec;
use core::fmt;

use emu6502_x86::{Cpu, Flags};

use crate::dos::records::parse;
use crate::dos::{Piece, END, FAR_RETURN, FIRST, OLD_CALL, TABLES};
use crate::{
    text, Address, Bios, Dos, Interrupts, Keyboard, Memory, Name, Pages, Pc, Timer, Video,
    BIOS_SEGMENT,
};

/// Where the text that every program is given is: which folders to look in, and its own name.
const ENVIRONMENT: u16 = FIRST + 1;
/// Where a program's first 256 bytes are, in which DOS keeps notes about it. The program
/// itself comes after them.
const PROGRAM: u16 = 0x0742;
/// The notes, in units of 16 bytes.
const NOTES: u16 = 0x10;
/// The most that a program's arguments can have. DOS has one byte for the length, and puts a
/// space in front and a return behind.
const LONGEST_ARGUMENTS: usize = 126;

/// Why a file can't run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LoadError {
    /// There is nothing in it.
    Empty,
    /// It is for Windows.
    Windows,
    /// It is for OS/2.
    Os2,
    /// It is for Linux or another Unix.
    Unix,
    /// It is for a Mac.
    Mac,
    /// It is a list of commands. DOS's prompt runs those, and there is none here.
    Batch,
    /// It is an archive, with files in it.
    Archive,
    /// An `.EXE` whose header doesn't make sense, or that stops before its end.
    Damaged,
    /// It doesn't fit into the memory that DOS has for programs.
    TooLarge,
    /// The arguments are longer than DOS allows.
    LongArguments,
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Empty => "the file is empty",
            Self::Windows => "this program needs Windows, and this is a PC with DOS",
            Self::Os2 => "this program needs OS/2, and this is a PC with DOS",
            Self::Unix => "this program is for Linux or another Unix, and this is a PC with DOS",
            Self::Mac => "this program is for a Mac, and this is a PC with DOS",
            Self::Batch => "this is a batch file, and there is no DOS prompt here to run it",
            Self::Archive => "this is an archive. Take the files out of it first",
            Self::Damaged => "this .EXE is damaged: its header doesn't fit the file",
            Self::TooLarge => "this program doesn't fit into the 640 KB that DOS has",
            Self::LongArguments => "DOS allows no more than 125 characters of arguments",
        })
    }
}

impl core::error::Error for LoadError {}

/// Where a program went in memory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Loaded {
    /// Its first byte, after DOS's notes about it.
    pub start: Address,
    /// How many bytes of it came from the file.
    pub len: usize,
}

/// What the start of an `.EXE` says.
struct Header {
    /// Where the program is in the file.
    image: core::ops::Range<usize>,
    /// Places in the program that hold a segment, which depends on where it is loaded.
    moved: Vec<Address>,
    /// Memory that it needs after the program, and the most it can use, in units of 16 bytes.
    least: u16,
    most: u16,
    /// Counted from where the program is loaded.
    start: Address,
    stack: Address,
}

impl Header {
    fn read(bytes: &[u8]) -> Result<Self, LoadError> {
        let word = |at: usize| -> Result<u16, LoadError> {
            let pair = bytes.get(at..at + 2).ok_or(LoadError::Damaged)?;
            Ok(u16::from_le_bytes([pair[0], pair[1]]))
        };
        // Its length is in pages of 512, the last of which may be shorter.
        let (last, pages) = (word(2)? as usize % 512, word(4)? as usize);
        let end = (pages * 512).saturating_sub(if last == 0 { 0 } else { 512 - last });
        let start = word(8)? as usize * 16;
        // Some programs are shorter than they say, and DOS loads what is there.
        let end = end.min(bytes.len());
        if start > end {
            return Err(LoadError::Damaged);
        }
        let (count, list) = (word(6)? as usize, word(0x18)? as usize);
        let moved = (0..count).map(|index| {
            let at = list + index * 4;
            Ok(Address {
                offset: word(at)?,
                segment: word(at + 2)?,
            })
        });
        Ok(Self {
            image: start..end,
            moved: moved.collect::<Result<_, _>>()?,
            least: word(0x0A)?,
            most: word(0x0C)?,
            start: Address {
                offset: word(0x14)?,
                segment: word(0x16)?,
            },
            stack: Address {
                offset: word(0x10)?,
                segment: word(0x0E)?,
            },
        })
    }
}

/// Where the second program in an `.EXE` begins, if there is one. Later systems put a small DOS
/// program first, which only says what it needs, and their own behind it.
fn behind(bytes: &[u8]) -> usize {
    bytes.get(0x3C..0x40).map_or(0, |at| {
        u32::from_le_bytes([at[0], at[1], at[2], at[3]]) as usize
    })
}

/// Whether a file is an `.EXE` with a 32-bit program in it, as most large games from 1993 on are.
///
/// [`Pc::load`] takes those, as they bring what they need to run on DOS. But that switches the
/// processor to protected mode, in which the PC can't run programs yet, so they stop there at the latest.
#[must_use]
pub fn is_32_bit(bytes: &[u8]) -> bool {
    let new = behind(bytes);
    bytes.starts_with(b"MZ") && bytes.get(new..new.saturating_add(2)) == Some(b"LE")
}

/// Whether it is an `.EXE`, by its first two letters. Or why it can't run here.
fn is_exe(name: Name, bytes: &[u8]) -> Result<bool, LoadError> {
    let starts = |with: &[u8]| bytes.starts_with(with);
    if bytes.is_empty() {
        return Err(LoadError::Empty);
    }
    if starts(b"\x7FELF") || starts(b"#!") {
        return Err(LoadError::Unix);
    }
    if [0xFEED_FACEu32, 0xFEED_FACF]
        .iter()
        .any(|it| starts(&it.to_le_bytes()))
        || starts(&[0xCA, 0xFE, 0xBA, 0xBE])
    {
        return Err(LoadError::Mac);
    }
    if starts(b"PK\x03\x04") {
        return Err(LoadError::Archive);
    }
    if name.0.ends_with(b"BAT") {
        return Err(LoadError::Batch);
    }
    if !starts(b"MZ") && !starts(b"ZM") {
        return Ok(false);
    }
    // One with `LE` there is different: it brings what it needs.
    let new = behind(bytes);
    match bytes.get(new..new.saturating_add(2)) {
        Some(b"PE") => Err(LoadError::Windows),
        Some(b"LX") => Err(LoadError::Os2),
        Some(b"NE") if bytes.get(new + 0x36) == Some(&1) => Err(LoadError::Os2),
        Some(b"NE") => Err(LoadError::Windows),
        _ => Ok(true),
    }
}

impl Pc {
    /// Load a program and get ready to run it. The rest of memory is as after switching on.
    /// The files on the drive stay, and so does what was typed ahead.
    ///
    /// The arguments are what someone would type after the program's name.
    pub fn load(&mut self, name: Name, bytes: &[u8], arguments: &str) -> Result<Loaded, LoadError> {
        let header = match is_exe(name, bytes)? {
            true => Some(Header::read(bytes)?),
            false => None,
        };
        let is_exe = header.is_some();
        let mut tail: Vec<u8> = Vec::new();
        if !arguments.is_empty() {
            tail.push(b' ');
            tail.extend(arguments.chars().map(|it| text::byte(it).unwrap_or(b'?')));
        }
        if tail.len() > LONGEST_ARGUMENTS {
            return Err(LoadError::LongArguments);
        }

        // How much memory it gets, with DOS's notes.
        let room = END - PROGRAM;
        let image = header.as_ref().map_or(bytes, |it| &bytes[it.image.clone()]);
        let len = image.len().div_ceil(16);
        let (least, most) = match &header {
            Some(header) => (header.least as usize, header.most as usize),
            // A small stack, and all the memory there is.
            None if image.len() > 0x1_0000 - 0x100 - 2 => return Err(LoadError::TooLarge),
            None => (0, 0xFFFF),
        };
        let needed = NOTES as usize + len + least;
        if needed > room as usize {
            return Err(LoadError::TooLarge);
        }
        // An `.EXE` that names neither goes to the end of memory.
        let is_high = least == 0 && most == 0;
        let size = if is_high {
            room
        } else {
            (NOTES as usize + len + most).max(needed).min(room as usize) as u16
        };

        self.switch_on();
        self.write_environment(name);
        for piece in [
            Piece {
                segment: ENVIRONMENT,
                size: PROGRAM - 1 - ENVIRONMENT,
                owner: PROGRAM,
            },
            Piece {
                segment: PROGRAM,
                size,
                owner: PROGRAM,
            },
        ] {
            self.note_piece(piece);
        }
        if size < room {
            self.note_piece(Piece {
                segment: PROGRAM + size + 1,
                size: room - size - 1,
                owner: 0,
            });
        }
        self.write_notes(PROGRAM + size, &tail);

        let base = if is_high {
            END - len as u16
        } else {
            PROGRAM + NOTES
        };
        self.memory.poke_all(base as u32 * 16, image);
        for register in [0, 3] {
            self.cpu.set_segment(register, PROGRAM);
        }
        match header {
            Some(header) => {
                for place in header.moved {
                    let at = Address {
                        segment: place.segment.wrapping_add(base),
                        ..place
                    };
                    let value = self.peek_word(at.linear());
                    self.memory.poke_word(at.linear(), value.wrapping_add(base));
                }
                let [start, stack] = [header.start, header.stack];
                self.cpu
                    .jump_to(start.segment.wrapping_add(base), start.offset as u32);
                self.cpu.set_segment(2, stack.segment.wrapping_add(base));
                self.cpu.set_sp(stack.offset);
            }
            None => {
                self.cpu.jump_to(PROGRAM, 0x100);
                self.cpu.set_segment(2, PROGRAM);
                // Returning from a `.COM` program leads to address 0 of its segment, where
                // its notes start with an `INT 20`.
                self.cpu.set_sp(0xFFFE);
            }
        }
        // What DOS happens to leave in the others. Some programs count on CX.
        self.cpu.set_cx(0x00FF);
        self.cpu.set_dx(PROGRAM);
        self.cpu.set_si(self.cpu.ip as u16);
        self.cpu.set_di(self.cpu.sp());
        self.cpu.set_bp(0x091C);
        self.cpu.flags.set(Flags::INTERRUPTS, true);
        // A `.COM` counts from its notes, and an `.EXE` from its own start.
        let start = match is_exe {
            true => Address {
                segment: base,
                offset: 0,
            },
            false => Address {
                segment: PROGRAM,
                offset: 0x100,
            },
        };
        Ok(Loaded {
            start,
            len: image.len(),
        })
    }

    /// Memory and the processor as they are before a program is loaded.
    fn switch_on(&mut self) {
        self.cpu = Cpu::new();
        self.memory = Memory::default();
        self.video = Video::default();
        self.timer = Timer::new(self.ticks_per_second);
        self.interrupts = Interrupts::default();
        self.keyboard = Keyboard {
            is_live: self.keyboard.is_live,
            ..Keyboard::default()
        };
        self.tried_ports.clear();
        self.bios = Bios::default();
        self.printed = Pages::default();
        self.stopped = None;
        self.steps = 0;
        self.repeats = false;
        self.dos = Dos {
            started: self.dos.started,
            echoes: self.dos.echoes,
            program: PROGRAM,
            transfer: Address {
                segment: PROGRAM,
                offset: 0x80,
            },
            ..Dos::default()
        };
        // Every interrupt leads into the BIOS, to an instruction that returns. When the
        // processor gets there, the PC does what was asked.
        for interrupt in 0..=0xFF_u32 {
            self.memory.poke_word(interrupt * 4, interrupt as u16);
            self.memory.poke_word(interrupt * 4 + 2, BIOS_SEGMENT);
            self.memory.poke(BIOS_SEGMENT as u32 * 16 + interrupt, 0xCF);
        }
        let bios = |offset: u16| BIOS_SEGMENT as u32 * 16 + offset as u32;
        self.memory.poke(bios(FAR_RETURN), 0xCB);
        self.memory
            .poke_all(bios(OLD_CALL), &[0xEA, 0x30, 0x00, 0x00, 0xF0]);
        self.memory.poke_word(bios(TABLES) - 2, FIRST);
        self.memory.poke_all(bios(TABLES), &[0xFF; 0x40]);
        self.start_bios();
    }

    fn write_environment(&mut self, name: Name) {
        let mut text = Vec::from(*b"COMSPEC=C:\\COMMAND.COM\0PATH=C:\\\0PROMPT=$P$G\0\0\x01\0C:\\");
        let (stem, extension) = name.0.split_at(8);
        text.extend(stem.iter().filter(|&&byte| byte != b' '));
        if extension != b"   " {
            text.push(b'.');
            text.extend(extension.iter().filter(|&&byte| byte != b' '));
        }
        text.push(0);
        self.memory.poke_all(ENVIRONMENT as u32 * 16, &text);
    }

    /// The 256 bytes in front of a program. `end` is the segment after its memory.
    fn write_notes(&mut self, end: u16, tail: &[u8]) {
        let mut notes = [0; 0x100];
        let mut put = |at: usize, bytes: &[u8]| notes[at..at + bytes.len()].copy_from_slice(bytes);
        put(0x00, &[0xCD, 0x20]);
        put(0x02, &end.to_le_bytes());
        // A far call, for programs from before DOS. Its offset is also how much of the
        // segment the program can use, so its segment is whatever makes it lead to the BIOS.
        let bytes = ((end - PROGRAM) as u32 * 16).min(0x1_0000) - 0x110;
        let segment = (BIOS_SEGMENT as u32 * 16 + OLD_CALL as u32).wrapping_sub(bytes) / 16;
        put(0x05, &[0x9A]);
        put(0x06, &(bytes as u16).to_le_bytes());
        put(0x08, &(segment as u16).to_le_bytes());
        // Where to go when it ends, for Ctrl+C, and for errors.
        put(
            0x0A,
            &[0x22, 0, 0, 0xF0, 0x23, 0, 0, 0xF0, 0x24, 0, 0, 0xF0],
        );
        put(0x16, &PROGRAM.to_le_bytes());
        put(0x18, &[1, 1, 1, 0, 2]);
        put(0x1D, &[0xFF; 15]);
        put(0x2C, &ENVIRONMENT.to_le_bytes());
        put(0x32, &[20, 0, 0x18, 0]);
        put(0x36, &PROGRAM.to_le_bytes());
        put(0x38, &[0xFF; 4]);
        put(0x40, &[5, 0]);
        put(0x50, &[0xCD, 0x21, 0xCB]);
        put(0x80, &[tail.len() as u8]);
        put(0x81, tail);
        put(0x81 + tail.len(), b"\r");
        self.memory.poke_all(PROGRAM as u32 * 16, &notes);

        // Its first two arguments, as files.
        let letter = |at: u16| tail.get(at as usize).copied().unwrap_or(b'\r');
        let first = parse(letter, true);
        let second = parse(|at| letter(at.saturating_add(first.len)), true);
        let block = |offset| Address {
            segment: PROGRAM,
            offset,
        };
        self.put_block(block(0x5C), &first);
        self.put_block(block(0x6C), &second);
        // Whether their drives are there.
        let is_missing = |drive: u8| if matches!(drive, 0 | 3) { 0 } else { 0xFF };
        self.cpu.set_al(is_missing(first.drive));
        self.cpu.set_ah(is_missing(second.drive));
    }
}
