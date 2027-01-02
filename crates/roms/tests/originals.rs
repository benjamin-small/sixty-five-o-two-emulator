//! The bundled ROMs are exactly the published ones.

use sha2::{Digest, Sha256};

#[test]
fn checksums_match_the_published_files() {
    let source = include_str!("../open-roms/SOURCE.md");
    let files: [(&str, &[u8]); 3] = [
        ("kernal_generic.rom", emu6502_roms::KERNAL),
        ("basic_generic.rom", emu6502_roms::BASIC),
        ("chargen_openroms.rom", emu6502_roms::CHARACTERS),
    ];
    for (name, bytes) in files {
        let sum: String = Sha256::digest(bytes)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        let listed = source
            .lines()
            .any(|line| line.starts_with(&format!("| `{name}`")) && line.contains(&sum));
        assert!(
            listed,
            "{name} has checksum {sum}, which SOURCE.md does not list"
        );
    }
}

#[test]
fn microsofts_tools_are_as_published() {
    let source = include_str!("../ms-dos/SOURCE.md");
    for program in emu6502_roms::dos::DOS_PROGRAMS {
        if ["COUNT.EXE", "KEEPER.EXE", "CROSSING.COM"].contains(&program.name) {
            continue; // Ours.
        }
        let sum: String = Sha256::digest(program.file)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        let start = format!("| `{}`", program.name);
        let listed = source
            .lines()
            .any(|line| line.starts_with(&start) && line.contains(&sum));
        assert!(listed, "{} has checksum {sum}", program.name);
    }
}
