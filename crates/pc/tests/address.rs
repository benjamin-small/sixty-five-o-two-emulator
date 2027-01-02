//! Places in memory, by segment and offset.

use emu6502_pc::x86::{Rights, Segment};
use emu6502_pc::Address;

#[test]
fn in_real_mode_a_segment_starts_at_16_times_its_number() {
    let place = Address::real(0x0742, 0x0100);
    assert_eq!(place.linear(), 0x7520);
    assert_eq!(place.to_string(), "0742:0100");
    // The last one is past 1 MB.
    assert_eq!(Address::real(0xFFFF, 0xFFFF).linear(), 0x10_FFEF);
}

#[test]
fn in_protected_mode_a_segment_starts_where_its_table_said() {
    let mut segment = Segment {
        selector: 0x0170,
        base: 0x12_0000,
        limit: 0xFFFF_FFFF,
        rights: Rights(0x49B),
    };
    let place = Address::in_segment(&segment, 0x0040_1A2C);
    assert_eq!(place.linear(), 0x52_1A2C);
    assert_eq!(place.to_string(), "0170:00401A2C");
    // The same with a small offset, as it is the segment that counts.
    let near = Address::in_segment(&segment, 0x20);
    assert_eq!(near.to_string(), "0170:00000020");
    segment.rights = Rights(0x9B);
    let narrow = Address::in_segment(&segment, 0x20);
    assert_eq!(narrow.to_string(), "0170:0020");
    assert_eq!(narrow.linear(), 0x12_0020);
}

#[test]
fn past_the_end_of_a_segment_it_goes_on_at_the_start() {
    assert_eq!(
        Address::real(0x0742, 0xFFFF).plus(2),
        Address::real(0x0742, 1)
    );
    let wide = Address {
        is_wide: true,
        ..Address::real(0x0742, 0xFFFF)
    };
    assert_eq!(wide.plus(2).offset, 0x1_0001);
    let end = Address {
        offset: 0xFFFF_FFFF,
        ..wide
    };
    assert_eq!(end.plus(2).offset, 1);
    // A segment can end past the last address, and goes on at the first one too.
    let high = Address {
        base: 0xFFFF_F000,
        offset: 0x1010,
        ..wide
    };
    assert_eq!(high.linear(), 0x10);
}
