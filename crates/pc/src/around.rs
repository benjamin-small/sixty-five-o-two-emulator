//! Finding the instructions around a place.

use alloc::vec::Vec;

use crate::{Address, Pc};

/// A row of a listing: an instruction, or bytes that fit into none.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Row {
    /// Where it starts.
    pub address: Address,
    /// How many bytes it has.
    pub length: u8,
    /// Whether it is an instruction. Otherwise the processor can't decode them, or they are the bytes
    /// between one and a place that is known to start another.
    pub is_code: bool,
}

/// How many bytes to go back for each instruction that is wanted. Most have two or three.
const BACK: usize = 4;
/// How many starts to try. No instruction is longer.
const TRIES: usize = 15;

impl Pc {
    /// The instructions around a place: up to `before` that end where it starts, and up to
    /// `after` from there on. All are in its segment.
    ///
    /// Instructions have different lengths, and nothing in memory says where each one starts. So
    /// what comes before is a guess. Starting at the wrong byte comes right by itself after a few
    /// instructions, so the nearer ones are more likely to be right. `known` are places where one
    /// does start, such as those that have run, and every one of them starts a row.
    ///
    /// ```
    /// # use emu6502_pc::{Name, Pc};
    /// // MOV AX,1234; INC AX; RET
    /// let mut pc = Pc::default();
    /// pc.load(Name::parse("add.com").unwrap(), &[0xB8, 0x34, 0x12, 0x40, 0xC3], "")?;
    /// let start = pc.next_address();
    /// let rows = pc.code_around(start.plus(3), 1, 2, &[start]);
    /// assert_eq!(rows[0].address, start);
    /// assert_eq!(rows[2].address, start.plus(4));
    /// # Ok::<(), emu6502_pc::LoadError>(())
    /// ```
    pub fn code_around(
        &self,
        at: Address,
        before: usize,
        after: usize,
        known: &[Address],
    ) -> Vec<Row> {
        let place = at.offset as u64;
        let end = if at.is_wide { 1 << 32 } else { 1 << 16 };
        // The same byte has a name in many segments.
        let offsets = known
            .iter()
            .map(|it| it.linear().wrapping_sub(at.base) as u64);
        let mut known: Vec<u64> = offsets.filter(|&offset| offset < end).collect();
        known.push(place);
        known.sort_unstable();

        let mut rows = self.rows_before(at, before, &known);
        let most = rows.len().saturating_add(after);
        if after > 0 {
            self.read_rows(at, place, end, &known, |row| {
                rows.push(row);
                rows.len() < most
            });
        }
        rows
    }

    fn rows_before(&self, at: Address, count: usize, known: &[u64]) -> Vec<Row> {
        if count == 0 {
            return Vec::new();
        }
        let place = at.offset as u64;
        let mut reach = count.saturating_mul(BACK).min(0x1_0000) as u64;
        loop {
            let start = place.saturating_sub(reach);
            // From a known place on, there is nothing to guess.
            let sure = known.iter().copied().find(|&it| it >= start);
            let sure = sure.unwrap_or(place);
            let read = |start| {
                let mut rows = Vec::new();
                self.read_rows(at, start, place, known, |row| {
                    rows.push(row);
                    true
                });
                rows
            };
            // The right byte to start at leads to that place, and doesn't go past it.
            let leads = |rows: &Vec<Row>| {
                let mut guessed = rows.iter().filter(|row| (row.address.offset as u64) < sure);
                guessed.all(|row| row.is_code)
            };
            let mut tries = (start..sure).take(TRIES).map(read);
            let mut rows = tries.find(leads).unwrap_or_else(|| read(start));
            if rows.len() >= count || start == 0 {
                rows.drain(..rows.len().saturating_sub(count));
                return rows;
            }
            reach *= 2;
        }
    }

    /// Read rows from one offset up to another, for as long as `take` wants more. `at` is any
    /// place in the segment.
    fn read_rows(
        &self,
        at: Address,
        from: u64,
        to: u64,
        known: &[u64],
        mut take: impl FnMut(Row) -> bool,
    ) {
        let mut offset = from;
        while offset < to {
            let address = Address {
                offset: offset as u32,
                ..at
            };
            let instruction = self.instruction_at(address);
            let length = instruction.length as u64;
            let next = known.partition_point(|&it| it <= offset);
            let most = known.get(next).map_or(to, |&it| it.min(to)) - offset;
            let row = Row {
                address,
                length: length.min(most) as u8,
                is_code: !instruction.is_invalid() && length <= most,
            };
            if !take(row) {
                return;
            }
            offset += row.length as u64;
        }
    }
}
