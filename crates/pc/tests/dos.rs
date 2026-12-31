//! What DOS does for a program, one request at a time.

mod common;

use common::{ask, asking, at, get, name, pc_with, put};
use emu6502_pc::{Address, DateTime, DosError, Event, Pc, Request, Stop};

fn printed(pc: &Pc) -> String {
    emu6502_pc::text::from_dos(&pc.printed.to_vec())
}

#[test]
fn a_program_prints() {
    let mut pc = asking();
    put(&mut pc, 0x200, b"Hello$never");
    ask(&mut pc, 0x0900).unwrap();
    pc.cpu.set_dl(b'!');
    ask(&mut pc, 0x0200).unwrap();
    pc.cpu.set_dl(0x82);
    ask(&mut pc, 0x0600).unwrap();
    assert_eq!(printed(&pc), "Hello!é");
}

#[test]
fn a_program_waits_for_keys() {
    let mut pc = asking();
    pc.cpu.set_ax(0x0100);
    pc.tick();
    let request = Request {
        interrupt: 0x21,
        number: 1,
    };
    let before = pc.clone();
    assert_eq!(pc.tick(), Event::Waiting(request));
    assert_eq!(pc.run(1_000), Some(Event::Waiting(request)));
    assert!(pc == before);

    pc.type_text(b"ab");
    assert_eq!(pc.tick(), Event::Answered(request, Ok(())));
    assert_eq!(pc.cpu.al(), b'a');
    pc.tick();
    ask(&mut pc, 0x0800).unwrap();
    assert_eq!(pc.cpu.al(), b'b');
    // Only the first is printed.
    assert_eq!(printed(&pc), "a");

    // With none left, asking whether there is one doesn't wait.
    pc.cpu.set_dl(0xFF);
    ask(&mut pc, 0x0600).unwrap();
    assert!(pc.cpu.flags.zero());
    ask(&mut pc, 0x0B00).unwrap();
    assert_eq!(pc.cpu.al(), 0);
    pc.type_text(b"c");
    ask(&mut pc, 0x0B00).unwrap();
    assert_eq!(pc.cpu.al(), 0xFF);
    ask(&mut pc, 0x0600).unwrap();
    assert!(!pc.cpu.flags.zero());
    assert_eq!(pc.cpu.al(), b'c');
}

#[test]
fn a_line_can_be_corrected_and_has_a_limit() {
    let mut pc = asking();
    put(&mut pc, 0x200, &[6]);
    pc.type_text(b"abx\x08cdefg\rnext");
    ask(&mut pc, 0x0A00).unwrap();
    assert_eq!(get(&pc, 0x200, 8), b"\x06\x05abcde\r");
    assert_eq!(printed(&pc), "abx\u{8} \u{8}cde\u{7}\u{7}\r");
    assert_eq!(pc.typed, b"next");
}

#[test]
fn typed_lines_are_read_like_a_file() {
    let mut pc = asking();
    put(&mut pc, 0x200, &[0; 8]);
    pc.cpu.set_bx(0);
    pc.cpu.set_cx(4);
    pc.type_text(b"abcd\r\x1A\r");
    ask(&mut pc, 0x3F00).unwrap();
    assert_eq!((pc.cpu.ax(), get(&pc, 0x200, 4)), (4, b"abcd".to_vec()));
    ask(&mut pc, 0x3F00).unwrap();
    assert_eq!((pc.cpu.ax(), get(&pc, 0x200, 2)), (2, b"\r\n".to_vec()));
    // Ctrl+Z says that there is no more.
    ask(&mut pc, 0x3F00).unwrap();
    assert_eq!(pc.cpu.ax(), 0);
}

#[test]
fn a_file_can_stand_in_for_the_keyboard() {
    let mut pc = asking();
    pc.redirect_input(b"one\r\ntwo");
    put(&mut pc, 0x200, &[80]);
    ask(&mut pc, 0x0A00).unwrap();
    assert_eq!(get(&pc, 0x201, 5), b"\x03one\r");
    pc.cpu.set_bx(0);
    pc.cpu.set_cx(100);
    ask(&mut pc, 0x3F00).unwrap();
    assert_eq!(get(&pc, 0x200, pc.cpu.ax()), b"\ntwo");
    ask(&mut pc, 0x3F00).unwrap();
    assert_eq!(pc.cpu.ax(), 0);
    // A key can't come any more.
    pc.cpu.set_ax(0x0100);
    assert_eq!(pc.run(10), Some(Event::Stopped(Stop::NoMoreInput)));
}

#[test]
fn a_program_waits_for_a_promised_file_once_it_looks() {
    let read_all = |pc: &mut Pc| {
        pc.cpu.set_bx(0);
        pc.cpu.set_cx(100);
        put(pc, 0x200, &[0; 8]);
        ask(pc, 0x3F00).unwrap();
        get(pc, 0x200, pc.cpu.ax())
    };
    // Whether there is a key, a key, a line, a read, whether a read would work, and the end.
    for request in [0x0B00, 0x06FF, 0x0800, 0x0A00, 0x3F00, 0x4406, 0x4202] {
        let mut pc = asking();
        pc.expect_input();
        // What kind of thing it is doesn't depend on what is in it.
        pc.cpu.set_bx(0);
        ask(&mut pc, 0x4400).unwrap();
        assert_eq!(pc.cpu.dx() & 0x80, 0);
        // So is a second handle for it.
        ask(&mut pc, 0x4500).unwrap();

        pc.cpu.set_ax(request);
        put(&mut pc, 0x2FF, &[80]);
        assert!(matches!(pc.run(10), Some(Event::Waiting(_))));
        pc.redirect_input(b"one");
        assert_eq!(pc.run(1), None);
        assert_eq!(pc.stopped, None);
    }
    let mut pc = asking();
    pc.expect_input();
    pc.redirect_input(b"one");
    assert_eq!(read_all(&mut pc), b"one");
}

#[test]
fn a_file_is_written_and_read_back() {
    let mut pc = asking();
    put(&mut pc, 0x200, b"c:\\out.txt\0");
    pc.cpu.set_cx(0);
    ask(&mut pc, 0x3C00).unwrap();
    assert_eq!(pc.cpu.ax(), 5);
    pc.cpu.set_bx(5);
    put(&mut pc, 0x300, b"0123456789");
    pc.cpu.set_cx(10);
    ask(&mut pc, 0x4000).unwrap();
    assert_eq!(pc.cpu.ax(), 10);

    // Four from the end.
    pc.cpu.set_cx(0xFFFF);
    pc.cpu.set_dx(0xFFFC);
    ask(&mut pc, 0x4202).unwrap();
    assert_eq!((pc.cpu.dx(), pc.cpu.ax()), (0, 6));
    put(&mut pc, 0x300, &[0; 10]);
    pc.cpu.set_cx(10);
    ask(&mut pc, 0x3F00).unwrap();
    assert_eq!((pc.cpu.ax(), get(&pc, 0x300, 5)), (4, b"6789\0".to_vec()));

    // Writing nothing cuts it off.
    pc.cpu.set_cx(0);
    pc.cpu.set_dx(3);
    ask(&mut pc, 0x4200).unwrap();
    pc.cpu.set_cx(0);
    ask(&mut pc, 0x4000).unwrap();
    ask(&mut pc, 0x3E00).unwrap();
    assert_eq!(ask(&mut pc, 0x3E00), Err(DosError::BadHandle));

    let file = pc.drive.file(name("OUT.TXT")).unwrap();
    assert_eq!(file.contents.to_vec(), b"012");
    assert!(file.is_changed);
}

#[test]
fn a_file_cant_outgrow_the_drive() {
    let mut pc = asking();
    pc.drive.add(name("A.DAT"), b"abc");
    put(&mut pc, 0x200, b"a.dat\0");
    ask(&mut pc, 0x3D02).unwrap();
    pc.cpu.set_bx(pc.cpu.ax());
    // Ten back from the end is in front of the start. DOS takes that for a place far behind it.
    pc.cpu.set_cx(0xFFFF);
    pc.cpu.set_dx(0xFFF6);
    ask(&mut pc, 0x4202).unwrap();
    assert_eq!((pc.cpu.dx(), pc.cpu.ax()), (0xFFFF, 0xFFF9));
    // Writing there, reading there, and making the file that long all do nothing.
    for (request, count) in [(0x4000, 1), (0x3F00, 1), (0x4000, 0)] {
        pc.cpu.set_cx(count);
        ask(&mut pc, request).unwrap();
        assert_eq!(pc.cpu.ax(), 0);
    }
    let file = pc.drive.file(name("A.DAT")).unwrap();
    assert_eq!(file.contents.to_vec(), b"abc");
    assert!(!file.is_changed);
    // It can go on from a good place.
    pc.cpu.set_cx(0);
    pc.cpu.set_dx(3);
    ask(&mut pc, 0x4200).unwrap();
    pc.cpu.set_cx(1);
    ask(&mut pc, 0x4000).unwrap();
    assert_eq!(pc.cpu.ax(), 1);
    assert_eq!(pc.drive.file(name("A.DAT")).unwrap().contents.len(), 4);

    // The same for records.
    let mut block = [0; 37];
    block[1..12].copy_from_slice(b"A       DAT");
    put(&mut pc, 0x200, &block);
    ask(&mut pc, 0x0F00).unwrap();
    put(&mut pc, 0x20E, &[0, 1]);
    for (request, count) in [(0x2800, 1), (0x2700, 1), (0x2800, 0)] {
        put(&mut pc, 0x221, &[0xFF; 4]);
        pc.cpu.set_dx(0x200);
        pc.cpu.set_cx(count);
        ask(&mut pc, request).unwrap();
        assert_eq!((pc.cpu.al(), pc.cpu.cx()), (1, 0));
    }
    assert_eq!(pc.drive.file(name("A.DAT")).unwrap().contents.len(), 4);
}

#[test]
fn a_number_out_of_bounds_stops_the_program() {
    // MOV AX,5; BOUND AX,[0109]; INT 20; from 1 to 4
    let program = [0xB8, 5, 0, 0x62, 0x06, 9, 1, 0xCD, 0x20, 1, 0, 4, 0];
    let mut pc = pc_with(&program, "");
    pc.run(100);
    let stop = Stop::Fault {
        interrupt: 5,
        at: at(0x103),
    };
    assert_eq!(pc.stopped, Some(stop));
    // INT 5 is also how programs print the screen, and nothing is wrong with that.
    let mut pc = pc_with(&[0xCD, 5, 0xCD, 0x20], "");
    pc.run(100);
    assert_eq!(pc.stopped, Some(Stop::Finished { code: 0 }));
    // Nor with a number in bounds right after it.
    let program = [
        0xB8, 4, 0, 0xCD, 5, 0x62, 0x06, 0x0B, 1, 0xCD, 0x20, 1, 0, 4, 0,
    ];
    let mut pc = pc_with(&program, "");
    pc.run(100);
    assert_eq!(pc.stopped, Some(Stop::Finished { code: 0 }));
}

#[test]
fn what_a_program_names_is_safe_to_print() {
    let mut pc = asking();
    put(&mut pc, 0x200, b"a\x1B[2J\0");
    pc.cpu.set_ax(0x3D00);
    pc.tick();
    let what = pc.arrived().unwrap().describe(&pc);
    assert!(what.contains("a←[2J"), "{what}");
}

#[test]
fn files_that_arent_there_or_cant_be_changed() {
    let mut pc = asking();
    pc.drive.add(name("FIXED.TXT"), b"x").is_read_only = true;
    put(&mut pc, 0x200, b"none.txt\0");
    assert_eq!(ask(&mut pc, 0x3D00), Err(DosError::FileNotFound));
    assert_eq!(pc.cpu.ax(), 2);
    ask(&mut pc, 0x5900).unwrap();
    assert_eq!(pc.cpu.ax(), 2);
    put(&mut pc, 0x200, b"SUB\\none.txt\0");
    assert_eq!(ask(&mut pc, 0x3D00), Err(DosError::PathNotFound));
    put(&mut pc, 0x200, b"A:none.txt\0");
    assert_eq!(ask(&mut pc, 0x3D00), Err(DosError::PathNotFound));

    put(&mut pc, 0x200, b"fixed.txt\0");
    assert_eq!(ask(&mut pc, 0x3D02), Err(DosError::AccessDenied));
    assert_eq!(ask(&mut pc, 0x3C00), Err(DosError::AccessDenied));
    assert_eq!(ask(&mut pc, 0x4100), Err(DosError::AccessDenied));
    ask(&mut pc, 0x3D00).unwrap();
    pc.cpu.set_bx(pc.cpu.ax());
    pc.cpu.set_cx(1);
    assert_eq!(ask(&mut pc, 0x4000), Err(DosError::AccessDenied));
}

#[test]
fn a_deleted_file_is_gone_for_the_program() {
    let mut pc = asking();
    pc.drive.add(name("A.TXT"), b"x");
    put(&mut pc, 0x200, b"a.txt\0");
    ask(&mut pc, 0x4100).unwrap();
    assert_eq!(ask(&mut pc, 0x3D00), Err(DosError::FileNotFound));
    assert_eq!(pc.drive.gone().collect::<Vec<_>>(), [name("A.TXT")]);
    // One that the program made itself was never the app's.
    put(&mut pc, 0x200, b"b.txt\0");
    pc.cpu.set_cx(0);
    ask(&mut pc, 0x3C00).unwrap();
    pc.cpu.set_bx(pc.cpu.ax());
    ask(&mut pc, 0x3E00).unwrap();
    ask(&mut pc, 0x4100).unwrap();
    assert_eq!(pc.drive.gone().count(), 1);
}

#[test]
fn a_file_is_renamed() {
    let mut pc = asking();
    pc.drive.add(name("A.TXT"), b"x");
    pc.drive.add(name("B.TXT"), b"y");
    put(&mut pc, 0x300, b"b.txt\0");
    pc.cpu.set_di(0x300);
    put(&mut pc, 0x200, b"a.txt\0");
    assert_eq!(ask(&mut pc, 0x5600), Err(DosError::AccessDenied));
    pc.memory.poke(at(0x300).linear(), b'c');
    ask(&mut pc, 0x5600).unwrap();
    let names: Vec<String> = pc
        .drive
        .files
        .iter()
        .map(|it| it.name.to_string())
        .collect();
    assert_eq!(names, ["C.TXT", "B.TXT"]);
}

#[test]
fn files_are_found_by_pattern() {
    let mut pc = asking();
    for file in ["A.TXT", "B.COM", "LONGNAME.TXT"] {
        pc.drive.add(name(file), b"12345");
    }
    put(&mut pc, 0x400, &[]);
    ask(&mut pc, 0x1A00).unwrap();
    put(&mut pc, 0x200, b"*.txt\0");
    let mut found = Vec::new();
    let mut number = 0x4E00;
    while ask(&mut pc, number).is_ok() {
        let text = get(&pc, 0x41E, 13);
        let end = text.iter().position(|&byte| byte == 0).unwrap();
        found.push(String::from_utf8(text[..end].to_vec()).unwrap());
        assert_eq!(get(&pc, 0x41A, 4), [5, 0, 0, 0]);
        number = 0x4F00;
    }
    assert_eq!(found, ["A.TXT", "LONGNAME.TXT"]);
    assert_eq!(pc.cpu.ax(), DosError::NoMoreFiles as u16);
}

#[test]
fn handles_can_be_copied_and_swapped() {
    let mut pc = asking();
    // Send what is printed to a file, and then to the screen again.
    pc.cpu.set_bx(1);
    ask(&mut pc, 0x4500).unwrap();
    let screen = pc.cpu.ax();
    put(&mut pc, 0x200, b"log\0");
    pc.cpu.set_cx(0);
    ask(&mut pc, 0x3C00).unwrap();
    pc.cpu.set_bx(pc.cpu.ax());
    pc.cpu.set_cx(1);
    ask(&mut pc, 0x4600).unwrap();
    pc.cpu.set_dl(b'f');
    ask(&mut pc, 0x0200).unwrap();
    pc.cpu.set_bx(screen);
    ask(&mut pc, 0x4600).unwrap();
    pc.cpu.set_dl(b's');
    ask(&mut pc, 0x0200).unwrap();
    assert_eq!(printed(&pc), "s");
    assert_eq!(pc.drive.file(name("LOG")).unwrap().contents.to_vec(), b"f");
}

#[test]
fn twenty_files_can_be_open() {
    let mut pc = asking();
    pc.drive.add(name("A"), b"");
    put(&mut pc, 0x200, b"a\0");
    for handle in 5..20 {
        ask(&mut pc, 0x3D00).unwrap();
        assert_eq!(pc.cpu.ax(), handle);
    }
    assert_eq!(ask(&mut pc, 0x3D00), Err(DosError::TooManyFiles));
}

#[test]
fn records_are_read_and_written_by_a_block() {
    let mut pc = asking();
    pc.drive.add(name("A.DAT"), &[b'x'; 200]);
    put(&mut pc, 0x400, &[0; 128]);
    ask(&mut pc, 0x1A00).unwrap();
    let mut block = [0; 37];
    block[1..12].copy_from_slice(b"A       DAT");
    put(&mut pc, 0x200, &block);
    ask(&mut pc, 0x0F00).unwrap();
    assert_eq!(pc.cpu.al(), 0);
    assert_eq!(get(&pc, 0x20E, 6), [128, 0, 200, 0, 0, 0]);

    // One whole record, part of one, and no more.
    let results: Vec<u8> = (0..3)
        .map(|_| {
            ask(&mut pc, 0x1400).unwrap();
            pc.cpu.al()
        })
        .collect();
    assert_eq!(results, [0, 3, 1]);
    assert_eq!(get(&pc, 0x400 + 71, 2), [b'x', 0]);

    // Any record of 10 bytes: the fifth and sixth.
    put(&mut pc, 0x400, b"0123456789abcdefghij");
    put(&mut pc, 0x20E, &[10, 0]);
    put(&mut pc, 0x221, &[4, 0, 0, 0]);
    pc.cpu.set_cx(2);
    pc.cpu.set_dx(0x200);
    ask(&mut pc, 0x2800).unwrap();
    assert_eq!((pc.cpu.al(), pc.cpu.cx()), (0, 2));
    assert_eq!(get(&pc, 0x221, 1), [6]);
    ask(&mut pc, 0x2300).unwrap();
    assert_eq!(get(&pc, 0x221, 1), [20]);
    let file = pc.drive.file(name("A.DAT")).unwrap();
    assert_eq!(file.contents.read(38, 24), b"xx0123456789abcdefghijxx");

    // Found, renamed and deleted by pattern.
    put(&mut pc, 0x201, b"????????DAT");
    pc.cpu.set_dx(0x200);
    ask(&mut pc, 0x1100).unwrap();
    assert_eq!(
        (pc.cpu.al(), get(&pc, 0x401, 11)),
        (0, b"A       DAT".to_vec())
    );
    ask(&mut pc, 0x1200).unwrap();
    assert_eq!(pc.cpu.al(), 0xFF);
    put(&mut pc, 0x211, b"????????OLD");
    pc.cpu.set_dx(0x200);
    ask(&mut pc, 0x1700).unwrap();
    assert!(pc.drive.file(name("A.OLD")).is_some());
    put(&mut pc, 0x201, b"????????OLD");
    pc.cpu.set_dx(0x200);
    ask(&mut pc, 0x1300).unwrap();
    assert_eq!((pc.cpu.al(), pc.drive.files.len()), (0, 0));
}

#[test]
fn memory_is_given_out_and_taken_back() {
    let mut pc = asking();
    pc.cpu.set_bx(0x10);
    assert_eq!(ask(&mut pc, 0x4800), Err(DosError::NotEnoughMemory));
    assert_eq!(pc.cpu.bx(), 0);
    // The program has everything, and first has to give some back.
    pc.cpu.set_bx(0x1000);
    ask(&mut pc, 0x4A00).unwrap();
    pc.cpu.set_bx(0x100);
    ask(&mut pc, 0x4800).unwrap();
    let first = pc.cpu.ax();
    assert_eq!(first, 0x0742 + 0x1001);
    ask(&mut pc, 0x4800).unwrap();
    assert_eq!(pc.cpu.ax(), first + 0x101);
    pc.cpu.set_segment(0, first);
    pc.cpu.set_bx(0x101);
    assert_eq!(ask(&mut pc, 0x4A00), Err(DosError::NotEnoughMemory));
    assert_eq!(pc.cpu.bx(), 0x100);
    ask(&mut pc, 0x4900).unwrap();
    pc.cpu.set_segment(0, first + 1);
    assert_eq!(ask(&mut pc, 0x4900), Err(DosError::BadPiece));

    // What was given back is used again.
    pc.cpu.set_bx(0x80);
    ask(&mut pc, 0x4800).unwrap();
    assert_eq!(pc.cpu.ax(), first);
    let names: Vec<&str> = pc.regions().iter().map(|region| region.name).collect();
    assert_eq!(names.iter().filter(|name| **name == "Asked for").count(), 2);

    // A program that writes over DOS's notes is told.
    pc.memory.poke((first as u32 - 1) * 16, 0);
    assert_eq!(ask(&mut pc, 0x4800), Err(DosError::MemoryDamaged));
}

#[test]
fn time_comes_from_how_much_ran() {
    let mut pc = asking();
    pc.dos.started = DateTime::midnight(1995, 12, 9)
        .unwrap()
        .at(23, 59, 59, 0)
        .unwrap();
    ask(&mut pc, 0x2A00).unwrap();
    assert_eq!((pc.cpu.cx(), pc.cpu.dx(), pc.cpu.al()), (1995, 0x0C09, 6));
    pc.cpu.ticks += pc.ticks_per_second * 3 / 2;
    ask(&mut pc, 0x2A00).unwrap();
    assert_eq!((pc.cpu.dx(), pc.cpu.al()), (0x0C0A, 0));
    ask(&mut pc, 0x2C00).unwrap();
    assert_eq!((pc.cpu.cx(), pc.cpu.dx()), (0, 50));

    // A program can set it.
    pc.cpu.set_cx(0x0C1E);
    pc.cpu.set_dx(0);
    ask(&mut pc, 0x2D00).unwrap();
    assert_eq!(pc.cpu.al(), 0);
    pc.cpu.set_cx(0x1900);
    ask(&mut pc, 0x2D00).unwrap();
    assert_eq!(pc.cpu.al(), 0xFF);
    ask(&mut pc, 0x2C00).unwrap();
    assert_eq!(pc.cpu.cx(), 0x0C1E);
}

#[test]
fn a_program_can_put_its_own_routine_in_front() {
    // Prints a letter with DOS's routine, by way of its own, which counts.
    #[rustfmt::skip]
    let program = [
        0xB8, 0x21, 0x35, 0xCD, 0x21,             // 100: MOV AX,3521; INT 21
        0x89, 0x1E, 0x30, 0x01,                   // 105: MOV [130],BX
        0x8C, 0x06, 0x32, 0x01,                   // 109: MOV [132],ES
        0xBA, 0x20, 0x01,                         // 10D: MOV DX,120
        0xB8, 0x21, 0x25, 0xCD, 0x21,             // 110: MOV AX,2521; INT 21
        0xB2, 0x41, 0xB4, 0x02, 0xCD, 0x21,       // 115: MOV DL,41; MOV AH,2; INT 21
        0xCD, 0x20, 0x90, 0x90, 0x90,             // 11B: INT 20
        0x2E, 0xFF, 0x06, 0x34, 0x01,             // 120: INC word CS:[134]
        0x2E, 0xFF, 0x2E, 0x30, 0x01,             // 125: JMP far CS:[130]
        0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0,
    ];
    let mut pc = pc_with(&program, "");
    assert_eq!(
        pc.run(100),
        Some(Event::Stopped(Stop::Finished { code: 0 }))
    );
    assert_eq!(printed(&pc), "A");
    assert_eq!(get(&pc, 0x134, 2), [1, 0]);
}

#[test]
fn what_isnt_there_stops_the_program_by_name() {
    // NOP; XOR AX,AX; INT 67
    let mut pc = pc_with(&[0x90, 0x31, 0xC0, 0xCD, 0x67], "");
    let request = Request {
        interrupt: 0x67,
        number: 0,
    };
    let stop = Stop::Unknown {
        request,
        at: at(0x103),
    };
    assert_eq!(pc.run(100), Some(Event::Stopped(stop)));
    let text = stop.to_string();
    assert!(
        text.contains("INT 67, 00 (extra memory) at 0742:0103"),
        "{text}"
    );

    let mut pc = asking();
    pc.cpu.set_ax(0x4B00);
    pc.run(100);
    let text = pc.stopped.unwrap().to_string();
    assert!(
        text.contains("DOS 4B (run another program) at 0742:0100"),
        "{text}"
    );
}

#[test]
fn mistakes_stop_the_program_and_say_where() {
    // XOR CX,CX; DIV CX
    let mut pc = pc_with(&[0x31, 0xC9, 0xF7, 0xF1], "");
    pc.run(100);
    assert_eq!(printed(&pc), "\r\nDivide overflow\r\n");
    assert_eq!(pc.stopped, Some(Stop::Finished { code: 0 }));
    // NOP, and then no instruction.
    let mut pc = pc_with(&[0x90, 0x0F, 0xFF], "");
    pc.run(100);
    let stop = Stop::Fault {
        interrupt: 6,
        at: at(0x101),
    };
    assert_eq!(pc.stopped, Some(stop));
    // CLI; HLT
    let mut pc = pc_with(&[0xFA, 0xF4], "");
    pc.run(100);
    assert_eq!(pc.stopped, Some(Stop::Halted));
}

#[test]
fn programs_end_with_a_code() {
    let mut pc = pc_with(&[0xB8, 0x07, 0x4C, 0xCD, 0x21], "");
    pc.run(100);
    assert_eq!(pc.stopped, Some(Stop::Finished { code: 7 }));
    // Returning ends a .COM.
    let mut pc = pc_with(&[0xC3], "");
    pc.run(100);
    assert_eq!(pc.stopped, Some(Stop::Finished { code: 0 }));
}

#[test]
fn many_copies_take_little_room() {
    let mut pc = asking();
    let mut copies = Vec::new();
    for round in 0..100 {
        copies.push(pc.clone());
        for offset in 0..100_000 {
            pc.memory.poke(0x2_0000 + offset, round);
        }
    }
    let room: usize = copies.iter().map(|copy| copy.memory.bytes.unshared()).sum();
    assert!(room < 100_000_000, "{room}");
}

#[test]
fn requests_say_what_they_are_about() {
    let mut pc = asking();
    put(&mut pc, 0x200, b"DATA.TXT\0");
    pc.drive.add(name("DATA.TXT"), b"abc");
    pc.cpu.set_ax(0x3D00);
    let request = pc.next_request().unwrap();
    assert_eq!(request.to_string(), "DOS 3D");
    assert_eq!(request.describe(&pc), "open a file: DATA.TXT, to read");
    ask(&mut pc, 0x3D00).unwrap();
    assert_eq!(request.result(&pc, Ok(())), "handle 5");
    let how = Err(DosError::FileNotFound);
    assert_eq!(request.result(&pc, how), "failed: there is no such file");

    pc.cpu.set_bx(5);
    pc.cpu.set_cx(10);
    pc.cpu.set_ax(0x3F00);
    let request = pc.next_request().unwrap();
    assert_eq!(request.describe(&pc), "read: handle 5, DATA.TXT, 10 bytes");
    put(&mut pc, 0x200, b"Hi\r\n$");
    pc.cpu.set_ax(0x0900);
    assert_eq!(
        pc.next_request().unwrap().describe(&pc),
        r#"print text: "Hi\r\n""#
    );

    // Once a program has replaced the routine, the INT no longer leads to DOS.
    pc.memory.poke_word(0x84, 0x1234);
    assert_eq!(pc.next_request(), None);
    let start = Address {
        segment: 0xF000,
        offset: 0x21,
    };
    pc.cpu.jump_to(start.segment, start.offset as u32);
    assert!(pc.next_request().is_some());
}

#[test]
fn a_program_can_start_another_by_hand() {
    // As DEBUG does: its own routine for the end, a copy of its notes, and off it goes.
    let mut pc = asking();
    pc.cpu.set_dx(0x0300);
    ask(&mut pc, 0x2522).unwrap();
    pc.cpu.set_dx(0x1000);
    ask(&mut pc, 0x2600).unwrap();
    pc.memory
        .poke_all(0x1_0100, &[0xB8, 0x05, 0x4C, 0xCD, 0x21]);
    pc.cpu.set_bx(0x1000);
    ask(&mut pc, 0x5000).unwrap();
    pc.cpu.jump_to(0x1000, 0x100);
    for _ in 0..3 {
        pc.tick();
    }
    assert_eq!(pc.stopped, None);
    assert_eq!(pc.next_address(), at(0x300));
    pc.cpu.jump_to(0x0742, 0x100);
    ask(&mut pc, 0x4D00).unwrap();
    assert_eq!(pc.cpu.ax(), 5);
    ask(&mut pc, 0x6200).unwrap();
    assert_eq!(pc.cpu.bx(), 0x0742);
}

#[test]
fn the_oldest_way_to_ask_is_named() {
    // CALL 5, as programs did before DOS.
    let mut pc = pc_with(&[0xE8, 0x02, 0xFF], "");
    assert_eq!(get(&pc, 6, 2), [0xF0, 0xFE]);
    pc.run(10);
    let request = Request {
        interrupt: 0x30,
        number: 0,
    };
    assert!(matches!(pc.stopped, Some(Stop::Unknown { request: it, .. }) if it == request));
}
