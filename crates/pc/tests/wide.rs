//! Finding where a 32-bit program begins, in its file and in memory.

mod common;

use common::protected;
use emu6502_pc::WideStart;

/// A file with a 32-bit program of two pages in one piece. It begins 20h bytes into the second.
fn file(list: &[u8]) -> Vec<u8> {
    let mut file = b"MZ".to_vec();
    file.resize(0x40, 0);
    file[0x3C] = 0x40;
    let header = 0x40;
    file.resize(header + 0x100, 0);
    let mut set = |at: usize, value: u32| {
        file[header + at..][..4].copy_from_slice(&value.to_le_bytes());
    };
    set(0, u32::from_le_bytes(*b"LE\0\0"));
    set(0x18, 1); // It begins in the first piece,
    set(0x1C, 0x120); // this far into it.
    set(0x28, 0x100); // The size of a page,
    set(0x40, 0xB0); // the list of pieces,
    set(0x44, 1);
    set(0x68, 0xD0); // the lists of changes for each page,
    set(0x6C, 0xE0);
    set(0x80, 0x200); // and the pages, counted from the start of the file.
    set(0xB0 + 12, 1); // The piece's first page.
    set(0xD4, 0);
    set(0xD8, list.len() as u32);
    file[header + 0xE0..][..list.len()].copy_from_slice(list);
    file.resize(0x200, 0);
    file.extend([0xEE; 0x100]);
    file.extend((0..0x100).map(|at| at as u8));
    file
}

#[test]
fn it_is_found_in_the_file() {
    let start = WideStart::in_file(&file(&[])).unwrap();
    let bytes: Vec<_> = (0x20..0x40).map(Some).collect();
    assert_eq!(start.bytes, bytes);
}

#[test]
fn what_the_extender_changes_doesnt_count() {
    // An offset of 4 bytes at 22h; then a selector at 29h and 2Bh, in a list; and one that
    // starts before the program does.
    let list = [
        7, 0, 0x22, 0, 1, 0x34, 0x12, 0x22, 0, 2, 1, 0x29, 0, 0x2B, 0, 7, 0x10, 0x1E, 0, 1, 1, 2,
        3, 4,
    ];
    let start = WideStart::in_file(&file(&list)).unwrap();
    let changed: Vec<usize> = (0..32).filter(|&at| start.bytes[at].is_none()).collect();
    assert_eq!(changed, [0, 1, 2, 3, 4, 5, 9, 10, 11, 12]);
}

#[test]
fn damaged_files_have_none() {
    let whole = file(&[7, 0, 0x22, 0, 1, 0x34, 0x12]);
    for end in 0..0x220 {
        assert_eq!(WideStart::in_file(&whole[..end]), None, "{end:X}");
    }
    // No number in the header makes it fail in another way.
    for at in (0..0xE0).step_by(4) {
        for value in [0, 1, 0x7FFF_FFFF, u32::MAX] {
            let mut file = whole.clone();
            file[0x40 + at..][..4].copy_from_slice(&value.to_le_bytes());
            WideStart::in_file(&file);
        }
    }
    assert_eq!(WideStart::in_file(b""), None);
}

#[test]
fn it_is_recognized_in_memory() {
    let start = WideStart::in_file(&file(&[7, 0, 0x22, 0, 1, 0, 0])).unwrap();
    let mut code: Vec<u8> = (0x20..0x40).collect();
    code[3] = 0x99;
    let mut pc = protected(&code);
    assert!(start.is_next(&pc));
    pc.poke(0x7520 + 9, 0);
    assert!(!start.is_next(&pc));
    // The same bytes in 16-bit code are something else.
    let pc = common::pc_with(&code, "");
    assert!(!start.is_next(&pc));
}
