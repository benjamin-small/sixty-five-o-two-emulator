//! What a program picker or a debugger needs to know about bundled programs.

use emu6502_c64::{Roms, C64};
use emu6502_roms::{PELLET_EATER, PROGRAMS};

#[test]
fn every_program_can_be_shown_and_loaded() {
    assert!(PROGRAMS.contains(&PELLET_EATER));
    for program in PROGRAMS {
        assert!(!program.name.is_empty() && !program.description.is_empty());
        assert!(program
            .id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c == '-'));
        C64::new(Roms::default()).load_program(program.prg).unwrap();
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
