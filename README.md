# sixty-five-o-two-emulator

[![CI](https://github.com/benjamin-small/sixty-five-o-two-emulator/actions/workflows/ci.yml/badge.svg)](https://github.com/benjamin-small/sixty-five-o-two-emulator/actions/workflows/ci.yml)

This is a 6502 emulator you can see inside. The 6502 is the processor that ran
the Commodore 64, the Apple II and the NES. This project provides a Rust
library that imitates it one clock cycle at a time, with every register, flag
and byte of memory open to read and change while it runs.

It is built for learning and playing. The goal is a web page where you land on
a game already running on an emulated Commodore 64, then slow it down until
you are watching the processor think.

![Pellet Eater, a maze game about a hamster and three owls](crates/roms/tests/pellet-eater.png)

That is Pellet Eater, our own C64 game. Its
[source](roms/pellet-eater) is written to be read.

**Status: early.** The processor works and matches the real chip on every
clock cycle of 2.5 million public test cases. The Commodore 64 starts up, draws
text and character graphics, and runs simple programs; sprites, bitmap graphics
and sound are still to come. You can use both from Rust or the command line.
There is no web page yet, so no way to play live here; see the
[roadmap](docs/ROADMAP.md).

## Getting started

Requires Rust 1.87 or newer.

```sh
git clone https://github.com/benjamin-small/sixty-five-o-two-emulator
cd sixty-five-o-two-emulator
cargo run -p emu6502-cli -- run examples/fibonacci.prg
cargo run -p emu6502-cli -- debug examples/fibonacci.prg
```

The second command opens a prompt where you can step through the program and
change anything as it runs. To see a C64 program's screen, use
`emu6502 screen`. [docs/cli.md](docs/cli.md) covers the rest.

## Using the library

```rust
use emu6502_machine::{FlatMachine, Machine};

// LDA #$05, then STA $10
let mut machine = FlatMachine::with_program(0x0600, &[0xA9, 0x05, 0x85, 0x10])?;

machine.step_instruction();
assert_eq!(machine.cpu.a, 5);

machine.cpu.a = 42; // reach in and change it
machine.step_instruction();
assert_eq!(machine.peek(0x10), 42);
```

Call `machine.tick()` instead to move one clock cycle at a time. It returns
what happened on the bus. `machine.cpu.current` shows the instruction in
progress, and `machine.cpu.next_access()` says what the next cycle will do.

The Commodore 64 works the same way, with a screen and a keyboard added:

```rust
use emu6502_c64::{Key, Machine, C64};

let mut c64 = C64::new(emu6502_roms::open_roms());
c64.wait_for_prompt();

c64.keyboard.press(Key::A);
for _ in 0..3 {
    c64.run_frame(|_| false);
}
c64.keyboard.release(Key::A);

let screen = c64.screen().unwrap(); // 384 by 272 color numbers
let border = &mut c64.vic.registers[0x20]; // change a chip directly
*border = 2;
```

## How it fits together

| Folder | What it is |
|---|---|
| `crates/cpu` | The 6502 itself, and a disassembler |
| `crates/machine` | The interface apps use to run, inspect and edit a machine |
| `crates/c64` | The Commodore 64: video chip, timers, keyboard, joysticks |
| `crates/roms` | The free system ROMs the C64 starts with, and our games |
| `roms` | The games' source, in 6502 assembly |
| `crates/cli` | `emu6502`, the command line tool |
| `openspec` | What the project must do, and changes in progress |

The library never opens files, reads the clock or talks to a browser. Apps do
that, which is how one library can serve a web page, a terminal and a desktop
window. [docs/architecture.md](docs/architecture.md) has the rules.

## Contributing, with or without an agent

Changes start as a short proposal in `openspec/changes`, written in plain
Markdown. The repository includes [OpenSpec](https://github.com/Fission-AI/OpenSpec)
skills for Claude Code and Codex, and `AGENTS.md` for any other coding agent.
Start with [CONTRIBUTING.md](CONTRIBUTING.md).

## More

- [Command line tool](docs/cli.md)
- [Architecture](docs/architecture.md)
- [Roadmap, and what we can legally bundle](docs/ROADMAP.md)
- [Testing](docs/testing.md)
- [Configuration](docs/configuration.md)
- [Releases](docs/releases.md)

## License

MIT. See [LICENSE](LICENSE). The files in `crates/roms/open-roms` come from the
MEGA65 Open ROMs project and are under the LGPL; their license is beside them.
