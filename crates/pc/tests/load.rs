//! Programs start the way DOS starts them.

mod common;

use common::{at, get, name, pc_with, COM};
use emu6502_pc::{Address, LoadError, Pc};

/// An `.EXE` with a program of 32 bytes, and a list of places that hold a segment.
fn exe(least: u16, most: u16, moved: &[(u16, u16)]) -> Vec<u8> {
    let header = 0x1C + moved.len() * 4;
    let header = header.div_ceil(16) * 16;
    let len = header + 32;
    let mut file = vec![0; len];
    let mut put = |at: usize, value: usize| {
        file[at..at + 2].copy_from_slice(&(value as u16).to_le_bytes());
    };
    put(0x00, 0x5A4D);
    put(0x02, len % 512);
    put(0x04, len.div_ceil(512));
    put(0x06, moved.len());
    put(0x08, header / 16);
    put(0x0A, least as usize);
    put(0x0C, most as usize);
    put(0x0E, 0x0002);
    put(0x10, 0x0080);
    put(0x14, 0x0004);
    put(0x16, 0x0001);
    put(0x18, 0x1C);
    for (index, (segment, offset)) in moved.iter().enumerate() {
        put(0x1C + index * 4, *offset as usize);
        put(0x1E + index * 4, *segment as usize);
    }
    put(header + 0x02, 0x0001);
    put(header + 0x18, 0x0010);
    file
}

fn load(name_: &str, bytes: &[u8]) -> Result<Pc, LoadError> {
    let mut pc = Pc::default();
    pc.load(name(name_), bytes, "").map(|_| pc)
}

#[test]
fn a_com_file_starts_at_100() {
    let pc = pc_with(&[0x90, 0xC3], "");
    assert_eq!(pc.next_address(), at(0x100));
    assert_eq!(get(&pc, 0x100, 2), [0x90, 0xC3]);
    for segment in [pc.cpu.ds(), pc.cpu.es(), pc.cpu.ss()] {
        assert_eq!(segment, 0x0742);
    }
    // Returning leads to the INT 20 at the start of its notes.
    assert_eq!(pc.cpu.sp(), 0xFFFE);
    assert_eq!(get(&pc, 0xFFFE, 2), [0, 0]);
    assert_eq!(get(&pc, 0, 2), [0xCD, 0x20]);
}

#[test]
fn an_exe_is_moved_to_where_it_is_loaded() {
    let pc = load("TEST.EXE", &exe(0, 0xFFFF, &[(0, 2), (1, 8)])).unwrap();
    let base = 0x0752;
    let start = Address::real(base + 1, 4);
    assert_eq!(pc.next_address(), start);
    assert_eq!((pc.cpu.ss(), pc.cpu.sp()), (base + 2, 0x80));
    assert_eq!((pc.cpu.ds(), pc.cpu.es()), (0x0742, 0x0742));
    let word = |offset| pc.memory.peek_word(base as u32 * 16 + offset);
    assert_eq!((word(0x02), word(0x18)), (base + 1, base + 0x10));
}

#[test]
fn an_exe_gets_the_memory_it_asks_for() {
    // The program has 2 units of 16 bytes, and DOS's notes have 16.
    let sizes = |least, most| {
        let pc = load("TEST.EXE", &exe(least, most, &[])).unwrap();
        let pieces = pc.pieces();
        assert_eq!(pieces.last().map(|it| it.segment + it.size), Some(0xA000));
        (pieces[1].size, pc.cpu.cs())
    };
    assert_eq!(sizes(0x100, 0x200), (0x212, 0x0753));
    assert_eq!(sizes(0x100, 0xFFFF), (0x98BE, 0x0753));
    // One that asks for nothing goes to the end of memory.
    assert_eq!(sizes(0, 0), (0x98BE, 0x9FFF));
    let error = load("TEST.EXE", &exe(0x98BE, 0xFFFF, &[])).err();
    assert_eq!(error, Some(LoadError::TooLarge));
}

#[test]
fn arguments_are_where_programs_look() {
    let pc = pc_with(&[0x90], "one.txt c:t*.x /s");
    assert_eq!(get(&pc, 0x80, 20), b"\x12 one.txt c:t*.x /s\r");
    assert_eq!(get(&pc, 0x5C, 12), b"\0ONE     TXT");
    assert_eq!(get(&pc, 0x6C, 12), b"\x03T???????X  ");
    assert_eq!(pc.cpu.ax(), 0);
    // There is no drive A.
    assert_eq!(pc_with(&[0x90], "a:x y").cpu.ax(), 0x00FF);

    let load = |arguments: &str| Pc::default().load(name(COM), &[0x90], arguments);
    assert!(load(&"x".repeat(125)).is_ok());
    assert_eq!(load(&"x".repeat(126)), Err(LoadError::LongArguments));
}

#[test]
fn a_program_finds_its_own_name() {
    let pc = pc_with(&[0x90], "");
    let environment = pc.memory.peek_word(at(0x2C).linear()) as u32 * 16;
    let text: Vec<u8> = (0..80).map(|it| pc.memory.peek(environment + it)).collect();
    assert!(text.starts_with(b"COMSPEC=C:\\COMMAND.COM\0"));
    let own = b"\0\0\x01\0C:\\TEST.COM\0";
    assert!(text.windows(own.len()).any(|part| part == own));
}

#[test]
fn what_cant_run_is_refused_by_kind() {
    let later = |signature: &[u8], system: u8| {
        let mut file = exe(0, 0xFFFF, &[]);
        file.resize(0x40, 0);
        file[0x3C] = 0x80;
        file.resize(0x100, 0);
        file[0x80..0x80 + signature.len()].copy_from_slice(signature);
        file[0x80 + 0x36] = system;
        file
    };
    let mut long = exe(0, 0xFFFF, &[]);
    long[8] = 0xFF;
    for (file, bytes, error) in [
        ("A.EXE", later(b"PE\0\0", 0), LoadError::Windows),
        ("A.EXE", later(b"NE", 2), LoadError::Windows),
        ("A.EXE", later(b"NE", 1), LoadError::Os2),
        ("A.EXE", later(b"LX", 0), LoadError::Os2),
        ("A.EXE", b"MZ".to_vec(), LoadError::Damaged),
        ("A.EXE", long, LoadError::Damaged),
        ("A", b"\x7FELF\x02".to_vec(), LoadError::Unix),
        ("A", vec![0xCF, 0xFA, 0xED, 0xFE], LoadError::Mac),
        ("A.BAT", b"echo hi".to_vec(), LoadError::Batch),
        ("A.ZIP", b"PK\x03\x04".to_vec(), LoadError::Archive),
        ("A.COM", vec![], LoadError::Empty),
        ("A.COM", vec![0x90; 0xFEFF], LoadError::TooLarge),
    ] {
        assert_eq!(load(file, &bytes).err(), Some(error), "{file}");
    }
    // This kind brings what it needs, so it may try. An app can know beforehand.
    assert!(load("A.EXE", &later(b"LE", 0)).is_ok());
    assert!(emu6502_pc::is_32_bit(&later(b"LE", 0)));
    for other in [
        later(b"NE", 2),
        exe(0, 0xFFFF, &[]),
        b"MZ".to_vec(),
        vec![0xCD, 0x20],
    ] {
        assert!(!emu6502_pc::is_32_bit(&other));
    }
    // DOS/4GW comes in front of the program, in two parts, and some tools pack the program.
    let mut parts = exe(0, 0xFFFF, &[]);
    parts.extend(b"BW");
    parts.extend([0x10, 0, 0, 0]);
    parts.resize(parts.len() + 10, 0);
    for kind in [b"LE", b"LC"] {
        let file = [&parts[..], &later(kind, 0)].concat();
        assert!(emu6502_pc::is_32_bit(&file));
        for end in 0..parts.len() + 0x80 {
            assert!(!emu6502_pc::is_32_bit(&file[..end]));
        }
    }
    assert!(LoadError::Windows.to_string().contains("needs Windows"));
}

#[test]
fn loading_again_starts_over_but_keeps_files() {
    let mut pc = pc_with(&[0xCD, 0x20], "");
    pc.drive.add(name("A.TXT"), b"a");
    pc.run(100);
    assert!(pc.stopped.is_some());
    pc.load(name(COM), &[0xCD, 0x20], "").unwrap();
    let mut fresh = pc_with(&[0xCD, 0x20], "");
    fresh.drive = pc.drive.clone();
    assert!(pc == fresh);
    assert!(pc.drive.file(name("A.TXT")).is_some());
}
