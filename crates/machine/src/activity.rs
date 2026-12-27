//! A record of what the processor has been touching.

use alloc::collections::VecDeque;
use alloc::vec;
use alloc::vec::Vec;

use emu6502_cpu::BusCycle;

const ADDRESSES: usize = 0x10000;

/// Counts of what has happened at each address, and the latest bus cycles.
///
/// Apps read this to light up memory as it is used. Everything can be changed
/// directly: zero one count, clear them all, or switch recording off.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Activity {
    /// While false, nothing is recorded.
    pub enabled: bool,
    /// How often each address was read, not counting opcode fetches.
    pub reads: Vec<u32>,
    /// How often each address was written.
    pub writes: Vec<u32>,
    /// How often an instruction started at each address.
    pub fetches: Vec<u32>,
    /// The latest bus cycles, oldest first.
    pub recent: VecDeque<BusCycle>,
    /// How many cycles to keep in `recent`.
    pub recent_limit: usize,
}

impl Default for Activity {
    fn default() -> Self {
        Self {
            enabled: true,
            reads: vec![0; ADDRESSES],
            writes: vec![0; ADDRESSES],
            fetches: vec![0; ADDRESSES],
            recent: VecDeque::new(),
            recent_limit: 256,
        }
    }
}

impl Activity {
    /// Add one bus cycle. Machines call this for you. Reads repeated while the
    /// processor is paused appear in `recent` but are not counted.
    pub fn record(&mut self, cycle: BusCycle) {
        if !self.enabled {
            return;
        }
        if !cycle.stalled {
            let counts = match (cycle.is_write, cycle.is_opcode_fetch) {
                (true, _) => &mut self.writes,
                (_, true) => &mut self.fetches,
                _ => &mut self.reads,
            };
            if let Some(count) = counts.get_mut(cycle.address as usize) {
                *count = count.saturating_add(1);
            }
        }
        self.recent.push_back(cycle);
        while self.recent.len() > self.recent_limit {
            self.recent.pop_front();
        }
    }

    /// Set every count to zero and forget the recent cycles.
    pub fn clear(&mut self) {
        self.reads.fill(0);
        self.writes.fill(0);
        self.fetches.fill(0);
        self.recent.clear();
    }
}
