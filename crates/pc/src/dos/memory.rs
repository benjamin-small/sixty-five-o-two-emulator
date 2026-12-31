//! Giving memory to a program and taking it back.
//!
//! DOS keeps 16 bytes in front of each part of memory that say whose it is and how long. They
//! are in the PC's memory, where programs can find them, and damage them.

use alloc::vec::Vec;

use emu6502_x86::Bus;

use super::{Answer, DosError, Otherwise};
use crate::Pc;

/// Where the first part's 16 bytes are, as a segment.
pub(crate) const FIRST: u16 = 0x0700;
/// The segment where memory for programs ends: 640 KB.
pub(crate) const END: u16 = 0xA000;

const ANOTHER: u8 = b'M';
const LAST: u8 = b'Z';

/// A part of memory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Piece {
    /// Where it starts, as a segment. The 16 bytes about it are right before.
    pub segment: u16,
    /// How long it is, in units of 16 bytes.
    pub size: u16,
    /// The program that it belongs to, as the segment of its first 256 bytes. 0 if it is free.
    pub owner: u16,
}

impl Piece {
    fn note(self) -> u32 {
        (self.segment as u32 - 1) * 16
    }
}

impl Pc {
    /// The parts of the first 640 KB, in order. It ends early if a program has damaged DOS's
    /// notes.
    pub fn pieces(&self) -> Vec<Piece> {
        let mut pieces = Vec::new();
        let mut note = FIRST;
        loop {
            let at = note as u32 * 16;
            let kind = self.memory.peek(at);
            let piece = Piece {
                segment: note + 1,
                size: self.memory.peek_word(at + 3),
                owner: self.memory.peek_word(at + 1),
            };
            if !matches!(kind, ANOTHER | LAST) {
                return pieces;
            }
            pieces.push(piece);
            match piece.segment.checked_add(piece.size) {
                Some(next) if kind == ANOTHER && next < END => note = next,
                _ => return pieces,
            }
        }
    }

    /// Write the 16 bytes about a part.
    pub(crate) fn note_piece(&mut self, piece: Piece) {
        let at = piece.note();
        let is_last = piece.segment.saturating_add(piece.size) >= END;
        self.memory.write(at, if is_last { LAST } else { ANOTHER });
        self.memory.write_word(at + 1, piece.owner);
        self.memory.write_word(at + 3, piece.size);
    }

    /// Join free parts that are next to each other.
    fn join_free(&mut self) -> Result<Vec<Piece>, DosError> {
        let pieces = self.pieces();
        let end = pieces
            .last()
            .map_or(0, |it| it.segment as u32 + it.size as u32);
        if end != END as u32 {
            return Err(DosError::MemoryDamaged);
        }
        let mut joined: Vec<Piece> = Vec::new();
        for piece in pieces {
            match joined.last_mut() {
                Some(last) if last.owner == 0 && piece.owner == 0 => {
                    last.size += piece.size + 1;
                    let last = *last;
                    self.note_piece(last);
                }
                _ => joined.push(piece),
            }
        }
        Ok(joined)
    }

    /// Cut a part down to a size, if there is room for a free one behind it.
    fn cut(&mut self, piece: Piece, size: u16) {
        let rest = piece.size - size;
        if rest == 0 {
            return self.note_piece(piece);
        }
        self.note_piece(Piece {
            segment: piece.segment + size + 1,
            size: rest - 1,
            owner: 0,
        });
        self.note_piece(Piece { size, ..piece });
    }

    pub(super) fn use_memory(&mut self, number: u8) -> Answer {
        let wanted = self.cpu.bx();
        match number {
            0x48 => {
                let pieces = self.join_free()?;
                let mut free = pieces.iter().filter(|piece| piece.owner == 0);
                let Some(&piece) = free.clone().find(|piece| piece.size >= wanted) else {
                    // It says how much there is, so that the program can ask for that.
                    let most = free.map(|piece| piece.size).max().unwrap_or(0);
                    self.cpu.set_bx(most);
                    return Err(DosError::NotEnoughMemory.into());
                };
                let _ = free.next();
                let owner = self.dos.program;
                self.cut(Piece { owner, ..piece }, wanted);
                self.cpu.set_ax(piece.segment);
            }
            0x49 | 0x4A => {
                let pieces = self.join_free()?;
                let segment = self.cpu.es();
                let index = pieces.iter().position(|piece| piece.segment == segment);
                let index = index.ok_or(DosError::BadPiece)?;
                let mut piece = pieces[index];
                if number == 0x49 {
                    self.note_piece(Piece { owner: 0, ..piece });
                    return Ok(());
                }
                if let Some(next) = pieces.get(index + 1).filter(|next| next.owner == 0) {
                    piece.size += next.size + 1;
                }
                if piece.size < wanted {
                    self.cpu.set_bx(piece.size);
                    return Err(DosError::NotEnoughMemory.into());
                }
                self.cut(piece, wanted);
            }
            0x58 => match self.cpu.al() {
                // The first part that is large enough is always taken.
                0 => self.cpu.set_ax(0),
                1 if self.cpu.bx() == 0 => {}
                _ => return Err(Otherwise::Unknown),
            },
            _ => return Err(Otherwise::Unknown),
        }
        Ok(())
    }
}
