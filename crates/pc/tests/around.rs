//! Finding the instructions around a place, where nothing says where they start.

mod common;

use common::{at, pc_with};
use emu6502_pc::{Address, Pc, Row};

/// Where each row starts, and whether it is code.
fn rows(pc: &Pc, place: u16, before: usize, after: usize, known: &[Address]) -> Vec<(u16, bool)> {
    let rows = pc.code_around(at(place), before, after, known);
    rows.iter()
        .map(|row| (row.address.offset, row.is_code))
        .collect()
}

#[rustfmt::skip]
const LOOP: &[u8] = &[
    0xB8, 0x34, 0x12,       // 100: MOV AX,1234
    0x05, 0x01, 0x00,       // 103: ADD AX,1
    0xA3, 0x00, 0x02,       // 106: MOV [0200],AX
    0x49,                   // 109: DEC CX
    0x75, 0xF7,             // 10A: JNZ 103
    0xC3,                   // 10C: RET
];

#[test]
fn reads_on_from_a_place() {
    let pc = pc_with(LOOP, "");
    let found = rows(&pc, 0x103, 0, 4, &[]);
    assert_eq!(
        found,
        [(0x103, true), (0x106, true), (0x109, true), (0x10A, true)]
    );
}

#[test]
fn what_comes_before_ends_where_the_place_starts() {
    let pc = pc_with(LOOP, "");
    let found = rows(&pc, 0x10C, 5, 1, &[]);
    assert_eq!(found[5], (0x10C, true));
    assert_eq!(
        found[1..5],
        [(0x103, true), (0x106, true), (0x109, true), (0x10A, true)]
    );
    // And no byte is missing or there twice.
    let rows = pc.code_around(at(0x10C), 40, 1, &[]);
    for pair in rows.windows(2) {
        assert_eq!(pair[0].address.plus(pair[0].length as u16), pair[1].address);
    }
}

#[test]
fn a_known_place_starts_a_row() {
    // The first byte looks like the start of a longer instruction, and isn't.
    let pc = pc_with(&[0xEA, 0xB8, 0x34, 0x12, 0x40, 0xC3], "");
    assert_eq!(rows(&pc, 0x100, 0, 2, &[])[1].0, 0x105);
    let found = rows(&pc, 0x100, 0, 4, &[at(0x101)]);
    assert_eq!(
        found,
        [(0x100, false), (0x101, true), (0x104, true), (0x105, true)]
    );
    // The same looking back from further on. The byte before is the end of something there.
    let found = rows(&pc, 0x105, 3, 1, &[at(0x101)]);
    assert_eq!(found[1..], [(0x101, true), (0x104, true), (0x105, true)]);
    assert!(found[0].1, "{found:?}");
}

#[test]
fn a_known_place_counts_by_whatever_segment() {
    let pc = pc_with(&[0xEA, 0xB8, 0x34, 0x12, 0x40, 0xC3], "");
    let same = Address {
        segment: at(0).segment + 0x10,
        offset: 1,
    };
    assert_eq!(rows(&pc, 0x100, 0, 2, &[same])[1], (0x101, true));
}

#[test]
fn stops_at_both_ends_of_the_segment() {
    let pc = pc_with(LOOP, "");
    let found = pc.code_around(at(0x0002), 10, 1, &[]);
    assert_eq!(found[0].address, at(0));
    assert!(found.len() <= 3);
    let mut pc = pc;
    // A MOV of three bytes that would go on at the start of the segment
    let last = at(0xFFFE);
    pc.poke(last.linear(), 0xB8);
    let found = pc.code_around(last, 0, 10, &[]);
    assert_eq!(
        found,
        [Row {
            address: last,
            length: 2,
            is_code: false
        }]
    );
}

#[test]
fn names_where_a_jump_leads() {
    let mut pc = pc_with(LOOP, "");
    let to = |pc: &Pc, offset| {
        let place = at(offset);
        pc.instruction_at(place).jump_target(place.segment)
    };
    assert_eq!(to(&pc, 0x10A), Some((at(0).segment, 0x103)));
    assert_eq!(to(&pc, 0x106), None);
    for (index, byte) in [0xEA, 0x21, 0x00, 0x00, 0xF0].into_iter().enumerate() {
        pc.poke(at(0x200 + index as u16).linear(), byte);
    }
    assert_eq!(to(&pc, 0x200), Some((0xF000, 0x21)));
}

#[test]
fn bytes_that_the_processor_cannot_decode_are_no_code() {
    // FF FF is no instruction, and INC AX is.
    let pc = pc_with(&[0xFF, 0xFF, 0x40], "");
    let found = rows(&pc, 0x100, 0, 3, &[]);
    assert!(pc.instruction_at(at(0x100)).is_invalid());
    assert_eq!(found[0], (0x100, false));
    assert_eq!(rows(&pc, 0x102, 0, 1, &[]), [(0x102, true)]);
}
