//! The console around the cartridge.

mod common;

use common::running;
use emu6502_nes::machine::{Debugger, History, Machine};
use emu6502_nes::{Buttons, Nes};

/// Run a number of instructions.
fn steps(nes: &mut Nes, count: usize) {
    for _ in 0..count {
        nes.step_instruction();
    }
}

#[test]
fn sums_are_never_decimal() {
    let mut nes = running(&[0xF8, 0x18, 0xA9, 0x09, 0x69, 0x01]); // SED, CLC, LDA #9, ADC #1
    steps(&mut nes, 4);
    assert_eq!(nes.cpu.a, 0x0A);
}

#[test]
fn memory_repeats() {
    let mut nes = running(&[0xA9, 0x42, 0x8D, 0x34, 0x19]); // LDA #$42, STA $1934
    steps(&mut nes, 2);
    for address in [0x0134, 0x0934, 0x1134, 0x1934] {
        assert_eq!(nes.peek(address), 0x42);
    }
}

#[test]
fn nothing_answers_with_what_was_on_the_wires() {
    let mut nes = running(&[0xAD, 0x00, 0x50]); // LDA $5000
    steps(&mut nes, 1);
    assert_eq!(nes.cpu.a, 0x50);
}

#[test]
fn controllers_send_one_button_at_a_time() {
    let mut nes = running(&[]);
    nes.controller1.buttons = Buttons {
        start: true,
        right: true,
        ..Buttons::default()
    };
    nes.bus_write(0x4016, 1);
    nes.bus_write(0x4016, 0);
    let sent: Vec<u8> = (0..10)
        .map(|_| {
            nes.run_cycles(4);
            let looked = nes.peek(0x4016) & 1;
            let read = nes.bus_read(0x4016) & 1;
            assert_eq!(looked, read);
            read
        })
        .collect();
    assert_eq!(sent, [0, 0, 0, 1, 0, 0, 0, 1, 1, 1]);
}

#[test]
fn a_step_after_copying_sprites_still_runs_an_instruction() {
    let program = [0xA9, 0x02, 0x8D, 0x14, 0x40, 0xE8, 0xE8]; // LDA #2, STA $4014, INX, INX
    let mut nes = running(&program);
    steps(&mut nes, 2);
    assert_eq!((nes.cpu.pc, nes.cpu.x), (0x8005, 0));
    let taken = nes.step_instruction();
    assert!((515..=516).contains(&taken), "{taken}");
    assert_eq!((nes.cpu.pc, nes.cpu.x), (0x8006, 1));
    // The next has nothing to wait for.
    assert_eq!(nes.step_instruction(), 2);
    assert_eq!(nes.cpu.x, 2);
}

#[test]
fn copying_sprites_pauses_the_processor() {
    // LDA #2, STA $4014, INX, with or without a cycle more before it
    for (program, before) in [
        (vec![0xA9, 0x02, 0x8D, 0x14, 0x40, 0xE8], 2),
        (vec![0xA5, 0x10, 0xA9, 0x02, 0x8D, 0x14, 0x40, 0xE8], 3),
    ] {
        let mut nes = running(&program);
        for at in 0..=255 {
            nes.poke(0x0200 + at, at as u8 ^ 0x5A);
        }
        steps(&mut nes, before);
        let start = nes.cpu.cycles;
        nes.activity.recent_limit = 1000;
        nes.run_until(1000, |nes| nes.cpu.x == 1);
        let took = nes.cpu.cycles - start - 2;
        assert!(took == 513 || took == 514, "{took}");
        let sprites: Vec<u8> = (0..=255).map(|at| at ^ 0x5A).collect();
        assert_eq!(nes.ppu.sprites[..], sprites[..]);

        let copies = nes.activity.recent.iter().filter_map(|cycle| cycle.other);
        let copies: Vec<_> = copies.collect();
        assert_eq!(copies.len(), 512);
        assert_eq!(
            (copies[2].address, copies[2].value, copies[2].is_write),
            (0x0201, 0x5B, false)
        );
        assert_eq!(
            (copies[3].address, copies[3].value, copies[3].is_write),
            (0x2004, 0x5B, true)
        );
    }
}

#[test]
fn looking_changes_nothing() {
    let mut nes = running(&[0x4C, 0x00, 0x80]);
    nes.run_until(100_000, |nes| nes.ppu.vblank);
    let before = nes.clone();
    for address in 0..=0xFFFF {
        nes.peek(address);
    }
    assert!(nes == before);
    assert_eq!(nes.peek(0x2002) & 0x80, 0x80);
    assert_eq!(nes.bus_read(0x2002) & 0x80, 0x80);
    assert_eq!(nes.peek(0x2002) & 0x80, 0);
}

/// Turns on the picture and its interrupt, then counts.
const COUNTING: [u8; 17] = [
    0x2C, 0x02, 0x20, 0x10, 0xFB, // until the first picture ends
    0x2C, 0x02, 0x20, 0x10, 0xFB, // and the next
    0xA9, 0x1E, 0x8D, 0x01, 0x20, // LDA #$1E, STA $2001
    0xE8, 0xE6,
];

#[test]
fn draws_sixty_pictures_a_second_with_every_other_one_a_dot_shorter() {
    let mut program = COUNTING.to_vec();
    program.extend([0x10, 0x4C, 0x0F, 0x80]); // INX, INC $10, JMP
    let mut nes = running(&program);
    nes.run_frame(|_| false);
    nes.run_frame(|_| false);
    nes.run_frame(|_| false);
    let start = nes.ppu.dots;
    nes.run_frame(|_| false);
    nes.run_frame(|_| false);
    let took = nes.ppu.dots - start;
    assert!(took.abs_diff(341 * 262 * 2 - 1) <= 3, "{took}");
}

#[test]
fn draws_backgrounds_and_sprites() {
    let mut nes = running(&[0x4C, 0x00, 0x80]);
    nes.run_frame(|_| false);
    nes.run_frame(|_| false);
    // Shape 1 is solid color 1, and shape 2 solid color 3.
    for row in 0..8 {
        std::sync::Arc::make_mut(&mut nes.cartridge.chr_rom)[0x10 + row] = 0xFF;
        std::sync::Arc::make_mut(&mut nes.cartridge.chr_rom)[0x20 + row] = 0xFF;
        std::sync::Arc::make_mut(&mut nes.cartridge.chr_rom)[0x28 + row] = 0xFF;
    }
    nes.ppu.screens[32 * 2 + 5] = 1; // row 2, column 5
    nes.ppu.palette = [0x0F; 32];
    nes.ppu.palette[1] = 0x21;
    nes.ppu.palette[0x13] = 0x16;
    nes.ppu.palette[0x17] = 0x2A;
    nes.ppu.sprites.fill(0xFF);
    nes.ppu.sprites[..4].copy_from_slice(&[15, 2, 0x00, 44]); // half over it
    nes.ppu.sprites[4..8].copy_from_slice(&[15, 2, 0x21, 36]); // half behind it
    (nes.ppu.address, nes.ppu.next_address) = (0, 0);
    nes.poke(0x2001, 0x1E);
    nes.run_frame(|_| false);
    nes.run_frame(|_| false);
    let row: Vec<u8> = nes.ppu.picture[16 * 256 + 32..][..24].to_vec();
    let expected = [
        [0x0F; 4], [0x2A; 4], [0x21; 4], [0x16; 4], [0x16; 4], [0x0F; 4],
    ]
    .concat();
    assert_eq!(row, expected);
    assert_eq!(nes.ppu.picture[15 * 256 + 41], 0x0F);
    assert!(nes.ppu.sprite_zero_hit);
    assert!(!nes.ppu.sprite_overflow);

    // Nine on one line are one too many.
    for sprite in 0..9 {
        nes.ppu.sprites[sprite * 4..][..4].copy_from_slice(&[99, 2, 0, sprite as u8 * 16]);
    }
    nes.run_frame(|_| false);
    nes.run_frame(|_| false);
    assert!(nes.ppu.sprite_overflow);
    assert_eq!(nes.ppu.picture[100 * 256 + 7 * 16], 0x16);
    assert_eq!(nes.ppu.picture[100 * 256 + 8 * 16], 0x0F);
}

#[test]
fn going_back_puts_every_part_back() {
    let mut program = COUNTING.to_vec();
    program.extend([0x10, 0x8D, 0x14, 0x40, 0x4C, 0x0F, 0x80]); // and copies sprites
    let mut nes = running(&program);
    let mut debugger = Debugger::default();
    let mut history = History::default();
    history.run(&mut debugger, &mut nes, 200_000);
    let mut then = nes.clone();
    for _ in 0..300 {
        debugger.goal = Some(emu6502_nes::machine::Goal::Instruction);
        history.run(&mut debugger, &mut nes, 2000);
    }
    let went = history.back(&mut debugger, &mut nes, 300);
    assert_eq!(went, 300);
    // It goes to where an instruction began.
    then.activity = nes.activity.clone();
    assert!(nes.cpu.cycles <= then.cpu.cycles);
    let left = then.cpu.cycles - nes.cpu.cycles;
    nes.run_cycles(left);
    then.activity = nes.activity.clone();
    assert!(nes == then);
}

#[test]
fn a_reset_keeps_memory_and_a_new_start_does_not() {
    let mut nes = running(&[0x4C, 0x00, 0x80]);
    nes.poke(0x0010, 0x42);
    nes.controller1.buttons.a = true;
    nes.reset();
    nes.step_instruction();
    assert_eq!((nes.cpu.pc, nes.peek(0x0010)), (0x8000, 0x42));
    nes.switch_off_and_on();
    nes.step_instruction();
    assert_eq!((nes.cpu.pc, nes.peek(0x0010)), (0x8000, 0));
    assert!(nes.controller1.buttons.a);
}

#[test]
fn says_when_a_program_wants_sound() {
    // LDA #1, STA $4015, STA $4003
    let mut nes = running(&[0xA9, 0x01, 0x8D, 0x15, 0x40, 0x8D, 0x03, 0x40]);
    steps(&mut nes, 2);
    assert_eq!(nes.unsupported.names().count(), 0);
    steps(&mut nes, 1);
    assert_eq!(nes.unsupported.names().collect::<Vec<_>>(), ["sound"]);
    nes.run_cycles(2);
    assert_eq!(nes.peek(0x4015) & 1, 1, "the note is on");
    nes.run_cycles(400_000);
    assert_eq!(nes.peek(0x4015) & 1, 0, "and ends by itself");
}
