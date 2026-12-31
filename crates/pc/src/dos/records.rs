//! Files by block, which is the older of DOS's two ways, from before it had folders.
//!
//! A program keeps 37 bytes about each file: its name, and where in it the next record is.
//! DOS reads and writes whole records, at the place that the program chose with request `1A`.

use alloc::vec::Vec;

use emu6502_x86::Bus;

use super::{Answer, Otherwise};
use crate::{Address, Name, Pc};

/// Where things are in a block.
const NAME: u16 = 1;
const GROUP: u16 = 12;
const RECORD_SIZE: u16 = 14;
const FILE_SIZE: u16 = 16;
const DATE: u16 = 20;
const TIME: u16 = 22;
/// DOS's own place. Here it holds how far a search is.
const FOUND: u16 = 24;
const RECORD: u16 = 32;
const ANY_RECORD: u16 = 33;

/// Records in a group. A block counts both.
const GROUP_SIZE: u32 = 128;

/// AL after a request that couldn't be done.
const FAILED: u8 = 0xFF;

/// Skip the 7 bytes that some blocks have in front, for hidden files.
fn after_extension(pc: &Pc, block: Address) -> Address {
    if pc.memory.peek(block.linear()) == 0xFF {
        block.plus(7)
    } else {
        block
    }
}

/// The name in a block, unless it is on another drive.
pub(crate) fn name_at(pc: &Pc, block: Address) -> Option<Name> {
    let block = after_extension(pc, block);
    if !matches!(pc.memory.peek(block.linear()), 0 | 3) {
        return None;
    }
    let mut name = [0; 11];
    for (offset, letter) in (0..).zip(&mut name) {
        let byte = pc.memory.peek(block.plus(NAME + offset).linear());
        *letter = byte.to_ascii_uppercase();
    }
    Some(Name(name))
}

/// A name as a block has it, from text such as a program's arguments.
pub(crate) struct Parsed {
    /// The drive, from 1 for `A:`. 0 if the text has none.
    pub drive: u8,
    pub name: Name,
    /// How many bytes of the text it took.
    pub len: u16,
    pub has_drive: bool,
    pub has_name: bool,
    pub has_extension: bool,
}

/// Read a name from text. `skips` is whether signs such as `;` may come before it. Spaces may
/// always.
pub(crate) fn parse(letter: impl Fn(u16) -> u8, skips: bool) -> Parsed {
    let is_blank = |byte| matches!(byte, b' ' | b'\t');
    let is_separator = |byte| b":.;,=+ \t".contains(&byte);
    let ends = |byte| is_separator(byte) || byte < b' ' || b"/\"[]<>|\\".contains(&byte);

    let mut at = 0;
    while is_blank(letter(at)) {
        at += 1;
    }
    if skips && is_separator(letter(at)) {
        at += 1;
        while is_blank(letter(at)) {
            at += 1;
        }
    }
    let mut drive = 0;
    let has_drive = letter(at + 1) == b':' && letter(at).is_ascii_alphabetic();
    if has_drive {
        drive = letter(at).to_ascii_uppercase() - b'A' + 1;
        at += 2;
    }
    let part = |at: &mut u16| {
        let mut text = Vec::new();
        while !ends(letter(*at)) {
            text.push(letter(*at));
            *at += 1;
        }
        text
    };
    let name = part(&mut at);
    let mut extension = Vec::new();
    let has_extension = letter(at) == b'.';
    if has_extension {
        at += 1;
        extension = part(&mut at);
    }
    let mut whole = name.clone();
    whole.push(b'.');
    whole.extend(extension);
    Parsed {
        drive,
        name: Name::pattern(&whole),
        len: at,
        has_drive,
        has_name: !name.is_empty(),
        has_extension,
    }
}

/// How a read or write of a record went, as programs get it in AL.
#[derive(Clone, Copy, PartialEq)]
enum Went {
    Well = 0,
    /// Nothing was read, as the file ends before it. Or nothing was written, as the drive is
    /// full or the file can't be changed.
    PastEnd = 1,
    /// The record would go past the end of its segment.
    TooLong = 2,
    /// Part of it was read. The rest is zeros.
    Partly = 3,
}

impl Pc {
    fn word_at(&mut self, block: Address, offset: u16) -> u32 {
        self.memory.read_word(block.plus(offset).linear()) as u32
    }

    fn put_dword(&mut self, block: Address, offset: u16, value: u32) {
        self.put(block.plus(offset), &value.to_le_bytes());
    }

    pub(super) fn use_block(&mut self, number: u8) -> Answer {
        if number == 0x29 {
            self.parse_name();
            return Ok(());
        }
        let block = self.data();
        let name = name_at(self, block);
        let has_extension = after_extension(self, block) != block;
        let block = after_extension(self, block);
        let Some(name) = name else {
            self.cpu.set_al(FAILED);
            return Ok(());
        };
        let al = match number {
            0x0F => self.open_block(block, name),
            0x16 => match self.make_file(name) {
                Ok(()) => self.open_block(block, name),
                Err(_) => FAILED,
            },
            0x10 if self.drive.file(name).is_some() => 0,
            0x11 | 0x12 => self.find_by_block(block, name, number == 0x11, has_extension),
            0x13 => {
                let files = self.drive.files.iter();
                let fits = files.filter(|it| name.matches(&it.name) && !it.is_read_only);
                let names: Vec<Name> = fits.map(|file| file.name).collect();
                for name in &names {
                    self.drive.remove(*name);
                }
                if names.is_empty() {
                    FAILED
                } else {
                    0
                }
            }
            0x14 | 0x15 => {
                let record = self.next_record(block);
                let went = self.record(block, name, record, 0, number == 0x15);
                if matches!(went, Went::Well | Went::Partly) {
                    self.set_next_record(block, record + 1);
                }
                went as u8
            }
            0x17 => self.rename_by_block(block, name),
            0x21 | 0x22 => {
                let record = self.any_record(block);
                self.set_next_record(block, record);
                self.record(block, name, record, 0, number == 0x22) as u8
            }
            0x23 => match self.drive.file(name) {
                Some(file) => {
                    let len = file.contents.len() as u32;
                    let size = self.record_size(block);
                    self.put_dword(block, ANY_RECORD, len.div_ceil(size));
                    0
                }
                None => FAILED,
            },
            0x24 => {
                let record = self.next_record(block);
                self.put_dword(block, ANY_RECORD, record);
                self.cpu.al()
            }
            0x27 | 0x28 => self.several_records(block, name, number == 0x28),
            0x10 => FAILED,
            _ => return Err(Otherwise::Unknown),
        };
        self.cpu.set_al(al);
        Ok(())
    }

    fn open_block(&mut self, block: Address, name: Name) -> u8 {
        let Some(file) = self.drive.file(name) else {
            return FAILED;
        };
        let (len, modified) = (file.contents.len() as u32, file.modified);
        self.put(block, &[3]);
        self.put(block.plus(GROUP), &[0, 0]);
        self.put(block.plus(RECORD_SIZE), &128u16.to_le_bytes());
        self.put_dword(block, FILE_SIZE, len);
        self.put(block.plus(DATE), &modified.packed_date().to_le_bytes());
        self.put(block.plus(TIME), &modified.packed_time().to_le_bytes());
        0
    }

    fn record_size(&mut self, block: Address) -> u32 {
        match self.word_at(block, RECORD_SIZE) {
            0 => 128,
            size => size,
        }
    }

    fn next_record(&mut self, block: Address) -> u32 {
        let group = self.word_at(block, GROUP);
        group * GROUP_SIZE + self.memory.read(block.plus(RECORD).linear()) as u32
    }

    fn set_next_record(&mut self, block: Address, record: u32) {
        let group = (record / GROUP_SIZE) as u16;
        self.put(block.plus(GROUP), &group.to_le_bytes());
        self.put(block.plus(RECORD), &[(record % GROUP_SIZE) as u8]);
    }

    /// The record for requests that can reach any. Large records only have three bytes for it.
    fn any_record(&mut self, block: Address) -> u32 {
        let low = self.word_at(block, ANY_RECORD);
        let mut high = self.word_at(block, ANY_RECORD + 2);
        if self.record_size(block) >= 64 {
            high &= 0xFF;
        }
        high << 16 | low
    }

    /// Read or write one record, `skipped` records from where they go in memory.
    fn record(
        &mut self,
        block: Address,
        name: Name,
        record: u32,
        skipped: u16,
        writes: bool,
    ) -> Went {
        let size = self.record_size(block);
        let start = self.dos.transfer.offset as u32 + skipped as u32 * size;
        if start + size > 0x1_0000 {
            return Went::TooLong;
        }
        let place = Address {
            offset: start as u16,
            ..self.dos.transfer
        };
        let offset = u64::from(record) * u64::from(size);
        let has_room = self.drive.has_room(name, offset + u64::from(size));
        let Ok(offset) = usize::try_from(offset) else {
            return Went::PastEnd;
        };
        let now = self.now();
        if writes {
            let bytes = self.take(place, size as u16);
            let Some(file) = self.drive.file_mut(name).filter(|file| !file.is_read_only) else {
                return Went::PastEnd;
            };
            if !has_room {
                return Went::PastEnd;
            }
            file.contents.write(offset, &bytes);
            file.modified = now;
            file.is_changed = true;
            let len = file.contents.len() as u32;
            self.put_dword(block, FILE_SIZE, len);
            return Went::Well;
        }
        let file = self.drive.file(name);
        let mut bytes = file.map_or(Vec::new(), |it| it.contents.read(offset, size as usize));
        if bytes.is_empty() {
            return Went::PastEnd;
        }
        let is_whole = bytes.len() == size as usize;
        bytes.resize(size as usize, 0);
        self.put(place, &bytes);
        if is_whole {
            Went::Well
        } else {
            Went::Partly
        }
    }

    fn several_records(&mut self, block: Address, name: Name, writes: bool) -> u8 {
        let (first, count) = (self.any_record(block), self.cpu.cx());
        if writes && count == 0 {
            // This is how programs change how long a file is.
            let len = u64::from(first) * u64::from(self.record_size(block));
            if !self.drive.has_room(name, len) {
                return Went::PastEnd as u8;
            }
            if let Some(file) = self.drive.file_mut(name) {
                file.contents.resize(len as usize);
                file.is_changed = true;
            }
            self.put_dword(block, FILE_SIZE, len as u32);
            return 0;
        }
        let mut went = Went::Well;
        let mut done = 0;
        while done < count && went == Went::Well {
            let record = first.wrapping_add(done as u32);
            went = self.record(block, name, record, done, writes);
            if matches!(went, Went::Well | Went::Partly) {
                done += 1;
            }
        }
        self.cpu.set_cx(done);
        let next = first.wrapping_add(done as u32);
        self.put_dword(block, ANY_RECORD, next);
        self.set_next_record(block, next);
        went as u8
    }

    fn find_by_block(&mut self, block: Address, name: Name, first: bool, extended: bool) -> u8 {
        let from = if first {
            0
        } else {
            self.word_at(block, FOUND) as usize
        };
        let mut files = self.drive.files.iter().enumerate().skip(from);
        let Some((index, file)) = files.find(|(_, file)| name.matches(&file.name)) else {
            return FAILED;
        };
        // What a disk's directory has about it: 32 bytes.
        let mut entry = Vec::new();
        entry.extend(file.name.0);
        entry.push(0x20 | file.is_read_only as u8);
        entry.extend([0; 10]);
        entry.extend(file.modified.packed_time().to_le_bytes());
        entry.extend(file.modified.packed_date().to_le_bytes());
        entry.extend([0, 0]); // where it starts, and here it has no such place
        entry.extend((file.contents.len() as u32).to_le_bytes());
        let mut to = self.dos.transfer;
        if extended {
            self.put(to, &[0xFF, 0, 0, 0, 0, 0, entry[11]]);
            to = to.plus(7);
        }
        self.put(to, &[3]);
        self.put(to.plus(1), &entry);
        self.put(block.plus(FOUND), &(index as u16 + 1).to_le_bytes());
        0
    }

    /// The new name is in the block too, 16 bytes after the old one. A `?` there keeps the
    /// letter.
    fn rename_by_block(&mut self, block: Address, old: Name) -> u8 {
        let mut new = [0; 11];
        new.copy_from_slice(&self.take(block.plus(NAME + 16), 11));
        let files = self.drive.files.iter().map(|file| file.name);
        let fits: Vec<Name> = files.filter(|name| old.matches(name)).collect();
        if fits.is_empty() {
            return FAILED;
        }
        for name in fits {
            let mut letters = new.map(|letter| letter.to_ascii_uppercase());
            for (letter, kept) in letters.iter_mut().zip(name.0) {
                if *letter == b'?' {
                    *letter = kept;
                }
            }
            if self.rename(name, Name(letters)).is_err() {
                return FAILED;
            }
        }
        0
    }

    /// Turn text at DS:SI into a block at ES:DI.
    fn parse_name(&mut self) {
        let text = Address {
            segment: self.cpu.ds(),
            offset: self.cpu.si(),
        };
        let block = Address {
            segment: self.cpu.es(),
            offset: self.cpu.di(),
        };
        // Which parts of the block to leave when the text has none.
        let keeps = self.cpu.al();
        let memory = &self.memory;
        let parsed = parse(|at| memory.peek(text.plus(at).linear()), keeps & 1 != 0);
        if parsed.has_drive || keeps & 2 == 0 {
            self.put(block, &[parsed.drive]);
        }
        if parsed.has_name || keeps & 4 == 0 {
            self.put(block.plus(NAME), &parsed.name.0[..8]);
        }
        if parsed.has_extension || keeps & 8 == 0 {
            self.put(block.plus(NAME + 8), &parsed.name.0[8..]);
        }
        self.cpu.set_si(text.plus(parsed.len).offset);
        self.cpu.set_al(match parsed.drive {
            0 | 3 => parsed.name.is_pattern() as u8,
            _ => FAILED,
        });
    }

    /// The two names that DOS reads from a program's arguments before it starts, as blocks.
    pub(crate) fn put_block(&mut self, block: Address, parsed: &Parsed) {
        self.put(block, &[parsed.drive]);
        self.put(block.plus(NAME), &parsed.name.0);
    }
}
