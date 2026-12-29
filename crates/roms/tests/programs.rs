//! What a program picker or a debugger needs to know about bundled programs.

use emu6502_c64::{Roms, C64};
use emu6502_roms::{Controls, Program, MICROSOFT_BASIC, PELLET_EATER, PROGRAMS, TURNIP_PATROL};

#[test]
fn every_program_can_be_shown_and_loaded() {
    assert_eq!(PROGRAMS, [TURNIP_PATROL, PELLET_EATER, MICROSOFT_BASIC]);
    for program in PROGRAMS {
        assert!(!program.name.is_empty() && !program.description.is_empty());
        assert!(program
            .id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c == '-'));
        C64::new(Roms::default()).load_program(program.prg).unwrap();
    }
}

/// An app can start each one with the controls it needs.
#[test]
fn programs_say_how_they_are_controlled() {
    assert_eq!(PELLET_EATER.controls, Controls::Joystick);
    assert_eq!(TURNIP_PATROL.controls, Controls::Joystick);
    assert_eq!(MICROSOFT_BASIC.controls, Controls::Keyboard);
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
        let start = C64::new(Roms::default()).load_program(program.prg).unwrap();
        assert_eq!(program.label_at(start), Some("start"));
        assert_eq!(program.address_of("start"), Some(start));
        assert_eq!(program.address_of("no_such_thing"), None);

        let labels: Vec<_> = program.labels().collect();
        assert_eq!(labels.len(), program.label_file.lines().count());
        assert!(labels.is_sorted());
    }
}

/// A debugger starts from these to tell code from data.
#[test]
fn routines_are_the_names_that_are_code() {
    for program in PROGRAMS {
        let routines: Vec<_> = program.routines().collect();
        let labels: Vec<_> = program.labels().collect();
        assert!(routines.iter().all(|routine| labels.contains(routine)));
        assert_eq!(routines[0].1, "start");
    }
    let is_routine = |name: &str| PELLET_EATER.routines().any(|(_, it)| it == name);
    assert!(is_routine("bank_pellets"));
    assert!(!is_routine("lives") && !is_routine("pictures"));
}

#[test]
fn variables_have_as_many_bytes_as_their_source_gives_them() {
    let size_in = |program: Program, name| {
        let mut names = program.names();
        names.find(|&(_, it, _)| it == name).unwrap().2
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
        for (address, name, size) in program.names() {
            assert_ne!(size, Some(0), "{name} at {address:04X}");
        }
    }
}
