//! What the screen shows. The BIOS and the card's memory are compared with DOSBox in `tools.rs`.
//!
//! The pictures in `tests/pictures` are our own: DOSBox can't save one without a real screen.
//! After changing what the card draws on purpose, `UPDATE_PICTURES=1 cargo test -p emu6502-pc
//! --test screen` takes new ones. Look at them before keeping them.

mod common;

use std::fs::File;
use std::io::BufReader;

use common::{at, pc_with};
use emu6502_pc::{
    Address, Breakpoint, Debugger, Event, History, Key, Pause, Pc, Picture, Stop, When,
};

/// A PC that asks the BIOS for things and does nothing else.
fn pc() -> Pc {
    let mut pc = pc_with(&[0xCD, 0x10, 0xEB, 0xFC], "");
    pc.interrupts.masked = 0xFF;
    pc
}

/// Ask the BIOS for something with AX, BX, CX and DX.
fn ask(pc: &mut Pc, [ax, bx, cx, dx]: [u16; 4]) {
    pc.cpu.jump_to(0x742, 0x100);
    pc.cpu.set_ax(ax);
    pc.cpu.set_bx(bx);
    pc.cpu.set_cx(cx);
    pc.cpu.set_dx(dx);
    pc.tick();
    match pc.tick() {
        Event::Answered(..) => {}
        event => panic!("{ax:04X}: {event:?}"),
    }
}

fn pc_in(mode: u16) -> Pc {
    let mut pc = pc();
    ask(&mut pc, [mode, 0, 0, 0]);
    pc
}

const YELLOW: [u8; 3] = [255, 255, 85];
const BLUE: [u8; 3] = [0, 0, 170];
const RED: [u8; 3] = [170, 0, 0];
const BLACK: [u8; 3] = [0; 3];

/// The picture while nothing that blinks is hidden, and without a cursor.
fn seen(pc: &Pc) -> Picture {
    pc.video.picture(8)
}

#[test]
fn text_written_straight_to_memory() {
    let mut pc = pc();
    pc.bus_write_word(0xB_8000, 0x1E41);
    let picture = seen(&pc);
    assert_eq!((picture.width, picture.height), (720, 400));
    // The shape of an A, as the font has it.
    let font = Address {
        segment: 0xF000,
        offset: 0x2000 + b'A' as u16 * 16,
    };
    for line in 0..16 {
        let shape = pc.peek(font.plus(line).linear());
        for bit in 0..8 {
            let expected = if shape << bit & 0x80 != 0 {
                YELLOW
            } else {
                BLUE
            };
            assert_eq!(picture.color(bit, line as usize), expected);
        }
        assert_eq!(picture.color(8, line as usize), BLUE);
        assert_eq!(picture.color(9, line as usize), BLACK);
    }
    assert!(pc.video.text().unwrap()[0].starts_with("A  "));
    assert_eq!(pc.video.text().unwrap().len(), 25);
}

#[test]
fn each_character_has_a_shape() {
    let pc = pc();
    for (start, lines) in [(0x2000, 16), (0x3000, 14), (0x4000, 8)] {
        let shape = |letter: u32| {
            let from = 0xF_0000 + start + letter * lines;
            (from..from + lines)
                .map(|at| pc.peek(at))
                .collect::<Vec<_>>()
        };
        let mut all = Vec::new();
        for letter in 0..=255 {
            let is_blank = matches!(letter, 0 | 0x20 | 0xFF);
            assert_eq!(
                shape(letter).iter().all(|line| *line == 0),
                is_blank,
                "{letter:02X}"
            );
            if !is_blank {
                all.push(shape(letter));
            }
        }
        all.sort();
        all.dedup();
        // A few look the same as another in so few dots.
        assert!(all.len() > 245, "{lines} lines: {}", all.len());
    }
    // The smallest is also where it always was.
    for at in 0..0x400 {
        assert_eq!(pc.peek(0xF_FA6E + at), pc.peek(0xF_4000 + at));
    }
}

#[test]
fn a_dot_of_256_colors() {
    let mut pc = pc_in(0x13);
    pc.bus_write(0xA_0000, 4);
    let picture = pc.picture();
    assert_eq!((picture.width, picture.height), (320, 200));
    assert_eq!(picture.color(0, 0), RED);
    assert_eq!(picture.color(1, 0), BLACK);
    pc.bus_write_word(0xA_0000 + 320 * 199 + 318, 0x0104);
    let picture = pc.picture();
    assert_eq!(
        [picture.color(318, 199), picture.color(319, 199)],
        [RED, BLUE]
    );
}

/// The dots of a picture that aren't black.
fn dots(picture: &Picture) -> Vec<(usize, usize)> {
    let all = (0..picture.height).flat_map(|y| (0..picture.width).map(move |x| (x, y)));
    all.filter(|&(x, y)| picture.color(x, y) != BLACK).collect()
}

fn set(pc: &mut Pc, port: u16, index: u8, value: u8) {
    pc.output(port, index);
    pc.output(port + 1, value);
}

/// 256 colors with the planes apart.
fn mode_x() -> Pc {
    let mut pc = pc_in(0x13);
    set(&mut pc, 0x3C4, 4, 6);
    set(&mut pc, 0x3D4, 0x14, 0);
    set(&mut pc, 0x3D4, 0x17, 0xE3);
    pc
}

#[test]
fn planes_apart() {
    let mut pc = mode_x();
    set(&mut pc, 0x3C4, 2, 0b0100);
    pc.bus_write_word(0xA_0000, 0x0404);
    assert_eq!(dots(&pc.picture()), [(2, 0), (6, 0)]);
    // 240 lines, as many games had it.
    set(&mut pc, 0x3D4, 0x11, 0x2C);
    for (index, value) in [
        (6, 0x0D),
        (7, 0x3E),
        (0x10, 0xEA),
        (0x11, 0xAC),
        (0x12, 0xDF),
        (0x15, 0xE7),
        (0x16, 6),
    ] {
        set(&mut pc, 0x3D4, index, value);
    }
    let picture = pc.picture();
    assert_eq!((picture.width, picture.height), (320, 240));
    // The first eight registers are locked again.
    set(&mut pc, 0x3D4, 6, 0);
    assert_eq!(pc.video.controller[6], 0x0D);
}

#[test]
fn the_picture_moves() {
    let mut pc = mode_x();
    set(&mut pc, 0x3C4, 2, 0b0001);
    pc.bus_write(0xA_4000 + 80, 4);
    assert_eq!(dots(&pc.picture()), []);
    set(&mut pc, 0x3D4, 0x0C, 0x40);
    assert_eq!(dots(&pc.picture()), [(0, 1)]);
    set(&mut pc, 0x3D4, 0x0D, 79);
    assert_eq!(dots(&pc.picture()), [(4, 0)]);
    // By less than a byte.
    pc.input(0x3DA);
    pc.output(0x3C0, 0x33);
    pc.output(0x3C0, 4);
    assert_eq!(dots(&pc.picture()), [(2, 0)]);
    // The lower part shows the start of memory, from line 100 on.
    pc.bus_write(0xA_0001, 1);
    set(&mut pc, 0x3D4, 0x18, 199);
    set(&mut pc, 0x3D4, 0x09, 0x01);
    set(&mut pc, 0x3D4, 0x07, 0x0F);
    assert_eq!(dots(&pc.picture()), [(2, 0), (2, 100)]);
    // Unless the program says that this part stays where it is.
    pc.input(0x3DA);
    pc.output(0x3C0, 0x30);
    pc.output(0x3C0, 0x61);
    assert_eq!(dots(&pc.picture()), [(2, 0), (4, 100)]);
    // A wider row.
    let mut pc = mode_x();
    pc.bus_write(0xA_0000 + 100, 4);
    set(&mut pc, 0x3D4, 0x13, 50);
    assert_eq!(dots(&pc.picture()), [(0, 1), (1, 1), (2, 1), (3, 1)]);
}

#[test]
fn a_color_changes_everywhere() {
    let mut pc = pc_in(0x13);
    for at in 0..320 * 200 {
        pc.bus_write(0xA_0000 + at, 4);
    }
    pc.output(0x3C8, 4);
    for part in [63, 63, 21] {
        pc.output(0x3C9, part);
    }
    let picture = pc.picture();
    assert!(picture.dots.iter().all(|&dot| dot == 4));
    assert_eq!(picture.color(100, 100), YELLOW);
    // And with 16 colors, which go through another table first.
    let mut pc = pc_in(0x0D);
    ask(&mut pc, [0x0C02, 0, 5, 6]);
    pc.input(0x3DA);
    pc.output(0x3C0, 2);
    pc.output(0x3C0, 4);
    pc.output(0x3C0, 0x20);
    assert_eq!(pc.picture().color(5, 6), RED);
}

#[test]
fn registers_that_do_nothing_are_noted() {
    let mut pc = pc_in(0x13);
    assert!(pc.video.ignored.is_empty());
    set(&mut pc, 0x3D4, 3, 0);
    set(&mut pc, 0x3D4, 0x0C, 1);
    let ignored = pc.video.ignored.iter().map(|it| (it.port, it.index));
    // The first eight are locked, so this didn't even arrive.
    assert_eq!(ignored.collect::<Vec<_>>(), []);
    set(&mut pc, 0x3D4, 0x11, 0);
    set(&mut pc, 0x3D4, 3, 0);
    let ignored = pc.video.ignored.iter().map(|it| (it.port, it.index));
    assert_eq!(ignored.collect::<Vec<_>>(), [(0x3D5, 3)]);
    assert_eq!(pc.video.controller[3], 0);
}

#[test]
fn a_mode_that_isnt_there() {
    // MOV AX,006A; INT 10
    let mut pc = pc_with(&[0xB8, 0x6A, 0x00, 0xCD, 0x10], "");
    pc.run(10);
    let stop = pc.stopped.unwrap();
    assert_eq!(
        stop,
        Stop::NoMode {
            mode: 0x6A,
            at: at(0x103)
        }
    );
    assert!(
        stop.to_string().contains("screen mode 6A at 0742:0103"),
        "{stop}"
    );
}

#[test]
fn the_gap_between_pictures() {
    // Count how often bit 3 of port 3DA comes, in BX.
    let program = [
        0xBA, 0xDA, 0x03, // MOV DX,03DA
        0xEC, 0xA8, 0x08, 0x74, 0xFB, // IN AL,DX; TEST AL,8; JZ
        0x43, // INC BX
        0xEC, 0xA8, 0x08, 0x75, 0xFB, // IN AL,DX; TEST AL,8; JNZ
        0xEB, 0xF3, // JMP to the first IN
    ];
    for (mode, expected) in [(0x13, 70), (3, 70), (0x12, 60), (0x10, 70)] {
        let mut pc = pc_with(&program, "");
        assert!(pc.show_mode(mode));
        pc.cpu.set_bx(0);
        pc.run(pc.ticks_per_second);
        let count = pc.cpu.bx() as i32;
        assert!((count - expected).abs() <= 1, "mode {mode:02X}: {count}");
    }
}

#[test]
fn looking_changes_nothing() {
    let mut pc = pc_in(0x0D);
    set(&mut pc, 0x3CE, 4, 1);
    pc.bus_write(0xA_0000, 0x55);
    pc.bus_read(0xA_0000);
    let before = pc.clone();
    pc.picture();
    pc.video.text();
    pc.peek(0xA_1234);
    pc.video.peek(0xA_0100);
    assert!(pc == before);
}

/// Something in each corner of what a mode can do.
fn drawn(mode: u16) -> Pc {
    let mut pc = pc_in(mode);
    let (columns, rows) = (pc.peek_word(0x44A), pc.peek(0x484) as u16 + 1);
    let is_text = mode < 4;
    let write = |pc: &mut Pc, row: u16, column: u16, text: &str, color: u16| {
        for (index, letter) in text.bytes().enumerate() {
            ask(pc, [0x0200, 0, 0, (row << 8) | (column + index as u16)]);
            ask(pc, [0x0900 | letter as u16, color, 1, 0]);
        }
    };
    write(
        &mut pc,
        1,
        2,
        "The quick brown fox jumps",
        if is_text { 0x1E } else { 1 },
    );
    write(
        &mut pc,
        2,
        2,
        "over the lazy dog. 0123456789",
        if is_text { 0x4F } else { 2 },
    );
    write(&mut pc, rows - 1, columns - 6, "corner", 3);
    // All characters.
    for letter in 0..256_u16 {
        ask(
            &mut pc,
            [0x0200, 0, 0, ((4 + letter / 32) << 8) | (4 + letter % 32)],
        );
        let color = if is_text { letter } else { 1 + letter % 15 };
        ask(&mut pc, [0x0900 | letter, color, 1, 0]);
    }
    if !is_text {
        // Below the characters.
        let top = 12 * pc.peek_word(0x485) + 6;
        let (width, colors) = (columns * 8, if mode == 0x13 { 256 } else { 16 });
        for x in 0..width {
            for y in 0..16 {
                let color = x as u32 * colors / width as u32;
                ask(&mut pc, [0x0C00 | color as u16, 0, x, top + y]);
            }
            // A slope over the whole width.
            ask(&mut pc, [0x0C01, 0, x, top + 20 + x * 40 / width]);
        }
    }
    pc
}

#[test]
fn every_mode_looks_the_same() {
    let update = std::env::var_os("UPDATE_PICTURES").is_some();
    for mode in [1, 3, 4, 6, 0x0D, 0x0E, 0x10, 0x11, 0x12, 0x13] {
        let picture = seen(&drawn(mode));
        let colors: Vec<u8> = (0..picture.height)
            .flat_map(|y| (0..picture.width).map(move |x| (x, y)))
            .flat_map(|(x, y)| picture.color(x, y))
            .collect();
        let (width, height) = (picture.width as u32, picture.height as u32);
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/pictures");
        let path = format!("{folder}/mode-{mode:02X}.png");
        if update {
            let mut encoder = png::Encoder::new(File::create(&path).unwrap(), width, height);
            encoder.set_color(png::ColorType::Rgb);
            let mut writer = encoder.write_header().unwrap();
            writer.write_image_data(&colors).unwrap();
        }
        let decoder = png::Decoder::new(BufReader::new(File::open(path).unwrap()));
        let mut reader = decoder.read_info().unwrap();
        assert_eq!((reader.info().width, reader.info().height), (width, height));
        let mut before = vec![0; reader.output_buffer_size().unwrap()];
        reader.next_frame(&mut before).unwrap();
        let pairs = before.chunks(3).zip(colors.chunks(3));
        let different = pairs.filter(|(before, now)| before != now).count();
        assert_eq!(different, 0, "dots differ from mode-{mode:02X}.png");
    }
}

#[test]
fn modes_for_other_monitors_look_like_their_twins() {
    for (mode, twin) in [(0, 1), (2, 3), (5, 4)] {
        assert!(seen(&drawn(mode)) == seen(&drawn(twin)), "{mode}");
    }
}

#[test]
fn what_blinks() {
    let mut pc = pc();
    pc.bus_write_word(0xB_8000 + 20, 0x9FDB);
    let at_once = |pictures| pc.video.picture(pictures);
    // The color takes turns with its background, and the cursor comes and goes twice as fast.
    let block = |pictures| at_once(pictures).color(92, 3) == [255; 3];
    assert_eq!([0, 16, 32].map(block), [true, false, true]);
    let cursor = |pictures| at_once(pictures).color(0, 14) != BLACK;
    assert_eq!([0, 8, 16].map(cursor), [true, false, true]);
}

#[test]
fn going_back_brings_the_picture_back() {
    // MOV AX,0013; INT 10; MOV AX,A000; MOV ES,AX; XOR DI,DI; again: MOV AL,4; STOSB; HLT; JMP
    let program = [
        0xB8, 0x13, 0x00, 0xCD, 0x10, 0xB8, 0x00, 0xA0, 0x8E, 0xC0, 0x31, 0xFF, 0xB0, 0x04, 0xAA,
        0xF4, 0xEB, 0xFA,
    ];
    let mut pc = pc_with(&program, "");
    let (mut debugger, mut history) = (Debugger::default(), History::default());
    let mut moments = Vec::new();
    while moments.len() < 60 {
        debugger.goal = Some(emu6502_pc::Goal::Instruction);
        let (_, pause) = history.run(&mut debugger, &mut pc, 20_000_000);
        assert_eq!(pause, Pause::Arrived);
        moments.push(pc.clone());
    }
    let start = moments[0].clone();
    // To before the mode, and to moments between timer interrupts.
    for index in [58, 41, 17, 5, 0] {
        let back = pc.steps - moments[index].steps;
        assert_eq!(history.back(&mut debugger, &mut pc, back), back);
        assert!(pc == moments[index], "{index}");
        assert!(pc.picture() == moments[index].picture());
    }
    assert!(pc == start);
    // Keys come again too, if the history hears of them.
    while pc.steps < moments[17].steps {
        debugger.goal = Some(emu6502_pc::Goal::Instruction);
        history.run(&mut debugger, &mut pc, 20_000_000);
    }
    pc.press(Key::A);
    history.changed();
    debugger.add(Breakpoint::new(at(0x110).linear(), When::Run));
    for _ in 0..3 {
        history.run(&mut debugger, &mut pc, 20_000_000);
    }
    let later = pc.clone();
    assert_eq!(pc.peek_word(0x41E), 0x1E61);
    for _ in 0..3 {
        history.run(&mut debugger, &mut pc, 20_000_000);
    }
    let back = pc.steps - later.steps;
    history.back(&mut debugger, &mut pc, back);
    assert!(pc == later);
    // And to before the key, when nobody had pressed it yet.
    let back = pc.steps - moments[5].steps;
    assert_eq!(history.back(&mut debugger, &mut pc, back), back);
    assert!(pc == moments[5]);
    assert_ne!(pc.keyboard, later.keyboard);
}

#[test]
fn a_picture_has_its_size_before_it_is_drawn() {
    for mode in [0, 1, 2, 3, 4, 5, 6, 0xD, 0xE, 0x10, 0x11, 0x12, 0x13] {
        let pc = pc_in(mode);
        let picture = pc.picture();
        let size = (picture.width, picture.height);
        assert_eq!(pc.video.size(), size, "{mode:02X}");
    }
}

#[test]
fn a_picture_begins_70_times_a_second() {
    let pc = pc_in(0x13);
    let rate = pc.ticks_per_second;
    let (mut now, mut count) = (0, 0);
    while now < 10 * rate {
        let next = pc.video.next_picture(now, rate);
        // The very tick at which it begins.
        let pictures = pc.video.pictures(now, rate);
        assert_eq!(pc.video.pictures(next - 1, rate), pictures);
        assert_eq!(pc.video.pictures(next, rate), pictures + 1);
        (now, count) = (next, count + 1);
    }
    assert!((700..=702).contains(&count), "{count}");
    // On a PC so slow that several begin in one tick, time still moves on.
    assert!(pc.video.next_picture(5, 1) > 5);
}
