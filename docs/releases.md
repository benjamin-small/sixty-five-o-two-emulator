# Releases

The project uses semantic versioning. Before 1.0, a minor version may change
the library's interface. Release notes say what changed for someone using the
project, and how to upgrade when something breaks.

Before a release, run the validation commands in `CONTRIBUTING.md` from a clean
checkout, including the full CPU test suite.

A release is a tag, such as `v0.1.0`, and its notes on GitHub. The crates are
not on crates.io, so people install from the tag.

## Not released yet

What has changed since 0.1.0. This is on the page already.

- **Sprites and bitmaps work**, and so do the tricks that depend on when a program changes
  something: using a sprite again further down, rows forced on any line, and opened borders.
  Many more C64 programs will now look right. Sound is still missing, and the page says so
  when a program plays it.
- **See the video chip at work.** In Split and Inside, **Sprites** shows all eight and
  outlines any you choose. In Inside, **Line** shows what the chip and the processor did on each
  of a line's 63 cycles, and why the processor had to wait. [A guide](sprites.md) goes through both.
- **Koi Pond**, a small program of ours that uses all this. Its [source](../roms/koi-pond) is
  there to read.
- **The NES has sound.** Press **Sound off** on the page to turn it on. It starts off on every
  visit. Deep Roots and Night Train have tunes and effects, and `emu6502 sound` writes what
  any NES program plays to a file.
- **To upgrade:** the C64's `unsupported` now has only `sound`, as nothing else is missing. If
  your code read the others, take that out.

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
