//! Pictures drawn by our own test programs, compared with the ones the VICE
//! emulator draws for the same programs. The programs' source is in `video`;
//! `scripts/vice/make-references.sh` makes the pictures.

mod common;

use std::fs;
use std::path::PathBuf;

use emu6502_c64::{Machine, C64};
use emu6502_roms::open_roms;

fn folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/video")
}

/// Our picture of the same program, at the moment it reports it is done.
fn ours(name: &str) -> Vec<u8> {
    let program = fs::read(folder().join(name).with_extension("prg")).unwrap();
    let mut c64 = C64::new(open_roms());
    c64.load_program(&program).unwrap();
    for _ in 0..10_000_000 {
        let cycle = c64.tick();
        if cycle.is_write && cycle.address == 0xD7FF {
            assert_eq!(c64.unsupported.names().count(), 0, "{name}");
            return c64.vic.picture;
        }
    }
    panic!("{name} never finished; it is at ${:04X}", c64.cpu.pc);
}

fn compare(name: &str) {
    let ours = ours(name);
    let reference = common::read(&folder().join(name).with_extension("png"));
    if let Some(difference) = common::difference(&ours, &reference) {
        let path = common::save(&format!("{name}.png"), &ours);
        panic!("{difference}. Ours: {}", path.display());
    }
}

macro_rules! pictures {
    ($($name:ident)*) => {$(
        #[test]
        fn $name() {
            compare(stringify!($name));
        }
    )*};
}

pictures! {
    bitmap blank borders edges extended forced halfway interrupt midline modes multicolor recolored
    rows scroll slowed sprites stripes text
}
