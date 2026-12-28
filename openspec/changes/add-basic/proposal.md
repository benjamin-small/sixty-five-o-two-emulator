# Proposal

## Why

The public beta needs a way for people to write their own programs, not only play
ours. The C64 prompt we have can't do it: its free BASIC is unfinished, and
`PRINT 2+2` answers `?NOT IMPLEMENTED ERROR`. Microsoft published the source of
its 1978 BASIC in 2025 under the MIT license, so we can bundle one that works.

## What Changes

- Add **BASIC**, adapted from Microsoft's
  [BASIC-M6502](https://github.com/microsoft/BASIC-M6502), as a third program
  beside the two games. It loads into memory like any other program.
- Rewrite its source in the assembler syntax our games use, keeping Microsoft's
  comments, so people can read it and watch it run by name.
- Start with a two-line program already in memory, so that typing `RUN` is enough
  to see something.
- Let each bundled program say whether it wants a joystick or the keyboard, so
  that BASIC opens ready for typing.
- Let people type on a phone. Today a touch screen has only a joystick.
- Add a guide with programs to try, and what to watch the processor do meanwhile.

The web page still opens on Pellet Eater.

![A sketch: a two-line program on the left, and the maze it draws on the right](sketch.png)

The picture is from a throwaway build running on the emulator. The real one will
have its own opening message.

### What works, and what won't

The throwaway build ran everything we typed: numbers to nine digits, text,
arrays, loops, `GOSUB`, `INPUT`, `GET`, `DATA`, functions, the clock, `PEEK` and
`POKE`, `SYS`, editing a line on screen, and stopping and continuing.

- **No saving or loading.** `LOAD`, `SAVE`, `VERIFY`, `OPEN` and `CLOSE` need
  drives we don't emulate, so they say so. A program is lost when the page
  closes, restarts or changes to something else.
- **No commands for graphics or sound.** The C64's own BASIC had none either;
  people used `POKE`. Sprites and sound also wait for milestone 5.
- **About 29K for programs.** A C64 with its own BASIC has 38K, because that
  BASIC sits in a ROM out of the way. Ours can't: the free system software needs
  its own BASIC to stay there.

Out of scope: keeping programs between visits, opening a BASIC `.prg` file,
disks, an editor outside the C64's screen, and lessons.

## Capabilities

### New Capabilities

- `basic`: what the bundled BASIC does, and what it says when it can't.

### Modified Capabilities

- `bundled-roms`: programs adapted from someone else's source, and which controls
  a program wants.
- `web-page`: opens each program with the controls it wants, and accepts typing on
  a touch screen.

## Impact

- New: `roms/basic` (source, license and guide to it), `crates/roms/basic` (the
  built file, its names and the license), `docs/basic.md`.
- `crates/roms`: `Program` gains a public field for its controls. Code that builds
  a `Program` itself must fill it in. Reading one is unaffected.
- `crates/wasm` passes that field on. The page's keyboard code and touch controls
  change. The page downloads about 9K more, before compression.
- The emulated hardware and the other library crates don't change.
- The source is long: about 4,600 lines of code, nearly all of it Microsoft's.
- `add-c64-core`, `add-web-page` and `add-turnip-patrol` are built but still open.
  They should be archived before this one, as it adds to their specs.
