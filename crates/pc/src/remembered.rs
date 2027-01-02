//! Instructions that were taken apart before.

use alloc::vec;
use alloc::vec::Vec;
use core::fmt;

use emu6502_x86::{Cpu, Fault, Instruction, Size};

use crate::board::{is_video, Board};

/// How many to remember. Two instructions that want the same row take turns.
const ROWS: usize = 1024;
/// Longer instructions are rare, and aren't remembered.
const LONGEST: usize = 8;

/// The instructions that ran lately, so that they needn't be taken apart again.
///
/// Each is kept with the bytes it was made from, and only used while the same bytes are
/// there. So a program may change its own code, and nothing has to notice.
#[derive(Default)]
pub(crate) struct Remembered {
    rows: Vec<Row>,
}

/// A copy of a PC starts without any, as they are large and quickly there again.
impl Clone for Remembered {
    fn clone(&self) -> Self {
        Self::default()
    }
}

/// They change nothing about what the PC does.
impl PartialEq for Remembered {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for Remembered {}

impl fmt::Debug for Remembered {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Remembered")
    }
}

#[derive(Clone, Copy)]
struct Row {
    /// Its offset, the bytes there, and whether the code is 16-bit or 32-bit. `None` if it can't
    /// be used again.
    made_from: Option<(u32, u64, Size)>,
    line: Result<Instruction, Fault>,
}

impl Row {
    const EMPTY: Self = Self {
        made_from: None,
        line: Err(Fault::InvalidOpcode),
    };
}

impl Remembered {
    /// The instruction that the processor runs next.
    #[inline(always)]
    pub(crate) fn next(&mut self, cpu: &mut Cpu, board: &mut Board) -> Result<&Instruction, Fault> {
        if self.rows.is_empty() {
            self.rows = vec![Row::EMPTY; ROWS];
        }
        // The end of the segment comes before any question of pages. Near it, each byte has to be
        // asked about.
        let last = cpu.ip.checked_add(LONGEST as u32 - 1);
        if last.is_none_or(|last| last > cpu.segments[1].limit) {
            let row = &mut self.rows[0];
            row.made_from = None;
            row.line = cpu.fetch_instruction(board);
            return row.line.as_ref().map_err(|fault| *fault);
        }
        let linear = cpu.next_address();
        let physical = cpu.translate(board, linear, false)?;
        let address = board.memory.resolve(physical) as usize;
        let row = &mut self.rows[address % ROWS];
        // The next page can be somewhere else.
        let is_on_page = !cpu.has_pages() || linear & 0xFFF <= 0x1000 - LONGEST as u32;
        let is_plain = is_on_page && !is_video(address as u32);
        let bytes = board
            .memory
            .bytes
            .row::<LONGEST>(address)
            .filter(|_| is_plain);
        let now = bytes.map(|bytes| (cpu.ip, u64::from_le_bytes(bytes), cpu.code_size()));
        if now.is_none() || row.made_from != now {
            row.line = cpu.fetch_instruction(board);
            let is_short = |line: &Instruction| line.length as usize <= LONGEST;
            row.made_from = now.filter(|_| row.line.as_ref().is_ok_and(is_short));
        }
        row.line.as_ref().map_err(|fault| *fault)
    }
}
