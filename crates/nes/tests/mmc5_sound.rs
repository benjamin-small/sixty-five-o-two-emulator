//! The voices inside the MMC5: two pulses, beside the console's own, and recorded sound.

mod common;

use common::running;
use emu6502_nes::apu::{mix, Silence};
use emu6502_nes::cartridge::{Board, Cartridge, Mirroring, Mmc5};
use emu6502_nes::machine::{Machine, Register};
use emu6502_nes::{Nes, CYCLES_PER_SECOND};

const PULSE1: usize = 0;
const PULSE3: usize = 5;
const PULSE4: usize = 6;
const RECORDING: usize = 7;

/// How many cycles from one beat of its clock to the next.
const BEAT: usize = 7_424;

/// A program that goes round in a circle on an MMC5, with these written. At `$8000` there is ROM with
/// the numbers 0 to 255 over and over.
fn playing(writes: &[(u16, u8)]) -> Nes {
    let mut program: Vec<u8> = (0..0x8000).map(|at| at as u8).collect();
    program[0x6000..][..3].copy_from_slice(&[0x4C, 0x00, 0xE0]);
    // Whatever interrupts counts itself, and lets the recording go on.
    let interrupted = [0xE6, 0x10, 0xAD, 0x10, 0x50, 0x40]; // INC $10, LDA $5010, RTI
    program[0x6100..][..6].copy_from_slice(&interrupted);
    program[0x7FFA..].copy_from_slice(&[0x00, 0xE0, 0x00, 0xE0, 0x00, 0xE1]);
    let board = Board::new(5).unwrap();
    let mut nes = Nes::new(Cartridge::new(board, program, vec![], Mirroring::Vertical));
    nes.run_cycles(10);
    nes.bus_write(0x5114, 0x80);
    nes.bus_write(0x5115, 0x81);
    for &(address, value) in writes {
        nes.bus_write(address, value);
    }
    nes
}

fn chip(nes: &Nes) -> &Mmc5 {
    match &nes.cartridge.board {
        Board::Mmc5(chip) => chip,
        other => panic!("{}", other.name()),
    }
}

/// The voice's level at every cycle.
fn levels(nes: &mut Nes, voice: usize, cycles: usize) -> Vec<u8> {
    let tick = |_| {
        nes.tick();
        nes.levels()[voice]
    };
    (0..cycles).map(tick).collect()
}

/// The levels one after another, and how many cycles each lasted, without the first and last, which
/// may have been cut short.
fn runs(levels: &[u8]) -> Vec<(u8, usize)> {
    let runs: Vec<_> = levels.chunk_by(|one, next| one == next).collect();
    let whole = runs[1..runs.len() - 1].iter();
    whole.map(|run| (run[0], run.len())).collect()
}

/// The same note on the console and on the chip, in every shape and at many pitches and volumes.
#[test]
fn its_pulses_sound_like_the_consoles() {
    for (voice, base) in [(PULSE3, 0x5000), (PULSE4, 0x5004)] {
        for shape in 0..4_u8 {
            for period in [8_u16, 99, 253, 0x3FF] {
                let volume = (period % 15) as u8 + 1;
                let [low, high] = period.to_le_bytes();
                let note = [(0, shape << 6 | 0x30 | volume), (2, low), (3, high)];
                let mut nes = playing(&[(0x4015, 1), (0x5015, 3), (0x4001, 0x08)]);
                for (register, value) in note {
                    nes.bus_write(0x4000 + register, value);
                    nes.bus_write(base + register, value);
                }
                let mut again = nes.clone();
                // Both from where the wave goes up.
                let from_up = |runs: Vec<(u8, usize)>| {
                    let up = runs.iter().position(|run| run.0 > 0).unwrap();
                    runs[up..].to_vec()
                };
                let console = from_up(runs(&levels(&mut nes, PULSE1, 60_000)));
                let chip = from_up(runs(&levels(&mut again, voice, 60_000)));
                let length = console.len().min(chip.len()) - 1;
                assert!(length >= 4, "{length}");
                assert_eq!(chip[..length], console[..length], "{shape}, {period}");
            }
        }
    }
}

/// The console's pulses leave out the highest notes. These don't.
#[test]
fn very_high_notes_are_not_cut_off() {
    for period in 0..8 {
        let mut nes = playing(&[(0x5015, 1), (0x5000, 0xBF), (0x5002, period), (0x5003, 0)]);
        let runs = runs(&levels(&mut nes, PULSE3, 1_000));
        let half = 4 * 2 * (usize::from(period) + 1);
        assert!(runs.iter().all(|&(_, cycles)| cycles == half), "{runs:?}");
        let note = chip(&nes).note(0).unwrap();
        let expected = CYCLES_PER_SECOND as f32 / (16.0 * (f32::from(period) + 1.0));
        assert_eq!(note.hertz, Some(expected));
    }
}

#[test]
fn nothing_makes_them_slide() {
    let orders = [(0x5015, 1), (0x5000, 0xBF), (0x5002, 0), (0x5003, 1)];
    let mut nes = playing(&orders);
    for how in [0x81, 0x89, 0xFF] {
        nes.bus_write(0x5001, how);
        nes.run_cycles(10 * BEAT as u64);
        assert_eq!(chip(&nes).voices[0].period(), 0x100);
        assert!(chip(&nes).note(0).unwrap().slides_to.is_none());
    }
    assert_eq!(nes.register_at(0x5001), None::<Register>);
}

/// Each length there is, in beats of the chip's own clock. That is twice as fast as the console's.
#[test]
fn a_note_lasts_half_as_long_as_the_consoles() {
    for number in 0..32_u8 {
        let mut nes = playing(&[(0x4015, 1), (0x5015, 1), (0x4000, 0x1F), (0x5000, 0x1F)]);
        for base in [0x4000, 0x5000] {
            nes.bus_write(base + 2, 50);
            nes.bus_write(base + 3, number << 3);
        }
        nes.run_cycles(2);
        // The console's has the same number, and counts halves of a picture.
        let beats = usize::from(nes.apu.voices[0].length);
        assert_eq!(usize::from(chip(&nes).voices[0].length), beats);
        let mut lasted = 0;
        while nes.bus_read(0x5015) & 1 != 0 {
            nes.tick();
            lasted += 1;
        }
        let range = (beats - 1) * BEAT..=beats * BEAT;
        assert!(range.contains(&lasted), "{number}: {lasted}");
        assert_eq!(chip(&nes).note(0), Err(Silence::Over));
    }
}

#[test]
fn a_held_note_goes_on() {
    let mut nes = playing(&[(0x5015, 2), (0x5004, 0xBF), (0x5006, 50), (0x5007, 0x18)]);
    nes.run_cycles(300 * BEAT as u64);
    let note = chip(&nes).note(1).unwrap();
    assert!(note.holds && note.volume == 15);
    // Letting go lets it end.
    nes.bus_write(0x5004, 0x9F);
    nes.run_cycles(3 * BEAT as u64);
    assert_eq!(chip(&nes).note(1), Err(Silence::Over));
}

/// From 15 down to 0, with a step every so many beats, once or over and over.
#[test]
fn a_note_fades_by_its_own_clock() {
    for wait in [0_u8, 3] {
        for (again, control) in [(false, 0x80), (true, 0xA0)] {
            let mut nes = playing(&[
                (0x5015, 1),
                (0x5000, control | wait),
                (0x5002, 20),
                (0x5003, 0x08), // The longest note
            ]);
            // The start of a beat.
            while chip(&nes).beat_cycle != 0 || chip(&nes).voices[0].fade.restarts {
                nes.tick();
            }
            for step in 0..40 {
                let volume = chip(&nes).voices[0].volume();
                let expected = match again {
                    true => 15 - step % 16,
                    false => 15_u8.saturating_sub(step),
                };
                assert_eq!(volume, expected, "step {step}, wait {wait}");
                nes.run_cycles(BEAT as u64 * (u64::from(wait) + 1));
            }
        }
    }
}

/// The console can start its own clock over. The chip doesn't hear that.
#[test]
fn the_consoles_clock_has_nothing_to_do_with_it() {
    let mut nes = playing(&[]);
    let before = chip(&nes).clone();
    nes.bus_write(0x4017, 0xC0);
    nes.bus_write(0x4015, 0x0F);
    assert_eq!(*chip(&nes), before);
}

#[test]
fn switching_a_pulse_off_ends_its_note() {
    let mut nes = playing(&[(0x5015, 3)]);
    assert_eq!(chip(&nes).note(0), Err(Silence::Over));
    for base in [0x5000, 0x5004] {
        nes.bus_write(base, 0xBF);
        nes.bus_write(base + 2, 50);
        nes.bus_write(base + 3, 0);
    }
    assert_eq!(nes.peek(0x5015), 3);
    nes.bus_write(0x5015, 2);
    assert_eq!(nes.peek(0x5015), 2);
    assert_eq!(chip(&nes).note(0), Err(Silence::Off));
    assert!(levels(&mut nes, PULSE3, 2_000).iter().all(|&it| it == 0));
    // A note can't begin while it is off, and doesn't come back when it is on.
    nes.bus_write(0x5003, 0);
    nes.bus_write(0x5015, 3);
    assert_eq!(nes.peek(0x5015), 2);
    // It starts from the beginning of its wave.
    nes.bus_write(0x5007, 0);
    assert_eq!(chip(&nes).voices[1].step, 0);
}

#[test]
fn it_tells_why_nothing_is_heard() {
    let mut nes = playing(&[(0x5015, 1), (0x5000, 0xB0), (0x5003, 0)]);
    assert_eq!(chip(&nes).note(0), Err(Silence::Quiet));
    nes.bus_write(0x5000, 0x80);
    assert_eq!(chip(&nes).note(0), Err(Silence::Starting));
}

#[test]
fn a_program_can_play_a_recording_by_hand() {
    let mut nes = playing(&[(0x5011, 200)]);
    assert_eq!(nes.levels()[RECORDING], 200);
    nes.bus_write(0x5011, 1);
    assert_eq!(nes.levels()[RECORDING], 1);
    // A 0 is not a level. It marks the end.
    nes.bus_write(0x5011, 0);
    assert_eq!(nes.levels()[RECORDING], 1);
    assert!(!nes.cartridge.interrupting(), "it may not yet");
    assert_eq!(nes.peek(0x5010), 0);
    nes.bus_write(0x5010, 0x80);
    assert!(nes.cartridge.interrupting());
    // Looking doesn't clear it, and reading does.
    assert_eq!((nes.peek(0x5010), nes.peek(0x5010)), (0x80, 0x80));
    assert_eq!(nes.bus_read(0x5010), 0x80);
    assert_eq!(nes.bus_read(0x5010), 0);
    assert!(!nes.cartridge.interrupting());
    // So does the next level.
    nes.bus_write(0x5011, 0);
    nes.bus_write(0x5011, 7);
    assert!(!nes.cartridge.interrupting());
}

#[test]
fn it_can_take_a_recording_from_what_the_program_reads() {
    let mut nes = playing(&[(0x5010, 0x81), (0x5011, 9)]);
    assert_eq!(nes.levels()[RECORDING], 0, "it only listens now");
    for (address, level) in [(0x8005, 5), (0x9FFF, 0xFF), (0xBF42, 0x42), (0xE022, 0x42)] {
        nes.bus_read(address);
        assert_eq!(nes.levels()[RECORDING], level, "{address:04X}");
        assert!(!nes.cartridge.interrupting());
    }
    nes.peek(0x8005);
    assert_eq!(nes.levels()[RECORDING], 0x42, "looking isn't reading");
    nes.bus_read(0x8100);
    assert!(nes.cartridge.interrupting());
    assert_eq!(nes.levels()[RECORDING], 0x42);
    // Its program is told, once.
    nes.cpu.flags.interrupt_disable = false;
    nes.run_cycles(200);
    assert_eq!(nes.peek(0x10), 1);
    assert!(!nes.cartridge.interrupting());
    nes.bus_write(0x5010, 0);
    nes.bus_read(0x8005);
    assert_eq!(nes.levels()[RECORDING], 0x42, "it has stopped listening");
}

/// Where nothing answers, the processor reads what was last on the wires, and so does the chip.
#[test]
fn it_hears_what_the_processor_reads_where_nothing_answers() {
    let mut nes = playing(&[(0x5010, 0x81), (0x5114, 0x00)]);
    nes.cartridge.prg_ram.clear();
    nes.bus_write(0x00, 0x80);
    assert_eq!(nes.bus_read(0x8000), 0x80);
    assert_eq!(nes.levels()[RECORDING], 0x80);
    assert!(!nes.cartridge.interrupting());
}

/// As on the console's own voices, a poke changes the pitch or the shape, and the note goes on.
#[test]
fn a_poke_does_not_start_or_stop_a_note() {
    let orders = [(0x5015, 3), (0x5004, 0x8F), (0x5006, 200), (0x5007, 0x08)];
    let mut nes = playing(&orders);
    nes.run_cycles(20 * BEAT as u64 + 1_000);
    let before = chip(&nes).voices[1].clone();
    assert!(before.length > 0 && before.length < 254 && before.step > 0);
    nes.poke(0x5007, 0x19);
    nes.poke(0x5015, 0);
    let mut expected = before;
    expected.registers[3] = 0x19;
    assert_eq!(chip(&nes).voices[1], expected);
    assert_eq!(chip(&nes).voices[1].period(), 0x1C8);
    nes.bus_write(0x5007, 0x19);
    assert_eq!(chip(&nes).voices[1].step, 0, "the processor does start one");
}

/// The two kinds of pulse pull the speaker opposite ways, as far as each other.
#[test]
fn it_is_as_loud_as_the_console() {
    let only = |voice: usize, level: u8| {
        let mut levels = [0; 8];
        levels[voice] = level;
        mix(levels)
    };
    for level in 0..=15 {
        assert_eq!(only(PULSE3, level), -only(PULSE1, level));
        assert_eq!(only(PULSE4, level), -only(PULSE1, level));
    }
    for level in 0..=127 {
        assert_eq!(only(RECORDING, level), -only(4, level));
    }
    // It has one more bit.
    assert!(only(RECORDING, 255) < only(RECORDING, 127) * 14 / 10);
    let both = mix([15, 15, 0, 0, 0, 15, 15, 0]);
    assert_eq!(both, 0);
    let loudest = [
        mix([0, 0, 0, 0, 0, 15, 15, 255]),
        mix([15, 15, 15, 15, 127, 0, 0, 0]),
    ];
    assert!(loudest.iter().all(|&it| (-32_768..=32_767).contains(&it)));
}

#[test]
fn its_voices_come_after_the_consoles() {
    let nes = playing(&[]);
    let voices = nes.voices().iter().map(|voice| (voice.name, voice.highest));
    let expected = [
        ("Pulse 1", 15),
        ("Pulse 2", 15),
        ("Triangle", 15),
        ("Noise", 15),
        ("Recording", 127),
        ("Pulse 3", 15),
        ("Pulse 4", 15),
        ("Recording 2", 255),
    ];
    assert_eq!(voices.collect::<Vec<_>>(), expected);
    let other = running(&[0x4C, 0x00, 0x80]);
    assert_eq!(other.voices().len(), 5);
    assert_eq!(other.levels()[5..], [0; 3]);
}

#[test]
fn it_can_be_heard_and_muted() {
    let swing = |muted: bool| {
        let mut nes = playing(&[(0x5015, 1), (0x5000, 0xBF), (0x5002, 253), (0x5003, 0)]);
        nes.sound.enabled = true;
        nes.sound.muted[PULSE3] = muted;
        nes.run_cycles(CYCLES_PER_SECOND / 10);
        let loudest = nes.sound.samples.iter().map(|it| it.unsigned_abs()).max();
        loudest.unwrap()
    };
    assert!(swing(false) > 1_000);
    assert_eq!(swing(true), 0);
}

/// What an app draws for a wave is what then plays.
#[test]
fn it_says_what_will_play() {
    let orders = [(0x5015, 1), (0x5000, 0x82), (0x5002, 30), (0x5003, 0x08)];
    let mut nes = playing(&orders);
    nes.bus_write(0x5011, 99);
    let ahead = nes.levels_ahead(7, 5_000);
    for (number, expected) in ahead.into_iter().enumerate() {
        assert_eq!(nes.levels(), expected, "{number}");
        nes.run_cycles(7);
    }
}

#[test]
fn it_lists_what_the_chip_was_told() {
    let nes = playing(&[
        (0x4000, 1),
        (0x5000, 2),
        (0x5011, 3),
        (0x5015, 1),
        (0x5100, 3),
    ]);
    let writes = nes.apu.writes.iter().map(|it| (it.address, it.value));
    let expected = [(0x4000, 1), (0x5000, 2), (0x5011, 3), (0x5015, 1)];
    assert_eq!(writes.collect::<Vec<_>>(), expected);
    let mut other = running(&[0x4C, 0x00, 0x80]);
    other.bus_write(0x5000, 2);
    assert!(other.apu.writes.is_empty());
}

/// What a debugger needs, to say what reading changes.
#[test]
fn it_says_which_reads_end_the_waiting() {
    let mut nes = playing(&[]);
    for (listens, read, expected) in [
        (0, 0x5010, true),
        (0, 0x8000, false),
        (1, 0x5010, true),
        (1, 0x8000, true),
        (1, 0xBFFF, true),
        (1, 0xC000, false),
        (1, 0x7FFF, false),
    ] {
        nes.bus_write(0x5010, listens);
        let changes = nes.read_changes(read, 0x5010);
        assert_eq!(changes, expected, "{read:04X}, {listens}");
    }
}

#[test]
fn it_says_what_its_registers_hold() {
    let mut nes = playing(&[(0x5015, 0xFF), (0x5010, 0xFF), (0x5003, 8)]);
    let register = |nes: &Nes, address| {
        let it: Register = nes.register_at(address).unwrap();
        (it.stored, it.reads, it.answers)
    };
    assert_eq!(register(&nes, 0x5010), (Some(0x81), Some(0), 0x81));
    assert_eq!(register(&nes, 0x5015), (Some(3), Some(1), 3));
    for address in [0x5000, 0x5002, 0x5003, 0x5004, 0x5006, 0x5007] {
        for value in [0xA5, 0x5A] {
            nes.bus_write(address, value);
            assert_eq!(
                register(&nes, address),
                (Some(value), None, 0),
                "{address:04X}"
            );
        }
    }
}

#[test]
fn the_reset_button_stops_a_recording() {
    let mut nes = playing(&[(0x5010, 0x81), (0x5015, 3)]);
    nes.bus_read(0x8000);
    assert!(nes.cartridge.interrupting());
    nes.reset();
    let chip = chip(&nes);
    assert!(!chip.listens && !chip.end_interrupts && !chip.ended);
}
