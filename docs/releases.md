# Releases

The project uses semantic versioning. Before 1.0, a minor version may change
the library's interface. Release notes say what changed for someone using the
project, and how to upgrade when something breaks.

Before a release, run the validation commands in `CONTRIBUTING.md` from a clean
checkout, including the full CPU test suite.

A release is a tag, such as `v0.1.0`, and its notes on GitHub. The crates are
not on crates.io, so people install from the tag.

## 0.2.0, NES sound and C64 sprites

The NES can be heard, and the C64 draws nearly everything a real one does. On both, new
panels show how the chips do it.

[Open the page](https://benjamin-small.github.io/sixty-five-o-two-emulator/) and
a game is already running. There is nothing to install.

### What's new

- **The NES has sound.** Press **Sound off** on the page to turn it on. It starts off on every
  visit. Deep Roots and Night Train now have tunes and effects of their own.
- **See how a sound is made.** The **Sound** panel, in Split and Inside, draws the wave of each of
  the chip's five voices, plays one alone, and says which routine gave it each order.
  [A guide](sound.md) explains how a few numbers become a tune.
- **Sprites and bitmaps work on the C64**, and so do the tricks that depend on when a program
  changes something: using a sprite again further down, rows forced on any line, and opened
  borders. Many more C64 programs will now look right.
- **See the video chip at work.** In Split and Inside, **Sprites** shows all eight and
  outlines any you choose. In Inside, **Line** shows what the chip and the processor did on each
  of a line's 63 cycles, and why the processor had to wait. [A guide](sprites.md) goes through both.
- **Koi Pond**, a small C64 program of ours with twelve koi from only eight sprites. Its
  [source](../roms/koi-pond) is there to read.
- **More from the command line.** `emu6502 sound` saves what an NES program plays as a file for any
  music player. In `emu6502 debug`, and in the page's console, `voices` says what the NES is
  playing, and `line` and `sprites` what the C64's video chip is doing.
  [The guide](cli.md) covers them all.

### How closely it copies the real thing

Everything 0.1.0 passed still passes. The C64's video chip now also matches VICE, another
emulator, on 144 of the 157 of VICE's own test programs that can run here. The NES's sound
chip passes the public tests of its timing, and how loud its voices are next to each other is
within 2 dB of a recording of a real one. [Testing](testing.md) has the details, and lists the programs that don't match.

### What doesn't work yet

- **No sound on the C64.** The page says so when a program plays some.
- **No light pen on the C64**, and a program that changes how the picture is drawn partway
  through a character can be a few dots out.
- **Six kinds of NES cartridge** work. The page names any other.
- **European timing for the C64, American for the NES.** Programs written for the other may run
  at the wrong speed.
- **No disks or tapes**, so a BASIC program is gone when you close the page. What
  an NES cartridge's battery would keep, your browser keeps.
- **A joystick in port 1** can act as keys in Pellet Eater, as the two share
  wires. The page only uses port 2.
- **Phones are only tested in simulation**, not on a real one.

### Upgrading from 0.1.0

If you only use the page, there is nothing to do. For the command line tool, run this again. It
needs [Rust](https://rustup.rs) 1.87 or newer:

```sh
cargo install --locked --git https://github.com/benjamin-small/sixty-five-o-two-emulator --tag v0.2.0 emu6502-cli
```

Its `--json` output has everything it had before. `trace --cycles` adds `video_chip` for a C64.

If you use the library, change the tag in your `Cargo.toml`:

```toml
emu6502-machine = { git = "https://github.com/benjamin-small/sixty-five-o-two-emulator", tag = "v0.2.0" }
```

Three things may stop your code from working, in Rust and in JavaScript:

- **The C64's `unsupported` only has `sound`.** Take out anything that reads `sprites` or `bitmap`,
  as both work now.
- **The NES has no `unsupported`**, as nothing is missing. In Rust, the type `Unsupported` is gone from
  `emu6502_nes` too.
- **`next_holds`, in each voice of the NES's sound chip, can be empty.** It is an `Option<bool>` in
  Rust, and `true`, `false` or `null` in JavaScript.

In Rust, code that builds a chip's state by naming every field has to name the new ones too.

## 0.1.0, the public beta

A 6502 processor, a small Commodore 64 and a Nintendo Entertainment System that you can
see inside, change while they run, and step through one clock cycle at a time. You can
also step backwards, an instruction at a time.

[Open the page](https://benjamin-small.github.io/sixty-five-o-two-emulator/) and
a game is already running. There is nothing to install.

### What you can do

- **Play.** Turnip Patrol, where a mole defends its turnips from aliens, and
  Pellet Eater, a maze game about a hamster and three owls. Both are our own, and
  their [source](../roms) is there to read.
- **Play on an NES too.** Deep Roots, about a mole and eight lost seeds, and Night Train,
  about the last train of the day. Both are ours.
- **See how cartridges worked.** Watch a cartridge switch parts of itself in and out, and
  look inside the parts that are hidden. [A guide](cartridges.md) explains it.
- **Write programs** in [BASIC](basic.md), adapted from the one Microsoft
  wrote for the 6502.
- **Load your own** `.prg` program or `.nes` cartridge. Files stay on your computer.
- **Look inside.** Split and Inside show the registers, code and memory as they work, and
  Inside adds the video chip and timers. Pause, then click a register, flag, variable or
  byte of memory to change it.
- **Find bugs.** Breakpoints on code or memory, with conditions; steps into,
  over and out of routines, and backwards; all 64 KB of memory as code or data;
  and the games' variables by name. [The guide](debugging.md) follows one bug from
  start to finish.
- **Use it without the page:** as [a command line tool](cli.md), a Rust library
  with no dependencies, or [from JavaScript](../crates/wasm/README.md).

### How closely it copies the real thing

The processor matches the public tests for the real chip on every clock cycle of
2,560,000 cases, undocumented instructions included. The C64's timers and memory
banking pass all 24 programs we use from Wolfgang Lorenz's suite, and our test
pictures match those the VICE emulator draws. The NES passes 114 test
programs that people wrote for the real console. [Testing](testing.md) has the details, and
says which ones we leave out.

### What doesn't work yet

- **No sound**, on either computer.
- **No sprites or bitmap graphics on the C64**, so most C64 games you load will look
  wrong or get stuck. The page says so when a program needs them.
- **Six kinds of NES cartridge** work. The page names any other.
- **European timing for the C64, American for the NES.** Programs written for the other may run
  at the wrong speed.
- **No disks or tapes**, so a BASIC program is gone when you close the page. What
  an NES cartridge's battery would keep, your browser keeps.
- **A joystick in port 1** can act as keys in Pellet Eater, as the two share
  wires. The page only uses port 2.
- **Phones are only tested in simulation**, not on a real one.

### Installing the command line tool

It needs [Rust](https://rustup.rs) 1.87 or newer:

```sh
cargo install --locked --git https://github.com/benjamin-small/sixty-five-o-two-emulator --tag v0.1.0 emu6502-cli
```

To use the library, add it to your `Cargo.toml`:

```toml
emu6502-machine = { git = "https://github.com/benjamin-small/sixty-five-o-two-emulator", tag = "v0.1.0" }
```

### What may change

The library's and the JavaScript interface's names may still change before 1.0,
and so may the form of `--json` output. Tell us what gets in your way by
[opening an issue](https://github.com/benjamin-small/sixty-five-o-two-emulator/issues).
