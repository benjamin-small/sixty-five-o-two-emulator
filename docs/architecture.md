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

Each layer depends only on the ones below it.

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

## The debugger

`Debugger`, in `crates/machine`, runs any machine for you and pauses for a
reason: at an instruction, when a byte is read, written or changed, or once a
step is finished. The page, its console and `emu6502 debug` all use it, so they
all pause by the same rules. The machine itself knows nothing about it.

It keeps a list of the calls and interrupts that haven't returned yet. The stack
can't provide that, as it holds bytes with no note of who put them there. It is
how a step over a routine knows when that routine is done, even in BASIC, which
leaves things on the stack for its caller. Run the machine in some other way,
and the debugger doesn't hear of the calls made meanwhile.

It also keeps a map of which bytes are code. Nothing in memory says so: a table
of numbers read as instructions looks like odd code. The map starts from places
known to be code, such as where interrupts go and whatever has already run, and
follows every jump, call and branch from there. The rest is data. For our own
programs, the assembler says which names are code and which are data, and tests
compare the map with the assembler's own answers.

To go back, `History` keeps copies of the machine as it runs: one for each second,
and one after each key or change from outside. The same start always gives the
same result, so running the last copy from before a moment gets to exactly that
moment. An app says when it has changed the machine, as that wouldn't happen
again by itself. Copies leave out the activity counts, which are most of a
machine's size. The oldest go once there are 120, or however many an app allows.

## The web page

`crates/wasm` turns the C64 into a JavaScript class. It copies each chip's state
out as a plain object and puts changes back. If the library gains a field that
JavaScript can't see, the build fails.

The page in `web/ui` uses only that class. One object, `Machine` in
`src/lib/machine.svelte.ts`, owns the running C64. On each screen refresh it
works out how many cycles are due from the time that has passed, runs them, and
tells the panels to redraw. Panels read from it and keep no machine state of
their own, so a new panel or view can't get out of step.

The page has three views: Play, Split and Inside. Each is only a list, in
`src/lib/views.ts`, of which panels go where. `Page` in `src/lib/page.svelte.ts`
holds what someone has chosen to look at, and keeps the address in step, so
that `#view=inside&program=pellet-eater` opens there. Changing the view never
touches the C64. Things that move, such as the memory map, redraw on every
refresh. Panels meant for reading change at most four times a second at full
speed, and at once when paused.

The console is a drawer under any view. Its commands, in `src/lib/console.ts`,
are plain functions that use `Machine` as the panels do and return tables.

A step over or out of a routine can take long, or never finish. `Machine` runs a
little of it at once, which is enough for most. The rest runs as the page
refreshes, so that the page never freezes and Pause always works.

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
