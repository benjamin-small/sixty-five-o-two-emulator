//! What each register of the two chips says it holds.

mod common;

use common::running;
use emu6502_nes::machine::{Machine, Register};
use emu6502_nes::Nes;

/// An NES that goes round in a circle, with a video chip that listens.
fn waiting() -> Nes {
    let mut nes = running(&[0x4C, 0x00, 0x80]); // JMP $8000
    nes.run_cycles(40_000);
    assert!(nes.ppu.ready);
    nes
}

/// What reading a register gives, and what the chip was last told there.
fn register(nes: &Nes, address: u16) -> (Option<u8>, Option<u8>) {
    let Register { reads, stored, .. } = nes.register_at(address).unwrap();
    (reads, stored)
}

#[test]
fn most_registers_can_only_be_told() {
    let mut nes = waiting();
    let told = [0x2000, 0x2001, 0x2003, 0x2005, 0x2006, 0x4014];
    let sound = (0x4000..=0x4013).filter(|it| !matches!(it, 0x4009 | 0x400D));
    for (value, address) in (0x41..).zip(told.into_iter().chain(sound)) {
        nes.bus_write(address, value);
        assert_eq!(
            register(&nes, address),
            (None, Some(value)),
            "{address:04X}"
        );
    }
    // The video chip's come round again every 8 addresses.
    nes.bus_write(0x3FF9, 0x1E);
    assert_eq!(register(&nes, 0x2001), (None, Some(0x1E)));
    assert_eq!(register(&nes, 0x2009), (None, Some(0x1E)));
}

#[test]
fn a_program_and_the_copying_of_sprites_leave_what_was_told() {
    // LDA #$02, STA $4014, and a JMP to itself
    let mut nes = running(&[0xA9, 0x02, 0x8D, 0x14, 0x40, 0x4C, 0x05, 0x80]);
    nes.bus_write(0x2003, 0x10);
    nes.run_cycles(1000);
    assert_eq!(nes.copier.page, None, "it is done");
    assert_eq!(register(&nes, 0x4014), (None, Some(0x02)));
    // Copying went once around all the sprites, and drawing puts this back to 0.
    nes.ppu.sprite_address = 0;
    assert_eq!(register(&nes, 0x2003), (None, Some(0x10)));
}

#[test]
fn some_can_only_be_read() {
    let mut nes = waiting();
    nes.ppu.vblank = true;
    nes.bus_write(0x2002, 0x15);
    assert_eq!(register(&nes, 0x2002), (Some(nes.peek(0x2002)), None));
    assert_eq!(nes.peek(0x2002), 0x95);
    // These pass a byte on, and go to the next.
    for address in [0x2004, 0x2007] {
        nes.bus_write(address, 0x33);
        assert_eq!(register(&nes, address), (Some(nes.peek(address)), None));
    }
    assert!(nes.ppu.vblank, "looking changes nothing");
}

#[test]
fn some_read_something_else_than_was_stored() {
    let mut nes = waiting();
    // Reading says what is playing.
    nes.bus_write(0x4015, 0x0F);
    assert_eq!(register(&nes, 0x4015).1, Some(0x0F));
    assert_eq!(register(&nes, 0x4015).0.unwrap() & 0x1F, 0);
    // Both controllers look, and answer one by one.
    nes.controller1.buttons.a = true;
    nes.bus_write(0x4016, 1);
    nes.bus_write(0x4016, 0);
    let (reads, stored) = register(&nes, 0x4016);
    assert_eq!((reads.unwrap() & 1, stored), (1, Some(0)));
    nes.bus_write(0x4017, 0xC0);
    let (reads, stored) = register(&nes, 0x4017);
    assert_eq!((reads.unwrap() & 1, stored), (0, Some(0xC0)));
}

#[test]
fn a_chip_answers_with_some_bits_and_the_wires_with_the_rest() {
    let mut nes = waiting();
    nes.controller2.buttons.a = true;
    nes.bus_write(0x4016, 1);
    nes.bus_write(0x4016, 0);
    nes.bus_write(0x4017, 0x40);
    for wires in [0x40, 0x80, 0xC0] {
        nes.bus = wires;
        let it = nes.register_at(0x4017).unwrap();
        assert_eq!((it.reads, it.answers), (Some(wires | 1), 0x1F));
        // The sound chip's settings, and the controller's button
        assert_eq!(it.bits(), 0x41);
    }
    for (address, answers) in [
        (0x2002, 0xE0),
        (0x4015, 0xDF),
        (0x4016, 0x1F),
        (0x2004, 0xFF),
    ] {
        assert_eq!(
            nes.register_at(address).unwrap().answers,
            answers,
            "{address:04X}"
        );
    }
    // Nothing answers for those that can only be told.
    let told = nes.register_at(0x2001).unwrap();
    assert_eq!((told.answers, Some(told.bits())), (0, told.stored));
}

#[test]
fn a_slide_is_not_a_store() {
    for (first, on) in [(0x4000, 1), (0x4004, 2)] {
        let mut nes = waiting();
        nes.bus_write(0x4015, on);
        // Slide to lower notes, as fast as it can.
        for (register, value) in [(0, 0xBF), (1, 0x81), (2, 0xF0), (3, 0x08)] {
            nes.bus_write(first + register, value);
        }
        nes.run_cycles(40_000);
        let kept = nes.apu.voices[usize::from(on) - 1].registers;
        assert_ne!(kept[2..], [0xF0, 0x08], "it did slide");
        assert_eq!(register(&nes, first + 2), (None, Some(0xF0)));
        assert_eq!(register(&nes, first + 3), (None, Some(0x08)));
        // An app's store counts too.
        nes.poke(first + 2, 0x33);
        assert_eq!(register(&nes, first + 2), (None, Some(0x33)));
    }
}

#[test]
fn looking_at_2007_says_what_a_read_gives_even_right_after_one() {
    let mut nes = waiting();
    nes.ppu.palette[1..4].copy_from_slice(&[0x11, 0x22, 0x33]);
    nes.bus_read(0x2002);
    for value in [0x3F, 0x01] {
        nes.bus_write(0x2006, value);
    }
    nes.bus_read(0x2007);
    for _ in 0..4 {
        let looked = nes.register_at(0x2007).unwrap().reads;
        assert_eq!(looked, Some(nes.peek(0x2007)));
        assert_eq!(looked, Some(nes.clone().bus_read(0x2007)));
        nes.tick();
    }
    assert_eq!(nes.peek(0x2007) & 0x3F, 0x22);
}

#[test]
fn the_video_chip_says_where_the_next_picture_starts() {
    let mut nes = waiting();
    nes.bus_read(0x2002);
    for (address, value) in [(0x2000, 0x00), (0x2005, 0x4D), (0x2005, 0x83)] {
        nes.bus_write(address, value);
    }
    assert_eq!(nes.ppu.starts_at(), (0x4D, 0x83));
    // Each of the other screens is a whole one further.
    nes.bus_write(0x2000, 0x03);
    assert_eq!(nes.ppu.starts_at(), (256 + 0x4D, 240 + 0x83));
}

#[test]
fn nothing_else_is_a_register() {
    let nes = waiting();
    for address in [
        0x0000, 0x1FFF, 0x4009, 0x400D, 0x4018, 0x401F, 0x5000, 0x8000,
    ] {
        assert_eq!(nes.register_at(address), None, "{address:04X}");
    }
}

#[test]
fn an_app_can_change_what_was_told() {
    let mut nes = waiting();
    nes.poke(0x2003, 0x20);
    assert_eq!(register(&nes, 0x2003), (None, Some(0x20)));
    nes.ppu.mask = 0x08;
    assert_eq!(register(&nes, 0x2001), (None, Some(0x08)));
    nes.last_stores[5] = 0x44;
    assert_eq!(register(&nes, 0x2005), (None, Some(0x44)));
}

#[test]
fn reset_forgets_what_the_chips_forget() {
    let mut nes = waiting();
    for address in [0x2000, 0x2005, 0x4014, 0x4015] {
        nes.bus_write(address, 0x1F);
    }
    nes.bus_write(0x4017, 0x40);
    nes.reset();
    for address in [0x2000, 0x2005, 0x4014, 0x4015] {
        assert_eq!(register(&nes, address).1, Some(0), "{address:04X}");
    }
    assert_eq!(register(&nes, 0x4017).1, Some(0x40));
}
