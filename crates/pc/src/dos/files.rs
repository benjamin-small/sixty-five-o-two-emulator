//! Files by handle, which is the newer of DOS's two ways: a program opens a file by its name
//! and gets a number for it.

use alloc::vec::Vec;

use super::{Answer, Dos, DosError, Otherwise};
use crate::{Address, DateTime, File, Name, Pages, Pc};

/// What a handle leads to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    /// The screen and the keyboard. Programs know it as `CON`.
    Console,
    /// `NUL`, where nothing comes from and everything vanishes.
    Nothing,
    /// A file on the drive.
    File(Name),
    /// What an app gave the program to read, in place of the keyboard.
    Input(Pages),
    /// What an app will give the program to read, once it looks. See
    /// [`Pc::expect_input`](crate::Pc::expect_input).
    Later,
}

/// A file or device that is open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenFile {
    /// What it is.
    pub kind: Kind,
    /// How far into it the next read or write is.
    pub position: usize,
    /// Whether the program may read it.
    pub reads: bool,
    /// Whether the program may write to it.
    pub writes: bool,
    /// What a program told DOS about a device. Only remembered.
    pub settings: u8,
}

impl OpenFile {
    pub(super) fn new(kind: Kind) -> Self {
        Self {
            kind,
            position: 0,
            reads: true,
            writes: true,
            settings: 0,
        }
    }
}

impl Dos {
    /// The open file that a handle is for.
    pub fn at(&self, handle: u16) -> Option<&OpenFile> {
        let index = (*self.handles.get(handle as usize)?)?;
        self.open.get(index)?.as_ref()
    }

    /// The open file that a handle is for, to change it.
    pub fn at_mut(&mut self, handle: u16) -> Option<&mut OpenFile> {
        let index = (*self.handles.get(handle as usize)?)?;
        self.open.get_mut(index)?.as_mut()
    }

    /// The name of the file or device that a handle is for.
    pub fn name_of(&self, handle: u16) -> Option<alloc::string::String> {
        use alloc::string::ToString;
        self.at(handle).map(|file| match &file.kind {
            Kind::Console => "CON".into(),
            Kind::Nothing => "NUL".into(),
            Kind::File(name) => name.to_string(),
            Kind::Input(_) | Kind::Later => "the input".into(),
        })
    }

    /// Put an open file in the list, and return its place.
    pub(super) fn keep(&mut self, file: OpenFile) -> usize {
        let free = self.open.iter().position(Option::is_none);
        let index = free.unwrap_or(self.open.len());
        if index == self.open.len() {
            self.open.push(None);
        }
        self.open[index] = Some(file);
        index
    }

    fn free_handle(&self) -> Result<usize, DosError> {
        let free = self.handles.iter().position(Option::is_none);
        free.ok_or(DosError::TooManyFiles)
    }

    fn close(&mut self, handle: usize) {
        let Some(index) = self.handles[handle].take() else {
            return;
        };
        if !self.handles.contains(&Some(index)) {
            self.open[index] = None;
        }
    }

    fn is_open(&self, name: Name) -> bool {
        let mut open = self.open.iter().flatten();
        open.any(|file| file.kind == Kind::File(name))
    }
}

/// What a name in a request leads to.
#[derive(Clone, Copy, PartialEq)]
enum Named {
    Console,
    Nothing,
    File(Name),
}

impl Pc {
    /// The text at an address, up to a zero.
    fn take_text(&mut self, from: Address) -> Vec<u8> {
        let mut text = Vec::new();
        while text.len() < 128 {
            match self.bus_read(from.plus(text.len() as u16).linear()) {
                0 => break,
                byte => text.push(byte),
            }
        }
        text
    }

    /// Read a name with its folder. There is only one drive, `C:`, with only one folder.
    fn take_name(&mut self, from: Address) -> Result<Named, DosError> {
        let text = self.take_text(from);
        let path = match &text[..] {
            [b'c' | b'C', b':', path @ ..] => path,
            [_, b':', ..] => return Err(DosError::PathNotFound),
            path => path,
        };
        let is_slash = |byte: &u8| matches!(byte, b'\\' | b'/');
        let mut parts: Vec<&[u8]> = path.split(is_slash).collect();
        let name = parts.pop().unwrap_or_default();
        // Devices are in every folder.
        let is_device = |device: &str| {
            let stem = name.split(|&byte| byte == b'.').next().unwrap_or_default();
            stem.eq_ignore_ascii_case(device.as_bytes())
        };
        if is_device("CON") {
            return Ok(Named::Console);
        }
        if is_device("NUL") {
            return Ok(Named::Nothing);
        }
        if parts.iter().any(|part| !matches!(part, [] | [b'.'])) {
            return Err(DosError::PathNotFound);
        }
        Ok(Named::File(Name::pattern(name)))
    }

    /// A name that has to be a file's.
    fn take_file_name(&mut self, from: Address) -> Result<Name, DosError> {
        match self.take_name(from)? {
            Named::File(name) => Ok(name),
            _ => Err(DosError::AccessDenied),
        }
    }

    pub(super) fn use_files(&mut self, number: u8) -> Answer {
        let (al, handle) = (self.cpu.al(), self.cpu.bx());
        match number {
            // There are no other folders.
            0x39 => return Err(DosError::AccessDenied.into()),
            0x3A | 0x3B => {
                let path = self.take_text(self.data());
                let is_root = matches!(&path[..], [b'\\' | b'/' | b'.'])
                    || matches!(&path[..], [b'c' | b'C', b':', b'\\' | b'/' | b'.']);
                match number {
                    0x3B if is_root => {}
                    0x3A if is_root => return Err(DosError::AccessDenied.into()),
                    _ => return Err(DosError::PathNotFound.into()),
                }
            }
            0x47 => {
                if !matches!(self.cpu.dl(), 0 | 3) {
                    return Err(DosError::BadDrive.into());
                }
                let to = Address {
                    segment: self.cpu.ds(),
                    offset: self.cpu.si(),
                };
                self.put(to, &[0]);
            }

            0x3C | 0x5B => {
                let named = self.take_name(self.data())?;
                if let (0x5B, Named::File(name)) = (number, named) {
                    if self.drive.file(name).is_some() {
                        return Err(DosError::FileExists.into());
                    }
                }
                self.create(named)?;
            }
            0x5A => {
                // The folder is already there. The name goes after it.
                let place = self.data();
                let folder = self.take_text(place).len() as u16;
                let name =
                    (0..).map(|number| Name::pattern(alloc::format!("TEMP{number:04}").as_bytes()));
                let name = name
                    .into_iter()
                    .find(|name| self.drive.file(*name).is_none());
                let name = name.ok_or(DosError::AccessDenied)?;
                let text = alloc::format!("{name}\0");
                self.put(place.plus(folder), text.as_bytes());
                let named = self.take_name(place)?;
                self.create(named)?;
            }
            0x3D => self.open(al)?,
            0x3E => {
                self.dos.at(handle).ok_or(DosError::BadHandle)?;
                self.dos.close(handle as usize);
            }
            0x3F => return self.read_file(handle),
            0x40 => {
                let bytes = self.take(self.data(), self.cpu.cx());
                let written = self.write_handle(handle, &bytes)?;
                self.cpu.set_ax(written);
            }
            0x41 => {
                let name = self.take_file_name(self.data())?;
                let file = self.drive.file(name).ok_or(DosError::FileNotFound)?;
                if file.is_read_only || self.dos.is_open(name) {
                    return Err(DosError::AccessDenied.into());
                }
                self.drive.remove(name);
            }
            0x42 => self.seek(handle, al)?,
            0x43 => {
                let name = self.take_file_name(self.data())?;
                let wanted = self.cpu.cx();
                let file = self.drive.file_mut(name).ok_or(DosError::FileNotFound)?;
                match al {
                    0 => {
                        // Only one thing can be set: whether it may be changed.
                        let bits = 0x20 | file.is_read_only as u16;
                        self.cpu.set_cx(bits);
                    }
                    1 => file.is_read_only = wanted & 1 != 0,
                    _ => return Err(DosError::BadRequest.into()),
                }
            }
            0x44 => return self.ask_device(handle, al),
            0x45 => {
                let index = self.index_of(handle)?;
                let free = self.dos.free_handle()?;
                self.dos.handles[free] = Some(index);
                self.cpu.set_ax(free as u16);
            }
            0x46 => {
                let index = self.index_of(handle)?;
                let other = self.cpu.cx() as usize;
                if other >= self.dos.handles.len() {
                    return Err(DosError::BadHandle.into());
                }
                if self.dos.handles[other] != Some(index) {
                    self.dos.close(other);
                }
                self.dos.handles[other] = Some(index);
            }

            0x4E => {
                let pattern = match self.take_name(self.data())? {
                    Named::File(name) => name,
                    // Devices are never found.
                    _ => return Err(DosError::NoMoreFiles.into()),
                };
                let state = self.dos.transfer;
                self.put(state, &[3]);
                self.put(state.plus(1), &pattern.0);
                self.find(0)?;
            }
            0x4F => {
                let next = self.take(self.dos.transfer.plus(12), 2);
                self.find(u16::from_le_bytes([next[0], next[1]]))?;
            }
            0x56 => {
                let old = self.take_file_name(self.data())?;
                let new = self.take_file_name(Address {
                    segment: self.cpu.es(),
                    offset: self.cpu.di(),
                })?;
                self.rename(old, new)?;
            }
            0x57 => {
                let kind = &self.dos.at(handle).ok_or(DosError::BadHandle)?.kind;
                let Kind::File(name) = *kind else {
                    return Ok(());
                };
                let moment = DateTime::unpacked(self.cpu.dx(), self.cpu.cx());
                let file = self.drive.file_mut(name).ok_or(DosError::BadHandle)?;
                match (al, moment) {
                    (0, _) => {
                        self.cpu.set_cx(file.modified.packed_time());
                        self.cpu.set_dx(file.modified.packed_date());
                    }
                    (1, Some(moment)) => file.modified = moment,
                    _ => return Err(DosError::BadRequest.into()),
                }
            }
            0x67 => {
                let count = handle.max(20) as usize;
                if count > self.dos.handles.len() {
                    self.dos.handles.resize(count, None);
                }
            }
            0x68 => {
                self.dos.at(handle).ok_or(DosError::BadHandle)?;
            }
            _ => return Err(Otherwise::Unknown),
        }
        Ok(())
    }

    fn index_of(&self, handle: u16) -> Result<usize, DosError> {
        let index = self.dos.handles.get(handle as usize).copied().flatten();
        index.ok_or(DosError::BadHandle)
    }

    /// Give a file or device a handle.
    fn give_handle(&mut self, file: OpenFile) -> Result<(), DosError> {
        let free = self.dos.free_handle()?;
        let index = self.dos.keep(file);
        self.dos.handles[free] = Some(index);
        self.cpu.set_ax(free as u16);
        Ok(())
    }

    fn create(&mut self, named: Named) -> Result<(), DosError> {
        let name = match named {
            Named::Console => return self.give_handle(OpenFile::new(Kind::Console)),
            Named::Nothing => return self.give_handle(OpenFile::new(Kind::Nothing)),
            Named::File(name) => name,
        };
        self.dos.free_handle()?;
        let is_read_only = self.cpu.cx() & 1 != 0;
        self.make_file(name)?;
        if let Some(file) = self.drive.file_mut(name) {
            file.is_read_only = is_read_only;
        }
        self.give_handle(OpenFile::new(Kind::File(name)))
    }

    /// An empty file with this name, in place of any that has it.
    pub(super) fn make_file(&mut self, name: Name) -> Result<(), DosError> {
        if !name.is_valid() {
            return Err(DosError::PathNotFound);
        }
        if self.drive.file(name).is_some_and(|file| file.is_read_only) {
            return Err(DosError::AccessDenied);
        }
        let modified = self.now();
        self.drive.put(File {
            name,
            contents: Pages::default(),
            modified,
            is_read_only: false,
            is_changed: true,
        });
        Ok(())
    }

    fn open(&mut self, mode: u8) -> Result<(), DosError> {
        let named = self.take_name(self.data())?;
        let (reads, writes) = match mode & 7 {
            0 => (true, false),
            1 => (false, true),
            2 => (true, true),
            _ => return Err(DosError::BadMode),
        };
        let kind = match named {
            Named::Console => Kind::Console,
            Named::Nothing => Kind::Nothing,
            Named::File(name) => {
                let file = self.drive.file(name).ok_or(DosError::FileNotFound)?;
                if writes && file.is_read_only {
                    return Err(DosError::AccessDenied);
                }
                Kind::File(name)
            }
        };
        self.give_handle(OpenFile {
            reads,
            writes,
            ..OpenFile::new(kind)
        })
    }

    fn read_file(&mut self, handle: u16) -> Answer {
        let (to, count) = (self.data(), self.cpu.cx());
        let file = self.dos.at(handle).ok_or(DosError::BadHandle)?;
        if !file.reads {
            return Err(DosError::AccessDenied.into());
        }
        let position = file.position;
        let bytes = match &file.kind {
            Kind::Console => self.read_typed(count as usize)?,
            Kind::Nothing => Vec::new(),
            Kind::Input(contents) => contents.read(position, count as usize),
            Kind::Later => return Err(Otherwise::Waits),
            Kind::File(name) => {
                let file = self.drive.file(*name).ok_or(DosError::BadHandle)?;
                file.contents.read(position, count as usize)
            }
        };
        if let Some(file) = self.dos.at_mut(handle) {
            file.position += bytes.len();
        }
        self.put(to, &bytes);
        self.cpu.set_ax(bytes.len() as u16);
        Ok(())
    }

    /// Read from the keyboard, a line at a time. What doesn't fit stays for the next read.
    fn read_typed(&mut self, most: usize) -> Result<Vec<u8>, Otherwise> {
        if self.dos.line.is_empty() {
            let line = self.take_line(true, usize::MAX)?;
            self.echo(b"\r\n");
            // Ctrl+Z ends what is typed.
            let end = line.iter().position(|&byte| byte == 0x1A);
            self.dos.line.extend(&line[..end.unwrap_or(line.len())]);
            if end.is_none() {
                self.dos.line.extend(b"\r\n");
            }
        }
        let count = most.min(self.dos.line.len());
        Ok(self.dos.line.drain(..count).collect())
    }

    /// Write to an open file. Returns how many bytes that did. As with DOS, a full drive isn't an
    /// error: nothing is written then.
    pub(super) fn write_handle(&mut self, handle: u16, bytes: &[u8]) -> Result<u16, DosError> {
        let now = self.now();
        let file = self.dos.at_mut(handle).ok_or(DosError::BadHandle)?;
        if !file.writes {
            return Err(DosError::AccessDenied);
        }
        match &file.kind {
            Kind::Console => {
                let end = self.printed.len();
                self.printed.write(end, bytes);
                self.show_on_screen(bytes);
            }
            Kind::Nothing => {}
            Kind::Input(_) | Kind::Later => return Err(DosError::AccessDenied),
            Kind::File(name) => {
                let end = file.position as u64 + bytes.len() as u64;
                if !self.drive.has_room(*name, end) {
                    return Ok(0);
                }
                let on_drive = self.drive.file_mut(*name).ok_or(DosError::BadHandle)?;
                if bytes.is_empty() {
                    // This is how programs change how long a file is.
                    on_drive.contents.resize(file.position);
                } else {
                    on_drive.contents.write(file.position, bytes);
                }
                on_drive.modified = now;
                on_drive.is_changed = true;
                file.position += bytes.len();
            }
        }
        Ok(bytes.len() as u16)
    }

    fn seek(&mut self, handle: u16, from: u8) -> Answer {
        let distance = (self.cpu.cx() as u32) << 16 | self.cpu.dx() as u32;
        let file = self.dos.at_mut(handle).ok_or(DosError::BadHandle)?;
        let len = match &file.kind {
            Kind::File(name) => self.drive.file(*name).map_or(0, |file| file.contents.len()),
            Kind::Input(contents) => contents.len(),
            Kind::Later => return Err(Otherwise::Waits),
            Kind::Console | Kind::Nothing => 0,
        };
        let start = match from {
            0 => 0,
            1 => file.position,
            2 => len,
            _ => return Err(DosError::BadRequest.into()),
        };
        // In front of the start it wraps round, and is far behind the end. So it does in DOS.
        let position = (start as u32).wrapping_add(distance);
        if !matches!(file.kind, Kind::Console | Kind::Nothing) {
            file.position = position as usize;
        }
        self.cpu.set_ax(position as u16);
        self.cpu.set_dx((position >> 16) as u16);
        Ok(())
    }

    fn ask_device(&mut self, handle: u16, what: u8) -> Answer {
        // These are about a drive, not a handle.
        if matches!(what, 8 | 9 | 0x0E) {
            if !matches!(self.cpu.bl(), 0 | 3) {
                return Err(DosError::BadDrive.into());
            }
            match what {
                8 => self.cpu.set_ax(1), // it stays in the PC
                9 => self.cpu.set_dx(0), // it isn't on a network
                _ => self.cpu.set_al(0), // it has one letter
            }
            return Ok(());
        }
        let dl = self.cpu.dl();
        let file = self.dos.at_mut(handle).ok_or(DosError::BadHandle)?;
        let is_device = matches!(file.kind, Kind::Console | Kind::Nothing);
        match what {
            0 => {
                let about = match file.kind {
                    Kind::Console => 0x80D3 | file.settings as u16,
                    Kind::Nothing => 0x80C4 | file.settings as u16,
                    // On drive C.
                    _ => 0x0042,
                };
                self.cpu.set_dx(about);
                self.cpu.set_ax(about);
            }
            1 if is_device => file.settings = dl & 0x20,
            1..=5 => return Err(DosError::BadRequest.into()),
            6 => {
                let ready = match &file.kind {
                    Kind::Console => self.has_typed(),
                    Kind::Later => return Err(Otherwise::Waits),
                    Kind::Nothing => false,
                    Kind::Input(contents) => file.position < contents.len(),
                    Kind::File(name) => {
                        let file_on_drive = self.drive.file(*name);
                        file_on_drive.is_some_and(|it| file.position < it.contents.len())
                    }
                };
                self.cpu.set_al(if ready { 0xFF } else { 0 });
            }
            7 => self.cpu.set_al(0xFF),
            0x0A => self.cpu.set_dx(0),
            _ => return Err(Otherwise::Unknown),
        }
        Ok(())
    }

    /// Put the first file from a place in the list on, if it fits the pattern, where the program
    /// looks for it.
    fn find(&mut self, first: u16) -> Result<(), DosError> {
        let state = self.dos.transfer;
        let pattern = self.take(state.plus(1), 11);
        let mut letters = [b' '; 11];
        letters.copy_from_slice(&pattern);
        let pattern = Name(letters);
        let files = self.drive.files.iter().enumerate().skip(first as usize);
        let found = files
            .into_iter()
            .find(|(_, file)| pattern.matches(&file.name));
        let Some((index, file)) = found else {
            let error = if first == 0 && !pattern.is_pattern() {
                DosError::FileNotFound
            } else {
                DosError::NoMoreFiles
            };
            return Err(error);
        };
        let mut about = Vec::new();
        about.push(0x20 | file.is_read_only as u8);
        about.extend(file.modified.packed_time().to_le_bytes());
        about.extend(file.modified.packed_date().to_le_bytes());
        about.extend((file.contents.len() as u32).to_le_bytes());
        // As bytes, as a letter past ASCII is one byte here.
        let (name, extension) = file.name.0.split_at(8);
        about.extend(name.iter().filter(|&&byte| byte != b' '));
        if extension != b"   " {
            about.push(b'.');
            about.extend(extension.iter().filter(|&&byte| byte != b' '));
        }
        about.push(0);
        self.put(state.plus(12), &(index as u16 + 1).to_le_bytes());
        self.put(state.plus(21), &about);
        self.cpu.set_ax(0);
        Ok(())
    }

    pub(super) fn rename(&mut self, old: Name, new: Name) -> Result<(), DosError> {
        if self.drive.file(old).is_none() {
            return Err(DosError::FileNotFound);
        }
        if self.drive.file(new).is_some() || !new.is_valid() {
            return Err(DosError::AccessDenied);
        }
        self.drive.rename(old, new);
        for file in self.dos.open.iter_mut().flatten() {
            if file.kind == Kind::File(old) {
                file.kind = Kind::File(new);
            }
        }
        Ok(())
    }
}
