//! What an instruction costs and changes, found out by running it.

use alloc::vec;
use alloc::vec::Vec;
use core::fmt;

use emu6502_cpu::{Cpu, Flags, Mode, Opcode, Stage};

/// What [`measure`] found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Measured {
    /// How many bytes it takes up in a program.
    pub bytes: u8,
    /// The fewest clock cycles it can take.
    pub fewest: u32,
    /// The most it can take. Another chip that holds up the processor comes on top of this.
    pub most: u32,
    /// How many a branch takes if it jumps, but not into another page. `None` for anything else.
    pub jumps: Option<u32>,
    /// The flags that it can change are `true` here.
    pub flags: Flags,
}

/// Where the instruction goes. A little before the end of a page, so that a branch can leave it.
const HERE: u16 = 0x20F0;
/// Its operand, as one byte and as an address. The sum of this and [`FAR`] is in the next page.
const LOW: u8 = 0xF0;
const HIGH: u8 = 0x40;
const FAR: u8 = 0x20;
/// Values that tell the flags apart: zero, small, largest positive, most negative, and -1.
const VALUES: [u8; 5] = [0x00, 0x01, 0x7F, 0x80, 0xFF];

/// Run an instruction with many different values, on a processor of its own, and say what it
/// took. `None` for the opcodes that lock up the processor.
pub fn measure(opcode: u8) -> Option<Measured> {
    let opcode = Opcode::decode(opcode);
    let mut memory = vec![0; 0x10000];
    let mut measured = Measured {
        bytes: opcode.len(),
        fewest: u32::MAX,
        most: 0,
        jumps: None,
        flags: Flags::default(),
    };
    let mut attempt = |operand: u8, index: u8, a: u8, value: u8, set: bool| {
        memory[HERE as usize..][..3].copy_from_slice(&[opcode.byte, operand, HIGH]);
        // A pointer, wherever X says to look for it, and the value wherever that leads.
        for at in [LOW, LOW.wrapping_add(index)] {
            memory[at as usize] = LOW;
            memory[at as usize + 1] = HIGH;
        }
        let address = u16::from_le_bytes([LOW, HIGH]);
        for at in [address, address + index as u16] {
            memory[at as usize] = value;
        }

        let mut cpu = Cpu::new();
        cpu.jump_to(HERE);
        (cpu.a, cpu.x, cpu.y, cpu.sp) = (a, index, index, 0x80);
        cpu.flags = every(set);
        let mut cycles = 0;
        let mut has_jumped = false;
        loop {
            let done = cpu.tick(&mut memory);
            cycles += 1;
            has_jumped |= done.stage == Stage::BranchTaken;
            if cpu.is_jammed() {
                return None;
            }
            if cpu.is_between_instructions() {
                break;
            }
        }
        measured.fewest = measured.fewest.min(cycles);
        measured.most = measured.most.max(cycles);
        let changed = Flags::from_byte(cpu.flags.to_byte() ^ every(set).to_byte());
        let so_far = measured.flags.to_byte();
        measured.flags = Flags::from_byte(so_far | changed.to_byte());
        Some(has_jumped.then_some(cycles))
    };

    // A branch goes as far as its operand says, so this one leaves the page.
    let is_branch = opcode.mode == Mode::Relative;
    let operand = if is_branch { FAR } else { LOW };
    for index in [0, FAR] {
        for a in VALUES {
            for value in VALUES {
                attempt(operand, index, a, value, false)?;
                attempt(operand, index, a, value, true)?;
            }
        }
    }
    if is_branch {
        let near = [false, true].map(|set| attempt(2, 0, 0, 0, set));
        measured.jumps = near.into_iter().flatten().flatten().next();
    }
    Some(measured)
}

fn every(set: bool) -> Flags {
    Flags::from_byte(if set { 0xFF } else { 0 })
}

/// The letters of the flags that are `true`, in the order that the processor keeps them.
pub fn letters(flags: Flags) -> Vec<char> {
    let all = [
        ('N', flags.negative),
        ('V', flags.overflow),
        ('D', flags.decimal),
        ('I', flags.interrupt_disable),
        ('Z', flags.zero),
        ('C', flags.carry),
    ];
    all.into_iter()
        .filter(|(_, is)| *is)
        .map(|(letter, _)| letter)
        .collect()
}

/// `3 bytes. 4 cycles, or 5 into the next page. Can change N and Z.`
impl fmt::Display for Measured {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let plural = if self.bytes == 1 { "" } else { "s" };
        write!(f, "{} byte{plural}. {} cycles", self.bytes, self.fewest)?;
        if let Some(jumps) = self.jumps {
            write!(
                f,
                ", {jumps} if it jumps, {} if that is into another page",
                self.most
            )?;
        } else if self.most > self.fewest {
            write!(f, ", or {} into the next page", self.most)?;
        }
        let letters = letters(self.flags);
        let Some((last, rest)) = letters.split_last() else {
            return write!(f, ". Changes no flags.");
        };
        write!(f, ". Can change ")?;
        for (at, letter) in rest.iter().enumerate() {
            let comma = if at == 0 { "" } else { ", " };
            write!(f, "{comma}{letter}")?;
        }
        let and = if rest.is_empty() { "" } else { " and " };
        write!(f, "{and}{last}.")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn bytes_cycles_and_flags_come_from_running_it() {
        let cases = [
            (0xA9, "2 bytes. 2 cycles. Can change N and Z."),
            (0xBD, "3 bytes. 4 cycles, or 5 into the next page. Can change N and Z."),
            (0x9D, "3 bytes. 5 cycles. Changes no flags."),
            (0xB1, "2 bytes. 5 cycles, or 6 into the next page. Can change N and Z."),
            (0xF0, "2 bytes. 2 cycles, 3 if it jumps, 4 if that is into another page. Changes no flags."),
            (0x20, "3 bytes. 6 cycles. Changes no flags."),
            (0x69, "2 bytes. 2 cycles. Can change N, V, Z and C."),
            (0x28, "1 byte. 4 cycles. Can change N, V, D, I, Z and C."),
            (0x24, "2 bytes. 3 cycles. Can change N, V and Z."),
            (0x38, "1 byte. 2 cycles. Can change C."),
        ];
        for (opcode, words) in cases {
            assert_eq!(measure(opcode).unwrap().to_string(), words, "{opcode:02X}");
        }
    }

    #[test]
    fn only_the_twelve_that_lock_up_cannot_be_measured() {
        let jams = (0..=255)
            .filter(|&opcode| measure(opcode).is_none())
            .count();
        assert_eq!(jams, 12);
    }

    #[test]
    fn every_branch_says_what_jumping_costs() {
        for opcode in 0..=255 {
            let is_branch = Opcode::decode(opcode).mode == Mode::Relative;
            let jumps = measure(opcode).and_then(|it| it.jumps);
            assert_eq!(jumps, is_branch.then_some(3), "{opcode:02X}");
        }
    }
}
