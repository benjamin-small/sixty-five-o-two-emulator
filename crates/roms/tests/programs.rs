//! What a program picker or a debugger needs to know about bundled programs.

use emu6502_c64::{Roms, C64};
use emu6502_nes::cartridge::Cartridge;
use emu6502_nes::machine::{Machine, NoteKind, Notes};
use emu6502_nes::Nes;
use emu6502_roms::{
    Computer, Controls, Name, Program, DEEP_ROOTS, KOI_POND, MICROSOFT_BASIC, NIGHT_TRAIN,
    PELLET_EATER, PROGRAMS, STAINED_GLASS, TURNIP_PATROL,
};

/// Get a program ready to run on its computer, and say where it starts.
fn load(program: &Program) -> u16 {
    match program.computer {
        Computer::C64 => C64::new(Roms::default())
            .load_program(program.file)
            .unwrap(),
        Computer::Nes => {
            let mut nes = Nes::new(Cartridge::from_file(program.file).unwrap());
            nes.step_instruction();
            nes.cpu.pc
        }
    }
}

#[test]
fn every_program_can_be_shown_and_loaded() {
    assert_eq!(
        PROGRAMS,
        [
            TURNIP_PATROL,
            PELLET_EATER,
            KOI_POND,
            MICROSOFT_BASIC,
            DEEP_ROOTS,
            NIGHT_TRAIN,
            STAINED_GLASS
        ]
    );
    for program in PROGRAMS {
        assert!(!program.name.is_empty() && !program.description.is_empty());
        assert!(program
            .id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c == '-'));
        load(program);
    }
}

/// An app can start each one with the controls it needs.
#[test]
fn programs_say_how_they_are_controlled() {
    assert_eq!(PELLET_EATER.controls, Controls::Joystick);
    assert_eq!(TURNIP_PATROL.controls, Controls::Joystick);
    assert_eq!(KOI_POND.controls, Controls::Joystick);
    assert_eq!(MICROSOFT_BASIC.controls, Controls::Keyboard);
    assert_eq!(DEEP_ROOTS.controls, Controls::Controller);
    assert_eq!(NIGHT_TRAIN.controls, Controls::Controller);
    assert_eq!(STAINED_GLASS.controls, Controls::Controller);
}

/// They are only useful if they work, and each is about something in its game.
#[test]
fn suggestions_use_the_programs_own_names() {
    for program in PROGRAMS {
        assert!(program.suggestions.len() >= 2, "{}", program.name);
        for suggestion in program.suggestions {
            let name = suggestion.split(' ').nth(1).unwrap();
            assert!(program.address_of(name).is_some(), "{suggestion}");
        }
    }
}

#[test]
fn labels_name_addresses_both_ways() {
    for program in PROGRAMS {
        let start = load(program);
        assert_eq!(program.label_at(start), Some("start"));
        assert_eq!(program.address_of("start"), Some(start));
        assert_eq!(program.address_of("no_such_thing"), None);

        let labels: Vec<_> = program.labels().collect();
        assert_eq!(labels.len(), program.label_file.lines().count());
        let places: Vec<_> = program
            .names()
            .map(|it| (it.bank.is_none(), it.bank, it.address, it.name))
            .collect();
        assert!(places.is_sorted());
    }
}

/// A debugger starts from these to tell code from data.
#[test]
fn routines_are_the_names_that_are_code() {
    for program in PROGRAMS {
        let routines: Vec<_> = program.routines().collect();
        let labels: Vec<_> = program.labels().collect();
        assert!(routines.iter().all(|routine| labels.contains(routine)));
        assert!(routines.iter().any(|routine| routine.1 == "start"));
    }
    let is_routine = |name: &str| PELLET_EATER.routines().any(|(_, it)| it == name);
    assert!(is_routine("bank_pellets"));
    assert!(!is_routine("lives") && !is_routine("pictures"));
}

#[test]
fn variables_have_as_many_bytes_as_their_source_gives_them() {
    let size_in = |program: Program, name| {
        let mut names = program.names();
        names.find(|it| it.name == name).unwrap().size
    };
    let size = |name| size_in(TURNIP_PATROL, name);
    assert_eq!(size("turns"), Some(2));
    assert_eq!(size("patch"), Some(8));
    // The last ones of their parts of memory, with nothing after them
    assert_eq!(size("tiles_end"), Some(2));
    assert_eq!(size("tile_under"), Some(76));
    // Given its room in two pieces
    assert_eq!(size_in(MICROSOFT_BASIC, "rndx"), Some(5));
    assert_eq!(size("take_turnip"), None);
    // A table ends where the next name begins.
    assert_eq!(size("spot_x"), Some(8));
    for program in PROGRAMS {
        for it in program.names() {
            assert_ne!(it.size, Some(0), "{it:?}");
        }
    }
}

/// Every region's bank has a routine called `move`, which are all different.
#[test]
fn names_can_be_in_one_bank() {
    let moves: Vec<_> = DEEP_ROOTS.names().filter(|it| it.name == "move").collect();
    let banks: Vec<_> = moves.iter().map(|it| it.bank).collect();
    assert_eq!(banks, [Some(0), Some(1), Some(2), Some(3)]);
    assert_eq!(DEEP_ROOTS.address_of("2:move"), Some(moves[2].address));
    assert_eq!(DEEP_ROOTS.address_of("7:move"), None);
    // What is always in view needs no bank, and neither does memory.
    for name in ["choose_bank", "found", "saved_found"] {
        let it = DEEP_ROOTS.names().find(|it| it.name == name).unwrap();
        assert_eq!(it.bank, None);
    }
}

/// The files of our own names have the lines that people's have, so a debugger can read either.
#[test]
fn files_of_names_can_be_read_as_notes() {
    for program in PROGRAMS {
        let notes = Notes::parse(program.label_file).unwrap();
        let names: Vec<Name> = program.names().collect();
        assert_eq!(notes.all.len(), names.len());
        for (note, name) in notes.all.iter().zip(names) {
            assert_eq!((note.address, note.bank), (name.address, name.bank));
            assert_eq!(note.name, name.name);
            let kind = name.size.map_or(NoteKind::Code, NoteKind::Bytes);
            assert_eq!(note.kind, kind);
        }
    }
}
