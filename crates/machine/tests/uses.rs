//! Finding the instructions that name an address.

use emu6502_machine::{CodeMap, FlatMachine, Use, UseKind};

/// What uses some addresses in a short program at 0600.
fn uses(program: &[u8], first: u16, last: u16) -> Vec<Use> {
    let machine = FlatMachine::with_program(0x0600, program).unwrap();
    let mut code = CodeMap::default();
    code.known.push(0x0600);
    code.find(&machine);
    code.uses(&machine, first..=last)
}

/// The only use of an address, by the instruction that the program starts with.
fn only(program: &[u8], address: u16) -> UseKind {
    let found = uses(program, address, address);
    let [Use {
        by: 0x0600, kind, ..
    }] = found[..]
    else {
        panic!("{found:?}");
    };
    kind
}

#[test]
fn each_way_to_use_an_address_is_told_apart() {
    assert_eq!(only(&[0x20, 0x03, 0x06, 0x60], 0x0603), UseKind::Call); // JSR
    assert_eq!(only(&[0x4C, 0x03, 0x06, 0x60], 0x0603), UseKind::Jump); // JMP
    assert_eq!(only(&[0xF0, 0x01, 0x60, 0x60], 0x0603), UseKind::Branch); // BEQ
    assert_eq!(only(&[0xA5, 0x10, 0x60], 0x10), UseKind::Read); // LDA
    assert_eq!(only(&[0x8D, 0x20, 0xD0, 0x60], 0xD020), UseKind::Write); // STA
    assert_eq!(only(&[0xE6, 0x10, 0x60], 0x10), UseKind::Change); // INC
}

#[test]
fn a_change_both_reads_and_writes() {
    assert!(UseKind::Change.reads() && UseKind::Change.writes());
    assert!(UseKind::Read.reads() && !UseKind::Read.writes());
    assert!(!UseKind::Write.reads() && UseKind::Write.writes());
    for kind in [UseKind::Call, UseKind::Jump, UseKind::Branch] {
        assert!(!kind.reads() && !kind.writes());
    }
}

/// X and Y can be anything, so the address before adding them is the one to go by.
#[test]
fn an_index_counts_for_where_it_starts() {
    assert_eq!(only(&[0x9D, 0x00, 0x20, 0x60], 0x2000), UseKind::Write); // STA $2000,X
    assert_eq!(only(&[0xB6, 0x40, 0x60], 0x40), UseKind::Read); // LDX $40,Y
}

/// They read the address that they go through. What is there could be anywhere.
#[test]
fn going_through_a_pointer_only_reads_the_pointer() {
    assert_eq!(only(&[0x91, 0xFB, 0x60], 0xFB), UseKind::Read); // STA ($FB),Y
    assert_eq!(only(&[0x81, 0xFB, 0x60], 0xFB), UseKind::Read); // STA ($FB,X)
    assert_eq!(only(&[0x6C, 0x14, 0x03], 0x0314), UseKind::Read); // JMP ($0314)
}

#[test]
fn plain_numbers_and_data_use_nothing() {
    // LDA #$10, RTS, then what would be LDA $10
    assert_eq!(uses(&[0xA9, 0x10, 0x60, 0xA5, 0x10], 0x10, 0x10), []);
    // ASL A and PHA
    assert_eq!(uses(&[0x0A, 0x48, 0x60], 0, 0x05FF), []);
}

/// So an app can ask about a variable of several bytes.
#[test]
fn several_addresses_come_in_the_order_of_the_code() {
    // LDA $11, STA $10, LDA $12
    let found = uses(&[0xA5, 0x11, 0x85, 0x10, 0xA5, 0x12, 0x60], 0x10, 0x11);
    let expected = [
        Use {
            by: 0x0600,
            address: 0x11,
            kind: UseKind::Read,
        },
        Use {
            by: 0x0602,
            address: 0x10,
            kind: UseKind::Write,
        },
    ];
    assert_eq!(found, expected);
}
