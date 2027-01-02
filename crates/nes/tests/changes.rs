//! Apps can put anything in any field. The machine may then misbehave, but it
//! goes on running.

use emu6502_nes::cartridge::{Board, Cartridge, Mirroring};
use emu6502_nes::machine::Machine;
use emu6502_nes::Nes;

/// A machine partway down a picture with everything switched on, going round in
/// a circle.
fn running() -> Nes {
    let mut program = vec![0xEA; 0x8000];
    program[..3].copy_from_slice(&[0x4C, 0x00, 0x80]); // JMP $8000
    program[0x7FFC..0x7FFE].copy_from_slice(&[0x00, 0x80]);
    let board = Board::Mmc3(Default::default());
    let cartridge = Cartridge::new(board, program, vec![0x55; 0x2000], Mirroring::Vertical);
    let mut nes = Nes::new(cartridge);
    nes.run_cycles(40_000);
    nes.ppu.mask = 0x1E;
    nes.ppu.sprites.fill(100);
    nes.run_cycles(40_000);
    nes
}

/// Make one change, run on, and look at everything.
#[track_caller]
fn survives(change: impl FnOnce(&mut Nes)) {
    let mut nes = running();
    // Someone is listening, so that every voice is mixed too.
    nes.sound.enabled = true;
    change(&mut nes);
    nes.run_cycles(40_000);
    assert!(nes.screen().unwrap().colors().count() > 0);
    nes.ppu.beam();
    for address in 0..=0xFFFF {
        nes.peek(address);
    }
}

#[test]
fn the_video_chip_goes_on_whatever_is_in_it() {
    for value in [0, 8, 33, 63, 64, 200, 255] {
        survives(|nes| nes.ppu.fine_x = value);
        survives(|nes| nes.ppu.loaded_count = value);
        survives(|nes| nes.ppu.search.copied = value);
        survives(|nes| nes.ppu.search.left = value);
        survives(|nes| nes.ppu.sprite_address = value);
        survives(|nes| nes.ppu.palette.fill(value));
        survives(|nes| nes.ppu.picture.fill(value));
        survives(|nes| nes.ppu.tints.fill(value));
    }
    for value in [0, 240, 241, 261, 262, 340, 341, 342, 5000, u16::MAX] {
        survives(|nes| nes.ppu.line = value);
        survives(|nes| nes.ppu.dot = value);
        survives(|nes| nes.ppu.address = value);
        survives(|nes| nes.ppu.next_address = value);
    }
    for value in [0, u64::MAX] {
        survives(|nes| nes.ppu.dots = value);
        survives(|nes| nes.ppu.frame = value);
        survives(|nes| nes.ppu.last_data_read = value);
        survives(|nes| nes.ppu.bus_fades = [value; 8]);
    }
}

#[test]
fn the_rest_goes_on_too() {
    for value in [0, 1, 9, 127, 255] {
        survives(|nes| nes.apu.recording.bits_left = value);
        survives(|nes| nes.apu.recording.level = value);
        survives(|nes| nes.apu.recording.start_in = value);
        survives(|nes| nes.apu.restart_in = value);
        survives(|nes| nes.apu.voices[0].length = value);
        survives(|nes| nes.apu.triangle_left = value);
        survives(|nes| nes.apu.slides[0].timer = value);
        for voice in 0..4 {
            survives(|nes| nes.apu.voices[voice].registers = [value; 4]);
            survives(|nes| {
                nes.apu.voices[voice].length = 200;
                nes.apu.voices[voice].step = value;
                nes.apu.voices[voice].fade.volume = value;
                nes.apu.voices[voice].fade.timer = value;
            });
        }
        survives(|nes| nes.copier.sound_waited = value);
    }
    for value in [0, 1, 255, 256, 300, u16::MAX] {
        survives(|nes| nes.apu.recording.timer = value);
        survives(|nes| nes.apu.recording.left = value);
        survives(|nes| nes.apu.recording.address = value);
        survives(|nes| nes.apu.voices[0].timer = value);
        survives(|nes| nes.apu.noise = value);
        survives(|nes| (nes.copier.page, nes.copier.done) = (Some(2), value));
    }
    for value in [0, 29_829, 50_000, u32::MAX] {
        survives(|nes| nes.apu.frame_cycle = value);
    }
    survives(|nes| nes.apu.most_writes = 0);
}

#[test]
fn a_cartridge_can_lose_its_chips() {
    survives(|nes| nes.cartridge.prg_rom = Default::default());
    survives(|nes| nes.cartridge.chr_rom = Default::default());
    survives(|nes| nes.cartridge.chr_ram = vec![0; 5]);
    survives(|nes| nes.cartridge.prg_ram = vec![0; 5]);
    survives(|nes| nes.cartridge.wiring = Mirroring::FourScreens);
    survives(|nes| nes.cartridge.most_switches = 0);
    for mapper in [0, 1, 2, 3, 4, 5, 7, 9, 10, 11, 34, 66, 71, 118, 119, 206] {
        survives(|nes| nes.cartridge.board = Board::new(mapper).unwrap());
    }
}

#[test]
fn the_beam_is_where_the_next_dots_go() {
    let mut nes = running();
    (nes.ppu.line, nes.ppu.dot) = (12, 0);
    assert_eq!(nes.ppu.beam(), Some((0, 12)));
    nes.ppu.dot = 256;
    assert_eq!(nes.ppu.beam(), None, "the line is finished");
    (nes.ppu.line, nes.ppu.dot) = (240, 5);
    assert_eq!(nes.ppu.beam(), None, "the picture is finished");
}

// Some fields have a neighbor that says what happens to them next. A change to one of
// those must still last, whenever it is made.

#[test]
fn a_note_can_be_held_and_let_go_by_hand() {
    let mut nes = running();
    nes.bus_write(0x4015, 1);
    nes.bus_write(0x4000, 0x9F);
    nes.bus_write(0x4003, 0);
    nes.run_cycles(2);
    nes.apu.voices[0].holds = true;
    nes.run_cycles(400_000);
    assert!(nes.apu.voices[0].holds, "it stays as it was put");
    assert!(nes.apu.voices[0].length > 0, "so the note goes on");
    nes.apu.voices[0].holds = false;
    nes.run_cycles(400_000);
    assert_eq!(nes.apu.voices[0].length, 0);
}

#[test]
fn too_much_volume_is_put_right_at_the_next_step() {
    let mut nes = running();
    nes.bus_write(0x4015, 9);
    nes.bus_write(0x4000, 0x80); // Fades, a step each quarter
    nes.bus_write(0x4003, 8);
    nes.run_cycles(10_000);
    nes.apu.voices[0].fade.volume = 200;
    nes.run_cycles(2 * 7_458);
    assert!(nes.apu.voices[0].fade.volume < 15);

    nes.apu.recording.level = 255;
    nes.apu.recording.silent = false;
    nes.apu.recording.bits = 0;
    nes.run_cycles(2 * 428);
    assert!(nes.apu.levels()[4] < 127);
}

/// Reading recorded sound takes a few cycles, and the processor waits. Someone can stop
/// the recording in the middle of that. The next one must take as long as ever.
#[test]
fn a_recording_stopped_while_the_processor_waits_leaves_nothing_behind() {
    let start = |nes: &mut Nes| {
        // It reads every other cycle, so begin on the same kind.
        nes.run_cycles(nes.apu.can_read as u64);
        nes.bus_write(0x4013, 0);
        nes.bus_write(0x4015, 0x10);
    };
    let how_long = |nes: &mut Nes| {
        start(nes);
        let mut waited = 0;
        while nes.apu.recording.left > 0 {
            nes.tick();
            waited += (nes.copier.sound_waited > 0) as u32;
        }
        waited
    };
    let usual = how_long(&mut running());
    for writes in [true, false] {
        let mut nes = running();
        start(&mut nes);
        while nes.copier.sound_waited == 0 {
            nes.tick();
        }
        if writes {
            nes.bus_write(0x4015, 0);
        } else {
            nes.apu.recording.left = 0;
        }
        nes.run_cycles(1_000);
        assert_eq!(nes.copier.sound_waited, 0);
        assert_eq!(how_long(&mut nes), usual);
    }
}

/// The sound chip can use a byte in the cycle after it got it, and ask for the next at
/// once. It has to wait as long for that one.
#[test]
fn a_byte_asked_for_straight_after_another_takes_as_long() {
    /// How many cycles until it has read another byte.
    fn next_byte(nes: &mut Nes) -> u32 {
        let left = nes.apu.recording.left;
        let mut cycles = 0;
        while nes.apu.recording.left == left {
            nes.tick();
            cycles += 1;
        }
        cycles
    }
    let mut nes = running();
    nes.bus_write(0x4013, 1);
    nes.bus_write(0x4015, 0x10);
    next_byte(&mut nes);
    let uses_it_after = |cycles: u16| {
        let mut nes = nes.clone();
        nes.apu.recording.bits_left = 1;
        nes.apu.recording.timer = cycles;
        next_byte(&mut nes) - cycles as u32
    };
    // It reads only every other cycle, so compare those that begin on the same kind.
    assert_eq!(uses_it_after(1), uses_it_after(101));
}
