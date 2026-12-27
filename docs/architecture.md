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
                        |
                   crates/machine    Machine trait, activity recording, flat-RAM machine
                        |
                   crates/cpu        6502 and disassembler, knows only a Bus
```

Each layer depends only on the ones below it. `crates/cpu`, `crates/machine`
and `crates/cli` come first. `crates/c64`, `crates/wasm` and `web/ui` arrive
with their milestones; see [ROADMAP.md](ROADMAP.md).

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
