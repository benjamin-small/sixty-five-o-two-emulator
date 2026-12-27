# Architecture

This project is a 6502 emulator **library** with apps built on top of it. The
web page is the app that matters most, but nothing in the library knows it
exists.

```
web/ui (Svelte)     crates/cli        later: Mac/Windows window
      |                 |                      |
crates/wasm             |                      |
      +-----------------+----------------------+
                        |
                   crates/c64        VIC-II video, CIA timers/input, memory banking
                        |            (crates/roms: the bundled ROMs and games)
                        |
                   crates/machine    Machine trait, activity recording, flat-RAM machine
                        |
                   crates/cpu        6502 and disassembler, knows only a Bus
```

Each layer depends only on the ones below it. `crates/wasm` and `web/ui` arrive
with their milestone; see [ROADMAP.md](ROADMAP.md).

## Inside the C64

Each tick runs the parts in the same order: the video chip, the two timer
chips, the processor's IRQ, NMI and RDY lines, then the processor. The video
chip draws 8 pixels per tick, so a paused machine shows a half-drawn picture.

The C64 needs no ROMs of its own. An app hands them to `C64::new`: the free ones
from `crates/roms`, or files the user supplied. They are in a crate of their own
because they have a different license.

Every chip is a public field: `c64.vic`, `c64.cia1`, `c64.cia2`, `c64.port` for
the memory banking, `c64.keyboard` and the two joysticks. `c64.unsupported`
lists what a program used that isn't emulated yet.

## Rules

**Open to apps.** Everything inside is readable and changeable between clock
cycles: registers, flags, memory, the instruction in progress, bus and
interrupt lines, and each chip's registers and counters. If a debugger might
want it, it is public and documented. Our own apps get no private access.

**The library never reaches out.** The library crates don't open files, read
the clock, start threads or call the browser. Apps do that and pass the data
in. The crates are `no_std`, so the compiler enforces this. It limits what the
library can do on its own, not what apps can see or touch.

**Usability over speed.** Prefer plain structs and clear names to clever
optimization. The one speed requirement is comfortably holding real time in
the browser.

**Deterministic.** The same start state, inputs and edits always give the same
result.

**Looking is safe, changing is deliberate.** `peek` and `poke` reach memory
directly, without the side effects real reads and writes have on some chips.
`bus_read` and `bus_write` are there when an app wants those side effects.

**One opcode table.** The CPU and the disassembler read the same table, so
they cannot disagree.

**Apps get equal access.** The WebAssembly and command line layers pass the
whole interface through. JavaScript and scripts can do what Rust code can.
