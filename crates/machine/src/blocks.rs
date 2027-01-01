//! How a routine branches.

use alloc::collections::{BTreeMap, BTreeSet, VecDeque};
use alloc::vec;
use alloc::vec::Vec;

use emu6502_cpu::{Instruction, Mnemonic, Mode};

use crate::{ByteKind, CodeMap, Machine, Use, UseKind};

/// How many routines to look through on each side of an address for one that gets there.
const NEAR: usize = 16;

/// Instructions that always run one after the other, from the first to the last.
/// Get a routine's with [`CodeMap::blocks`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    /// The address of its first instruction.
    pub start: u16,
    /// Its instructions, in the order they run. There is always one.
    pub instructions: Vec<Instruction>,
    /// Where the processor can go from the end. After a branch there are two ways, with
    /// [`Taken`](WayKind::Taken) first. It is empty after `RTS`, and after a jump through
    /// a pointer, which could go anywhere.
    pub ways: Vec<Way>,
}

/// A way on from the end of a [`Block`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Way {
    /// The address it goes to: the start of another block, or of another routine.
    pub to: u16,
    /// Why it goes there.
    pub kind: WayKind,
    /// Whether another routine starts there. That one's blocks aren't in the list.
    pub leaves: bool,
}

/// Why the processor goes from one block to another.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WayKind {
    /// It is the next instruction, and something else goes there too.
    On,
    /// A `JMP` goes there.
    Jump,
    /// A branch goes there, if its flag says so.
    Taken,
    /// It is after a branch, for when that doesn't jump.
    NotTaken,
}

impl CodeMap {
    /// Where routines start, lowest first: every place in [`known`](Self::known), and
    /// whatever is called by an instruction that [`find`](Self::find) found.
    ///
    /// None of those may lead to some of the code, such as the main part of a program
    /// that came without names, or what an interrupt runs. That has routines of its own,
    /// which start where no instruction leads to, or if there is no such place, at the lowest.
    pub fn routines<M: Machine + ?Sized>(&self, machine: &M) -> Vec<u16> {
        let calls = self.uses(machine, 0..=0xFFFF).into_iter();
        let called = calls.filter(|it: &Use| it.kind == UseKind::Call);
        let known = self.known.iter().copied();
        let mut starts: BTreeSet<u16> = known.chain(called.map(|it| it.address)).collect();

        let code = (0..=0xFFFF).filter(|&at| self.bytes[at as usize] == ByteKind::Start);
        let ways: BTreeMap<u16, Vec<Way>> = code
            .map(|at| (at, self.ways_from(&machine.disassemble(at))))
            .collect();
        let led_to: BTreeSet<u16> = ways.values().flatten().map(|way| way.to).collect();
        let mut seen = BTreeSet::new();
        let mut follow = |start: u16| {
            let mut places = vec![start];
            let is_new = !seen.contains(&start);
            while let Some(at) = places.pop() {
                if seen.insert(at) {
                    places.extend(ways.get(&at).into_iter().flatten().map(|way| way.to));
                }
            }
            is_new
        };
        for &start in &starts {
            follow(start);
        }
        let first = ways.keys().filter(|at| !led_to.contains(at));
        starts.extend(first.chain(ways.keys()).filter(|&&at| follow(at)));
        starts.into_iter().collect()
    }

    /// Divide the routine that starts at an address into blocks: the one it starts with,
    /// then the rest, lowest first. At most `most` of them, those nearest to the start.
    ///
    /// ```
    /// # use emu6502_machine::{CodeMap, FlatMachine};
    /// use emu6502_machine::WayKind;
    ///
    /// // DEX, then BNE back to it, then RTS
    /// let machine = FlatMachine::with_program(0x0600, &[0xCA, 0xD0, 0xFD, 0x60])?;
    /// let mut code = CodeMap::default();
    /// code.find(&machine);
    /// let blocks = code.blocks(&machine, 0x0600, 100);
    /// assert_eq!(blocks.len(), 2);
    /// assert_eq!(blocks[0].instructions.len(), 2);
    /// assert_eq!(blocks[0].ways[0].to, 0x0600);
    /// assert_eq!(blocks[0].ways[0].kind, WayKind::Taken);
    /// assert_eq!(blocks[1].ways, []);
    /// # Ok::<(), emu6502_machine::LoadError>(())
    /// ```
    ///
    /// A call comes back, so it doesn't end a block. Going to where another of the
    /// [`routines`](Self::routines) starts [leaves](Way::leaves) this one.
    ///
    /// Any address gets an answer, even one that holds data. If a routine has more than
    /// `most` blocks, some ways lead to one that isn't in the list.
    pub fn blocks<M: Machine + ?Sized>(&self, machine: &M, start: u16, most: usize) -> Vec<Block> {
        self.divide(machine, start, most, &self.routines(machine))
    }

    /// Where the routine that an address is in starts, which is the one to ask
    /// [`blocks`](Self::blocks) about.
    ///
    /// It is the nearest one before it that gets there without leaving, or else the nearest
    /// after it. If none does, it is the address itself.
    pub fn routine_at<M: Machine + ?Sized>(&self, machine: &M, address: u16) -> u16 {
        let routines = self.routines(machine);
        let (before, after) = routines.split_at(routines.partition_point(|&it| it <= address));
        let gets_there = |&&start: &&u16| {
            let blocks = self.divide(machine, start, usize::MAX, &routines);
            let mut all = blocks.iter().flat_map(|block| &block.instructions);
            all.any(|it| it.address == address)
        };
        let near = before.iter().rev().take(NEAR);
        near.chain(after.iter().take(NEAR))
            .find(gets_there)
            .copied()
            .unwrap_or(address)
    }

    fn divide<M: Machine + ?Sized>(
        &self,
        machine: &M,
        start: u16,
        most: usize,
        routines: &[u16],
    ) -> Vec<Block> {
        let leaves = |to: u16| to != start && routines.binary_search(&to).is_ok();
        let ways = |instruction: &Instruction| {
            let mut ways = self.ways_from(instruction);
            for way in &mut ways {
                way.leaves = leaves(way.to);
            }
            ways
        };

        // Every instruction that it can get to, and those that a block has to start with
        let mut found = BTreeMap::new();
        let mut starts = BTreeSet::from([start]);
        let mut ran_on_into = BTreeSet::new();
        let mut places = vec![start];
        while let Some(at) = places.pop() {
            if found.contains_key(&at) {
                continue;
            }
            let instruction = machine.disassemble(at);
            let ways = ways(&instruction);
            for way in ways.iter().filter(|way| !way.leaves) {
                // Two can run on into the same one, if one of them is inside the other.
                if way.kind != WayKind::On || !ran_on_into.insert(way.to) {
                    starts.insert(way.to);
                }
                places.push(way.to);
            }
            found.insert(at, (instruction, ways));
        }

        // Nearest first, so that a limit leaves out the far end
        let mut blocks: Vec<Block> = Vec::new();
        let mut reached = BTreeSet::from([start]);
        let mut next = VecDeque::from([start]);
        while let Some(start) = next.pop_front().filter(|_| blocks.len() < most) {
            let mut block = Block {
                start,
                instructions: Vec::new(),
                ways: Vec::new(),
            };
            let mut at = start;
            loop {
                let (instruction, ways) = &found[&at];
                block.instructions.push(*instruction);
                match ways[..] {
                    [way]
                        if way.kind == WayKind::On && !way.leaves && !starts.contains(&way.to) =>
                    {
                        at = way.to;
                    }
                    _ => {
                        block.ways.clone_from(ways);
                        break;
                    }
                }
            }
            let inside = block.ways.iter().filter(|way| !way.leaves);
            next.extend(inside.map(|way| way.to).filter(|&to| reached.insert(to)));
            blocks.push(block);
        }
        if let [_, rest @ ..] = &mut blocks[..] {
            rest.sort_by_key(|block| block.start);
        }
        blocks
    }

    /// Where the processor can go from an instruction, leaving out what is known to be data.
    fn ways_from(&self, instruction: &Instruction) -> Vec<Way> {
        let mut ways = ways_from(instruction);
        ways.retain(|way| {
            self.bytes[way.to as usize] == ByteKind::Start || !self.known_data.contains(&way.to)
        });
        ways
    }
}

/// Where the processor can go from an instruction, apart from a call, which comes back.
fn ways_from(instruction: &Instruction) -> Vec<Way> {
    let way = |to, kind| Way {
        to,
        kind,
        leaves: false,
    };
    let next = instruction.next_address();
    match (instruction.opcode.mnemonic, instruction.opcode.mode) {
        (Mnemonic::JMP, Mode::Absolute) => vec![way(instruction.operand, WayKind::Jump)],
        (Mnemonic::JMP | Mnemonic::RTS | Mnemonic::RTI | Mnemonic::BRK | Mnemonic::JAM, _) => {
            vec![]
        }
        _ => match instruction.branch_target() {
            Some(target) => vec![way(target, WayKind::Taken), way(next, WayKind::NotTaken)],
            None => vec![way(next, WayKind::On)],
        },
    }
}
