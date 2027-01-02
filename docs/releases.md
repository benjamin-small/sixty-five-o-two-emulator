# Releases

The project uses semantic versioning. Before 1.0, a minor version may change
the library's interface. Release notes say what changed for someone using the
project, and how to upgrade when something breaks.

Before a release, run the validation commands in `CONTRIBUTING.md` from a clean
checkout, including the full CPU test suite.

A release is a tag, such as `v0.1.0`, and its notes on GitHub. The crates are
not on crates.io, so people install from the tag.

## 0.5.0, graphs, names of your own, and DOS programs on the page

See any routine as a picture of where it can go, write down what you work out about a program, and
run and debug DOS programs in the browser.

[Open the page](https://benjamin-small.github.io/sixty-five-o-two-emulator/) and
a game is already running. There is nothing to install.

### Find your way in a program

- **See how a routine branches.** **Graph**, beside **Code** in Split and Inside, draws a routine as blocks, with lines
  for where the processor can go next: green if it jumps, red if it goes on. Press Space to change between
  the two. Breakpoints and the line that runs next are in both.
- **Name things, and write about them.** Press **N** on a line of code to name it, or **;** to write a comment. Your
  name then shows wherever that address does. This is how you make sense of a program that came without names.
- **They are there the next time.** Your browser keeps them for each file, and they aren't sent anywhere. You can also
  save them to a text file, to keep or to give to someone else.

[The guide](debugging.md) shows both, on a game of ours and on a small program without names.

### DOS programs in the browser

- **Keeper's Light**, our game about a lighthouse, now plays [on the page](https://benjamin-small.github.io/sixty-five-o-two-emulator/#program=keepers-light),
  with a keyboard or by touch. Microsoft's own assembler, linker and three more of its tools are there too.
- **Open your own**: a program with the files it needs, or its whole folder. They stay on your computer.
- **Choose how fast the PC is.** There are four speeds, as old games often count on a slow one.
- **Download what a program saved.** The page lists the files that it made or changed.
- **Look inside one.** Split and Inside work for DOS programs too: breakpoints, steps forwards and back, registers and
  memory that you can change, and the console. **Requests** lists in words what the program asked DOS for, and can
  pause right before it asks that again.

[Programs for DOS](dos.md) is the guide. In it, you find out [why a boat turns](dos.md#debug-it-on-the-web-page) in
Keeper's Light.

### More from the command line and from code

- In `emu6502 debug`, and in the page's console, `blocks` prints a routine's graph, and `name` and `note` write
  names and comments. `emu6502 debug --names` starts with a file of them, such as one that the page saved.
- Rust and JavaScript can do all of this too. For JavaScript, the PC has a JavaScript package of its own, in
  [`crates/wasm-pc`](../crates/wasm-pc/README.md).

### What doesn't work yet

- **For DOS programs there is no graph**, list of routines or source yet, and you can't name things in them.
- **DOS programs have no sound or mouse**, and 32-bit ones, such as most large games from 1993 on, don't run.
- **No light gun on the NES.** *Duck Hunt* starts, but can't be played.
- **Other kinds of NES cartridge** than the sixteen that run, such as the MMC5. The page names any that it can't run.
- **On a slow computer**, an NES's sound can have short gaps while you are in Inside.
- **Only the older of the C64's two sound chips**, the 6581. Music written for the newer one, the
  8580, can sound different.
- **No light pen on the C64**, and a program that changes how the picture is drawn partway
  through a character can be a few dots out.
- **European timing for the C64, American for the NES.** Programs written for the other may run
  at the wrong speed.
- **No disks or tapes**, so a BASIC program is gone when you close the page. What
  an NES cartridge's battery would keep, your browser keeps.
- **A joystick in port 1** can act as keys in Pellet Eater, as the two share
  wires. The page only uses port 2.
- **Phones are only tested in simulation**, not on a real one. Nor has anyone tried the page with a
  screen reader.

### Upgrading from 0.4.0

If you only use the page, there is nothing to do. For the command line tool, run this again. It
needs [Rust](https://rustup.rs) 1.87 or newer:

```sh
cargo install --locked --git https://github.com/benjamin-small/sixty-five-o-two-emulator --tag v0.5.0 emu6502-cli
```

What it did before, it still does in the same way, and its `--json` output has not changed.

If you use the library, change the tag in your `Cargo.toml`:

```toml
emu6502-machine = { git = "https://github.com/benjamin-small/sixty-five-o-two-emulator", tag = "v0.5.0" }
```

One thing may stop your code from working. In Rust, code that builds one of these by naming every field has to name
the new ones too: `CodeMap` has `known_places`, and for the PC, `Call` has `frame`, `Moment` has `asked` and `ran`, and
`DosProgram` has `id` and `title`. What JavaScript had before is unchanged.

## 0.4.0, a debugger that explains itself, and DOS programs

Split and Inside now look and work like a real debugger, and nearly everything in them says what it is when
you point at it. Ten more kinds of NES cartridge run. On the command line, so do small programs for MS-DOS.

[Open the page](https://benjamin-small.github.io/sixty-five-o-two-emulator/) and
a game is already running. There is nothing to install.

### What's new on the page

- **Point at something, and it says what it is.** Instructions, flags, registers, addresses, cartridge
  boards and the debugger's own words: 359 explanations, with what is true at that moment. Press **?** for
  all of it, or hold a finger on something on a phone. The **Look up** tab lists them all, and finds
  addresses such as `$D011` too.
- **One window that reads like a debugger.** Code, registers, stack, memory and the screen are in view together
  in Inside. Under the code it says what the next instruction will do, before it does it.
- **Our programs' own source, beside the machine code.** Choose a line in either, and the other shows the same
  place. Breakpoints work in both.
- **What uses this?** Press **X** on a line for the instructions that call, read or change what it names.
- **Arrange it your way.** Drag the edges between panes, fold them, or move them somewhere else. Your browser
  remembers. **Put panes back** undoes it all.

[The guide](debugging.md) follows one bug from start to finish with all of this.

### Ten more kinds of NES cartridge

Sixteen kinds now run. New are mappers 9, 10, 11, 66, 71, 118, 119 and 206, and both kinds of
34. They include the chip in *Punch-Out!!*, which the picture itself switches while it is drawn.
[The cartridge guide](cartridges.md) explains each.

### Programs for DOS, on the command line

- **`emu6502` runs programs for MS-DOS**, on a 386 with a screen, a keyboard and a timer. Try **Keeper's
  Light**, a game of ours about a lighthouse, or assemble a program of your own with Microsoft's MASM.
- **You can debug them too**: breakpoints, stepping backwards, and a list of everything a program asks
  DOS for.
- **Your files are safe.** A program only gets a copy of the folder you name.

[Programs for DOS](dos.md) is the guide. They don't run on the web page yet.

### More from the command line and the console

- `emu6502 explain` says what the page's cards say: `emu6502 explain lda`, or `emu6502 explain '$D011'`.
- In `emu6502 debug`, and in the page's console, `next` says what the next instruction will do, `uses` what
  names an address, and `source` shows the source of our programs.
- From code, Rust can do all of this, and JavaScript all but show source and run DOS programs. The explanations
  are in a new crate, `emu6502-facts`. The PC is in `emu6502-x86` and `emu6502-pc`.

### How closely it copies the real thing

Everything 0.3.0 passed still passes. The 386 matches a real one in 1,758,671 recorded cases, with 29
others left out. Six of the ten new kinds of cartridge pass a test that was written for real ones. We found
none for the other four, NINA-001, Camerica, DxROM and TQROM, so those follow published descriptions. What the
explanations say about bytes, cycles and flags isn't typed in. It comes from running each instruction.
[Testing](testing.md) has the details.

### What doesn't work yet

- **No light gun on the NES.** *Duck Hunt* starts, but can't be played.
- **Other kinds of NES cartridge**, such as the MMC5. The page names any that it can't run.
- **DOS programs have no sound or mouse**, and 32-bit ones, such as most large games from 1993 on, stop.
- **Only the older of the C64's two sound chips**, the 6581. Music written for the newer one, the
  8580, can sound different.
- **No light pen on the C64**, and a program that changes how the picture is drawn partway
  through a character can be a few dots out.
- **European timing for the C64, American for the NES.** Programs written for the other may run
  at the wrong speed.
- **No disks or tapes**, so a BASIC program is gone when you close the page. What
  an NES cartridge's battery would keep, your browser keeps.
- **A joystick in port 1** can act as keys in Pellet Eater, as the two share
  wires. The page only uses port 2.
- **Phones are only tested in simulation**, not on a real one. Nor has anyone tried the explanations with a
  screen reader.

### Upgrading from 0.3.0

If you only use the page, there is nothing to do. For the command line tool, run this again. It
needs [Rust](https://rustup.rs) 1.87 or newer:

```sh
cargo install --locked --git https://github.com/benjamin-small/sixty-five-o-two-emulator --tag v0.4.0 emu6502-cli
```

Two things differ in what it does:

- **`trace`, `disasm` and `debug` say which bank an address is in**, for an NES cartridge that switches them:
  `3:E000`, where it was `E000`. With `--json`, `address` is as it was, and there is a new `bank`.
- **A file that ends in `.com` or `.exe` is a DOS program.** If yours holds 6502 code, give it another name.

If you use the library, change the tag in your `Cargo.toml`:

```toml
emu6502-machine = { git = "https://github.com/benjamin-small/sixty-five-o-two-emulator", tag = "v0.4.0" }
```

These are all about the NES, and may stop your code from working:

- **`Board` has ten new kinds, and `Mirroring` has `Chosen`.** In Rust, a `match` on either has to handle them. In
  JavaScript, `kind` and `mirroring` can have these new values.
- **Some areas of memory have new names**, if you look for them by name. "Sound and controllers" is now "Sound, sprites and
  controllers", and "Nothing" is "Nothing in this cartridge". There is a new one, "Cartridge memory
  switched off".
- **In Rust, `Cartridge::write` returns each window as it was and as it is**, where the first was only
  the number of its old bank. For that number, use `.0.bank`.
- **In Rust, code that builds `Nes` or `Switch` by naming every field** has to name the new ones too.

## 0.3.0, C64 sound

The C64 can be heard too, and you can see how its sound chip does it: three voices, notes that
rise and fade by themselves, and a filter.

[Open the page](https://benjamin-small.github.io/sixty-five-o-two-emulator/) and
a game is already running. There is nothing to install.

### What's new

- **The C64 has sound.** Press **Sound off** on the page to turn it on. It starts off on every
  visit. Programs you load yourself, and BASIC, can play too.
- **Our C64 programs have sounds of their own.** Turnip Patrol's beat quickens as you shoot aliens.
  In Pellet Eater you can hear how full your cheeks are. Koi Pond has a tune that slowly gets
  brighter and darker.
- **See how a note is made.** On a C64, the **Sound** panel in Split and Inside draws each voice's wave,
  how its note rises and fades, and what the filter lets through. As on the NES, it plays one voice
  alone and says which routine gave the chip each order.
  [A guide](sound-c64.md) starts with a note that you type yourself in BASIC.
- **More from the command line.** `emu6502 sound` now saves what a C64 program plays, as it did for the
  NES. `voices` in `emu6502 debug`, and `voices` and `writes` in the page's console, work on a C64 too.
  [The guide](cli.md) covers them.

### What's fixed

- `emu6502 screen --png` and `emu6502 sound --wav` no longer save over a ROM file you gave them, or
  over the program by another of its names.

### How closely it copies the real thing

The C64's sound chip passes 100 of VICE's 102 test programs for it. The other two are about a newer
version of the chip. Its four waves are as loud next to each other as in VICE, to within 1 dB. No two
C64s have quite the same filter, so ours is in the middle of what people have measured.
[Testing](testing.md) has the details.

### What doesn't work yet

- **Only the older of the C64's two sound chips**, the 6581. Music written for the newer one, the
  8580, can sound different.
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

### Upgrading from 0.2.0

If you only use the page, there is nothing to do. For the command line tool, run this again. It
needs [Rust](https://rustup.rs) 1.87 or newer:

```sh
cargo install --locked --git https://github.com/benjamin-small/sixty-five-o-two-emulator --tag v0.3.0 emu6502-cli
```

Its `--json` output has not changed.

If you use the library, change the tag in your `Cargo.toml`:

```toml
emu6502-machine = { git = "https://github.com/benjamin-small/sixty-five-o-two-emulator", tag = "v0.3.0" }
```

These may stop your code from working:

- **The C64 has no `unsupported`**, in Rust or in JavaScript, as sound was the last thing in it. Take
  out anything that reads it. In JavaScript, giving it to `change` is now an error, so take it out of any
  state you saved with 0.2.0. In Rust, the type `Unsupported` is gone from `emu6502_c64` too.
- **In Rust, `C64` is no longer a `Bus`.** To read or write as a program does, call `bus_read` and
  `bus_write`, from `Machine`. They were there before, and work on every machine.
- **In Rust, code that builds `C64`, `Sid` or `Sound` by naming every field** has to name the new ones
  too.

A C64 also takes a third to a half longer to run, as its sound chip works whether or not anyone listens.
It still runs many times faster than a real one.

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
