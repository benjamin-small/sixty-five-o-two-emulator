//! How fast the C64 runs, compared with a real one.
//!
//! ```sh
//! cargo run --release -p emu6502-c64 --example speed
//! ```

use std::time::Instant;

use emu6502_c64::{Machine, C64, CYCLES_PER_SECOND};
use emu6502_roms::open_roms;

fn main() {
    let mut c64 = C64::new(open_roms());
    c64.wait_for_prompt();
    for recording in [true, false] {
        c64.activity.enabled = recording;
        let started = Instant::now();
        c64.run_cycles(CYCLES_PER_SECOND * 50);
        let times = 50.0 / started.elapsed().as_secs_f64();
        let label = if recording { "on" } else { "off" };
        println!("activity recording {label}: {times:.0} times a real C64");
    }
}
