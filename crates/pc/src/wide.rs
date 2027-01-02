//! 32-bit programs, as `.EXE` files have them.

use alloc::vec::Vec;

use crate::Pc;

/// Where a 32-bit program begins in its file, to recognize it in memory.
///
/// Such a file starts with a DOS extender, or something that looks for one. The extender loads the
/// 32-bit program from further on in the file, and jumps to it.
/// [`Debugger::run_to_32_bit`](crate::Debugger::run_to_32_bit) gets there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WideStart {
    /// The first bytes of its first instructions. `None` stands for one that the extender changes,
    /// to fit the place that it loads the program at.
    pub bytes: Vec<Option<u8>>,
}

/// How many bytes to compare.
const ENOUGH: u64 = 32;

impl WideStart {
    /// Find it in a file. `None` if there is no 32-bit program in it, or if it is packed, so that it
    /// only turns up in memory.
    pub fn in_file(file: &[u8]) -> Option<Self> {
        let Header { part, new } = find(file)?;
        if file.get(new..)?.get(..2) != Some(b"LE") {
            return None;
        }
        // A damaged header can have any number, so these have room for what comes of them.
        let number = |at: u64| -> Option<u64> {
            let at = usize::try_from(at.checked_add(new as u64)?).ok()?;
            long(file, at).map(u64::from)
        };
        let slice = |from: u64, to: u64| {
            let [from, to] = [from, to].map(|at| usize::try_from(at).unwrap_or(usize::MAX));
            file.get(from..to.min(file.len()))
        };
        // The program is in pieces, and each piece in pages.
        let (piece, offset) = (number(0x18)?, number(0x1C)?);
        let page_size = number(0x28).filter(|&size| size > 0)?;
        let pieces = number(0x40)?;
        let first_page = number(pieces + piece.checked_sub(1)? * 24 + 12)?;
        let page = first_page.checked_sub(1)? + offset / page_size;
        let within = offset % page_size;
        let at = part as u64 + number(0x80)? + page * page_size + within;
        let code = slice(at, at + ENOUGH.min(page_size - within))?;
        let mut bytes: Vec<Option<u8>> = code.iter().map(|&byte| Some(byte)).collect();
        if bytes.is_empty() {
            return None;
        }
        // For each page, where its list of changes starts.
        let lists = number(0x68)? + page * 4;
        let changes = new as u64 + number(0x6C)?;
        let list = slice(changes + number(lists)?, changes + number(lists + 4)?)?;
        for (place, size) in changed(list) {
            for at in place..place + size {
                let at = usize::try_from(at as i64 - within as i64).ok();
                if let Some(byte) = at.and_then(|at| bytes.get_mut(at)) {
                    *byte = None;
                }
            }
        }
        Some(Self { bytes })
    }

    /// Whether a PC is about to run exactly this.
    pub fn is_next(&self, pc: &Pc) -> bool {
        let start = pc.next_address();
        let mut bytes = self.bytes.iter().zip(0..);
        start.is_wide
            && bytes.all(|(byte, at)| byte.is_none_or(|it| it == pc.peek(start.plus(at).linear())))
    }
}

/// Whether a file is an `.EXE` with a 32-bit program in it, as most large games from 1993 on are.
///
/// [`Pc::load`] takes those like any other. They bring a DOS extender that gets them running, or
/// look for one in another file.
#[must_use]
pub fn is_32_bit(file: &[u8]) -> bool {
    find(file).is_some()
}

/// Where a 32-bit program's own header is.
struct Header {
    /// Where the part of the file starts that has it.
    part: usize,
    /// Where the header is.
    new: usize,
}

/// A file can have several programs one behind the other, each with a header that says how long
/// it is. An extender is often in front of the 32-bit one.
fn find(file: &[u8]) -> Option<Header> {
    let mut part = 0;
    loop {
        let here = file.get(part..)?;
        let is_dos = here.starts_with(b"MZ");
        if !is_dos && !here.starts_with(b"BW") {
            return None;
        }
        // LC is what DOS/32A makes of LE, to take less room.
        let new = behind(here).saturating_add(part);
        let kind = file.get(new..new.saturating_add(2));
        if is_dos && matches!(kind, Some(b"LE" | b"LC")) {
            return Some(Header { part, new });
        }
        let word = |at| Some(u16::from_le_bytes([*here.get(at)?, *here.get(at + 1)?]) as usize);
        // So many pieces of 512 bytes, and how much of the last one counts, if not all.
        let (last, pieces) = (word(2)?, word(4)?);
        let size = match is_dos && last > 0 {
            true => (pieces * 512 + last).checked_sub(512)?,
            false => pieces * 512 + last,
        };
        part += (size > 0).then_some(size)?;
    }
}

/// Where the header for another system is in an `.EXE`, if it has one. Such files have a small DOS
/// program first, which only says what it needs, and their own behind it.
pub(crate) fn behind(file: &[u8]) -> usize {
    long(file, 0x3C).unwrap_or(0) as usize
}

fn long(file: &[u8], at: usize) -> Option<u32> {
    let bytes = file.get(at..at.checked_add(4)?)?;
    Some(u32::from_le_bytes(bytes.try_into().ok()?))
}

/// The places in a page that an extender changes, and how many bytes at each. A place can be
/// negative, for one that starts on the page before.
fn changed(list: &[u8]) -> Vec<(i32, i32)> {
    let mut found = Vec::new();
    let mut list = list.iter().copied();
    // A list that ends too soon, or has what no DOS program needs, ends here too.
    while let Some(()) = next_changed(&mut list, &mut found) {}
    found
}

fn next_changed(list: &mut impl Iterator<Item = u8>, found: &mut Vec<(i32, i32)>) -> Option<()> {
    let (source, target) = (list.next()?, list.next()?);
    let size = match source & 15 {
        0 => 1,
        2 | 5 => 2,
        6 => 6,
        _ => 4,
    };
    let mut place = |list: &mut dyn Iterator<Item = u8>| {
        found.push((
            i16::from_le_bytes([list.next()?, list.next()?]) as i32,
            size,
        ));
        Some(())
    };
    // One place, or how many follow.
    let has_list = source & 0x20 != 0;
    let count = if has_list { list.next()? } else { 0 };
    if !has_list {
        place(list)?;
    }
    // Then what goes there. All that matters is how long that is. Anything but a place in the
    // program itself is for other systems.
    if target & 3 != 0 {
        return None;
    }
    let piece = if target & 0x40 != 0 { 2 } else { 1 };
    let offset = match source & 15 {
        2 => 0,
        _ if target & 0x10 != 0 => 4,
        _ => 2,
    };
    for _ in 0..piece + offset {
        list.next()?;
    }
    for _ in 0..count {
        place(list)?;
    }
    Some(())
}
