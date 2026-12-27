//! How fast the emulator runs compared with a real Commodore 64.
//!
//! ```sh
//! cargo run --release -p emu6502-machine --example speed
//! ```

use std::time::Instant;

use emu6502_machine::{FlatMachine, Machine};

/// A European (PAL) C64's clock, in cycles per second.
const C64: f64 = 985_248.0;
const CYCLES: u64 = 50_000_000;

fn main() {
    for recording in [true, false] {
        // Fill a page of memory with a changing value, forever.
        let program = [0xE8, 0x8A, 0x9D, 0x00, 0x02, 0x4C, 0x00, 0x06];
        let mut machine = FlatMachine::with_program(0x0600, &program).expect("it fits");
        machine.activity.enabled = recording;

        let start = Instant::now();
        machine.run_cycles(CYCLES);
        let speed = CYCLES as f64 / start.elapsed().as_secs_f64();
        println!(
            "recording {}: {:.0} million cycles per second, {:.0} times a real C64",
            if recording { "on " } else { "off" },
            speed / 1e6,
            speed / C64
        );
    }
}
