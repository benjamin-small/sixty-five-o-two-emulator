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
