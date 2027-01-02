//! The line of source that each byte of a bundled program came from.
//!
//! `scripts/build-games.sh` writes the maps. If these fail after a change to a
//! program's source, run it.

use std::fs;
use std::path::Path;

use emu6502_c64::machine::cpu::Instruction;
use emu6502_roms::source::Source;
use emu6502_roms::{Computer, Program, PROGRAMS, TURNIP_PATROL};

const RUN_THE_SCRIPT: &str = "Has the source changed? Run ./scripts/build-games.sh";

/// Where every instruction of a program is in its file, by what the assembler says is code.
fn instructions(program: &Program) -> Vec<(usize, Instruction)> {
    let path = format!("{}/tests/{}.code", env!("CARGO_MANIFEST_DIR"), program.id);
    let hex = |text: &str| usize::from_str_radix(text, 16).unwrap();
    let mut found = Vec::new();
    for line in fs::read_to_string(path).unwrap().lines() {
        let (range, kind) = line.split_once(' ').unwrap();
        if kind != "code" {
            continue;
        }
        let (bank, range) = match range.split_once(':') {
            Some((bank, range)) => (bank.parse().unwrap(), range),
            None => (0, range),
        };
        let (first, last) = range.split_once('-').unwrap();
        let (mut at, last) = (hex(first), hex(last));
        while at <= last {
            let offset = match program.computer {
                Computer::C64 => {
                    at - usize::from(u16::from_le_bytes([program.file[0], program.file[1]])) + 2
                }
                // Only Deep Roots has banks of 16 KB. The others' are half that.
                Computer::Nes => {
                    let size = if program.id == "deep-roots" {
                        0x4000
                    } else {
                        0x2000
                    };
                    16 + bank * size + at % size
                }
            };
            let byte = |address: u16| program.file[offset + usize::from(address) - at];
            let instruction = Instruction::read(at as u16, byte);
            found.push((offset, instruction));
            at += instruction.opcode.len() as usize;
        }
    }
    found
}

/// Whether some words are the first of a macro that the source defines.
fn uses_macro(source: &Source, line: &str) -> bool {
    let words: Vec<&str> = line.split_whitespace().collect();
    let defines = |name: &str| {
        let mut lines = source.files.iter().flat_map(|file| file.text.lines());
        lines.any(|line| {
            let mut words = line.split_whitespace();
            words.next() == Some(".macro") && words.next() == Some(name)
        })
    };
    words.iter().take(2).any(|word| defines(word))
}

#[test]
fn every_instruction_has_the_line_that_made_it() {
    for program in PROGRAMS {
        let source = program.source();
        let instructions = instructions(program);
        assert!(instructions.len() > 300);
        let mut odd = Vec::new();
        for (offset, instruction) in &instructions {
            let line = source.line_at(*offset);
            let line = line.unwrap_or_else(|| panic!("{instruction}: {RUN_THE_SCRIPT}"));
            let text = line.text().to_lowercase();
            let name = instruction.opcode.mnemonic.name().to_lowercase();
            let says_it = text
                .split(|c: char| !c.is_alphanumeric())
                .any(|it| it == name);
            if !says_it && !uses_macro(&source, line.text()) {
                odd.push(format!("{instruction} from {line}: {}", line.text().trim()));
            }
        }
        // Repeats, and data that happens to be written as code.
        assert!(
            odd.len() <= 8,
            "{}: {RUN_THE_SCRIPT}\n{}",
            program.name,
            odd.join("\n")
        );
    }
}

/// An app that draws the source needs every line's bytes, not only one's.
#[test]
fn each_byte_belongs_to_one_line() {
    for program in PROGRAMS {
        let source = program.source();
        let mut end = 0;
        for line in source.lines() {
            assert!(line.first >= end, "{line}");
            assert!(line.len > 0, "{line}");
            assert!(line.number >= 1 && line.number <= line.file.text.lines().count());
            end = line.first + line.len;
            assert_eq!(source.line_at(line.first), Some(line));
            assert_eq!(source.line_at(end - 1), Some(line));
        }
        assert!(end <= program.file.len());
        assert_eq!(source.line_at(program.file.len()), None);
    }
}

#[test]
fn a_line_of_turnip_patrol_can_be_found() {
    let source = TURNIP_PATROL.source();
    // LDA #$00, the first of take_turnip.
    let start = u16::from_le_bytes([TURNIP_PATROL.file[0], TURNIP_PATROL.file[1]]);
    let address = TURNIP_PATROL.address_of("take_turnip").unwrap();
    let line = source.line_at(usize::from(address - start) + 2).unwrap();
    assert_eq!(line.file.path, "roms/turnip-patrol/patch.s");
    assert_eq!(line.text().trim(), "lda #0");
    assert_eq!(line.len, 2);
}

/// The lists of files are written by hand, and this keeps them whole.
#[test]
fn every_file_the_assembler_read_is_there() {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for program in PROGRAMS {
        let source = program.source();
        let read = source.line_file.lines().take_while(|line| !line.is_empty());
        let paths: Vec<_> = source.files.iter().map(|file| file.path).collect();
        assert_eq!(paths, read.collect::<Vec<_>>(), "{RUN_THE_SCRIPT}");
        for file in source.files {
            assert_eq!(
                fs::read_to_string(repository.join(file.path)).unwrap(),
                file.text
            );
        }
    }
}
