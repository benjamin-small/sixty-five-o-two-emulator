//! Wolfgang Lorenz's C64 test suite: the parts about the timer chips, memory
//! banking and the processor's timing. Download it first with
//! `scripts/fetch-test-suites.sh`, then run:
//!
//! ```sh
//! cargo test --release -p emu6502-c64 --test lorenz -- --ignored
//! ```

use std::path::PathBuf;
use std::{env, fs};

use emu6502_c64::{Machine, Roms, C64};
use emu6502_roms::open_roms;

/// Each program reports its result by writing here: 0 for a pass.
const RESULT: u16 = 0xD7FF;
const CYCLE_LIMIT: u64 = 500_000_000;

fn folder() -> PathBuf {
    env::var_os("EMU6502_TEST_SUITES").map_or_else(
        || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.cache/test-suites"),
        PathBuf::from,
    )
}

/// The suite was written for Commodore's own ROMs, and four of its programs
/// depend on bytes in them. We can't ship those, so this puts stand-ins in the
/// places the programs' source code points to.
fn put_stand_ins(roms: &mut Roms) {
    let put = |rom: &mut Option<Vec<u8>>, at: usize, bytes: &[u8]| {
        rom.as_mut().unwrap()[at..at + bytes.len()].copy_from_slice(bytes);
    };
    // `mmu` checks the first byte of the KERNAL.
    put(&mut roms.kernal, 0x0000, &[0x85]);
    // `mmufetch` switches a ROM in partway through its code, and expects the
    // ROM to switch itself out again: STA $01.
    let switch_out = [0x85, 0x01];
    put(&mut roms.basic, 0x04E1, &switch_out);
    put(&mut roms.basic, 0x182A, &switch_out);
    put(&mut roms.kernal, 0x0A79, &switch_out);
    put(&mut roms.kernal, 0x1D27, &switch_out);
    put(&mut roms.characters, 0x0402, &switch_out);
    // `cia2ta` and `cia2tb` count the cycles from an NMI to their own handler,
    // so the KERNAL has to get there as fast as Commodore's: SEI, JMP ($0318).
    let kernal = roms.kernal.as_ref().unwrap();
    let nmi = u16::from_le_bytes([kernal[0x1FFA], kernal[0x1FFB]]) as usize - 0xE000;
    put(&mut roms.kernal, nmi, &[0x78, 0x6C, 0x18, 0x03]);
}

/// Run one program. Returns its screen if it did not pass.
fn run(name: &str) -> Result<(), String> {
    let path = folder().join("lorenz").join(name).with_extension("prg");
    let program = fs::read(&path)
        .unwrap_or_else(|error| panic!("{}: {error}. Download it first.", path.display()));
    let mut c64 = C64::new(open_roms());
    c64.activity.enabled = false;
    c64.load_program(&program).unwrap();
    put_stand_ins(&mut c64.roms);
    for _ in 0..CYCLE_LIMIT {
        let cycle = c64.tick();
        if cycle.is_write && cycle.address == RESULT {
            return match cycle.value {
                0 => Ok(()),
                _ => Err(c64.text().join("\n")),
            };
        }
    }
    let text = c64.text().join("\n");
    Err(format!("no result at ${:04X}\n{text}", c64.cpu.pc))
}

macro_rules! programs {
    ($($name:ident)*) => {$(
        #[test]
        #[ignore = "needs scripts/fetch-test-suites.sh"]
        fn $name() {
            if let Err(screen) = run(stringify!($name)) {
                panic!("failed:\n{screen}");
            }
        }
    )*};
}

programs! {
    cia1pb6 cia1pb7 cia1ta cia1tab cia1tb cia1tb123 cia2pb6 cia2pb7 cia2ta cia2tb
    cia2tb123 cntdef cnto2 cpuport cputiming flipos icr01 imr irq loadth mmu
    mmufetch nmi oneshot
}
