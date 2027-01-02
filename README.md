# sixty-five-o-two-emulator

[![CI](https://github.com/benjamin-small/sixty-five-o-two-emulator/actions/workflows/ci.yml/badge.svg)](https://github.com/benjamin-small/sixty-five-o-two-emulator/actions/workflows/ci.yml)

This is a 6502 emulator you can see inside. The 6502 is the processor that ran
the Commodore 64, the Apple II and the NES. This project provides a Rust
library that imitates it one clock cycle at a time, with every register, flag
and byte of memory open to read and change while it runs.

**[Play with it in your browser](https://benjamin-small.github.io/sixty-five-o-two-emulator/).**
You land on a game already running on an emulated Commodore 64. Slow it down
until you are watching the processor think, one clock cycle at a time. Or choose a
game for the Nintendo Entertainment System, and watch the cartridge switch
parts of itself in and out.

![Turnip Patrol, in which a mole defends its turnips from aliens](docs/turnip-patrol.png)

That is Turnip Patrol, our own C64 game. The page also has:

- **Pellet Eater**, a C64 maze game about a hamster and three owls
- **Koi Pond**, a C64 picture that moves, with twelve koi from only eight sprites
- **[BASIC](docs/basic.md)**, for writing C64 programs of your own
- **Deep Roots**, an NES game whose world is four times bigger than the console has room for
- **Night Train**, an NES game whose cartridge counts lines to split the picture in five
- **Stained Glass**, an NES picture with an organ, which shows what the largest of Nintendo's cartridge chips adds

New to all this? Press **Learn** on the page. The first lesson takes about five minutes. You stop a
running game, and watch the processor do one thing.

The [source of them all](roms) is there to read. [The hardware inside a
cartridge](docs/cartridges.md) explains what the NES games are up to, and
[How the NES makes sound](docs/sound.md) how they play. [The C64's sound chip](docs/sound-c64.md) has
a guide too, which you follow by typing in BASIC.

**Status: public beta.** The processor works and matches the real chip on every
clock cycle of 2.5 million public test cases. The Commodore 64 draws nearly everything a
real one does: characters, bitmaps and sprites, and the tricks programs play with them. The
NES draws everything, for seventeen kinds of cartridge. Both play sound: press **Sound off**
on the page, or save it as a file with `emu6502 sound`. You
can use all of it on the web page, from the command line, or from Rust or JavaScript. See
the [roadmap](docs/ROADMAP.md).

**New: programs for MS-DOS.** The web page and `emu6502` also run DOS programs, on a 386 checked against a real one. Small
games run, without sound, and one of them is [ours](roms/keepers-light). Open your own from the page's list of programs. Both can
debug them too. See [Programs for DOS](docs/dos.md).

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

An NES is made from a cartridge, and can tell you what that has in view:

```rust
use emu6502_nes::{cartridge::Cartridge, machine::Machine, Nes};

let cartridge = Cartridge::from_file(emu6502_roms::DEEP_ROOTS.file).unwrap();
let mut nes = Nes::new(cartridge);
nes.run_frame(|_| false);

for window in nes.program_windows() {
    println!("{:04X}: bank {}", window.start, window.bank);
}
```

From JavaScript, [`crates/wasm`](crates/wasm) gives the same access, and [`crates/wasm-pc`](crates/wasm-pc) to a PC. On the web
page, the running machine is called `c64`, `nes` or `pc` in the browser's developer console,
and the Inside view shows and changes registers and memory without any code.
The page also has [a console of its own](docs/console.md), where you can type
`poke lives 9` in the middle of a game. To see what Inside can do, follow
[a bug from start to finish](docs/debugging.md).

## How it fits together

| Folder | What it is |
|---|---|
| `crates/cpu` | The 6502 itself, and a disassembler |
| `crates/machine` | The interface apps use to run, inspect and edit a machine |
| `crates/c64` | The Commodore 64: video chip, timers, keyboard, joysticks |
| `crates/nes` | The NES: video chip, controllers, and the hardware in cartridges |
| `crates/facts` | What each instruction, flag, register, address and cartridge board is for, in plain words |
| `crates/lessons` | Lessons to take on a running game, and how to tell that a step is done |
| `crates/x86` | A 386, the processor of a PC, and a disassembler |
| `crates/pc` | A PC that runs DOS programs: memory, a screen, keys, a timer, DOS, files, and a debugger |
| `crates/roms` | The free system ROMs the C64 starts with, our games, BASIC, and some DOS programs |
| `roms` | The source of the games and BASIC, in 6502 assembly, and of two DOS programs |
| `crates/cli` | `emu6502`, the command line tool |
| `crates/wasm` | The C64 and the NES for JavaScript, compiled to WebAssembly |
| `crates/wasm-pc` | The PC for JavaScript, as a download of its own |
| `crates/js` | What both of those need to pass things to JavaScript |
| `web/ui` | The web page |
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

- [Finding a bug on the page](docs/debugging.md)
- [Watching a sprite take its time](docs/sprites.md)
- [The hardware inside a cartridge](docs/cartridges.md)
- [How the NES makes sound](docs/sound.md), and [how the C64 does](docs/sound-c64.md)
- [Writing programs in BASIC](docs/basic.md)
- [Programs for DOS](docs/dos.md)
- [Writing an explanation](docs/explanations.md), such as what a flag is for
- [Writing a lesson](docs/lessons.md)
- [Command line tool](docs/cli.md)
- [JavaScript API](crates/wasm/README.md)
- [The web page](web/ui/README.md)
- [Architecture](docs/architecture.md)
- [Roadmap, and what we can legally bundle](docs/ROADMAP.md)
- [Testing](docs/testing.md)
- [Configuration](docs/configuration.md)
- [Releases](docs/releases.md)

## License

MIT. See [LICENSE](LICENSE). The files in `crates/roms/open-roms` come from the
MEGA65 Open ROMs project and are under the LGPL; their license is beside them.
BASIC, in `roms/basic` and `crates/roms/basic`, is adapted from Microsoft's
[BASIC-M6502](https://github.com/microsoft/BASIC-M6502), Copyright (c) Microsoft
Corporation, also under the MIT license. So are the DOS tools in `crates/roms/ms-dos`, from Microsoft's
[MS-DOS](https://github.com/microsoft/MS-DOS) repository. This project isn't connected with
Commodore, Microsoft or Nintendo.
