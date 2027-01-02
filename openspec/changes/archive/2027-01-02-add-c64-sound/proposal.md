# Proposal

## Why

Sound is the last big part of the C64 that is missing, and for many people it is what
they remember. Its sound chip, the **SID**, has only three voices. But each can have four
kinds of wave, rises and dies away by itself, and can go through a filter that a program
moves while a note plays. That is why it sounds like a synthesizer, and the
NES doesn't.

It isn't only for listening. Programs read numbers back from this chip, often as dice, and here
they always get 0. A program that waits for any other number waits forever.

## What Changes

- **The C64's sound chip plays:** three voices, all their waves, how notes rise and fade, and
  the filter. What programs read back from it is right too.
- **The page's Sound button works for the C64,** off on every visit as before. So the page now
  opens on a game that can be heard. Speeds, pausing and steps work as they do for the NES.
- **A Sound panel for the C64** in Split and Inside. It shows two things the NES has nothing like:
  how each note rises and fades, with a dot for where it is now, and what the filter takes away.
- **Our own programs get sound,** all of it original:
  - **Turnip Patrol** and **Pellet Eater:** effects, and a few notes when a game starts or ends.
  - **Koi Pond:** a slow, quiet tune that uses the filter, and drips where the duckling goes.
- **BASIC can play.** Its guide gets a short program that plays a note, one `POKE` at a time.
- `emu6502 sound game.prg --wav out.wav` saves what a C64 program plays.

![A sketch: three voices, each with its wave, note and a curve of how it rises and fades, above the filter's curve and the latest writes](sketch.png)

The notes and names in the sketch are made up.

It comes as three pull requests, each with something to try: the chip and the button, the
panel, then our own programs.

### Out of scope

- **The newer version of the chip.** See the first decision below.
- Playing `.sid` music files. They need a small player of their own, and could come later.
- Paddles, which this chip also reads. They still read as if none were plugged in.
- A second sound chip, and American timing.
- Changing notes in the panel. In the console, `poke` can.

## For you to decide

Everything else is decided in [the design](design.md). These are matters of taste:

1. **The older chip, the 6581.** The C64 had two versions, and they sound different. The rest of this C64
   is the older one, most games of the 1980s were written for that, and speech played through its
   volume control only works well there. But its filter varied from one chip to the next, so no single
   answer is right. *Recommended: the older one now. The newer could be a choice later.*
2. **Effects in the two games, and music only in Koi Pond.** At their busiest, both games have little time to
   spare, and a tune takes more of it than effects do. Koi Pond uses a quarter of its time.
   *Recommended: as above.*
3. **Turnip Patrol has a beat that quickens** as fewer aliens are left, which is how such games always
   built tension. The beat is ours. *Recommended: yes. A person has to judge it.*

## Capabilities

### New Capabilities

- `c64-sound`: what the C64's sound chip plays, what programs read from it, and seeing what it was told.

### Modified Capabilities

- `c64`: sound is no longer reported as missing. Nothing is.
- `sound`: a chip can have a filter that programs change.
- `bundled-roms`, `pellet-eater`, `turnip-patrol`: our own programs have sound.
- `cli`, `javascript-api`, `web-page`: all three play, save or show it.

## Impact

- `crates/c64`: a new `sid.rs`. `crates/machine`: a small addition to `Sound`. No new dependencies.
- **BREAKING:** `c64.unsupported` goes, in Rust and JavaScript, with the Rust type `Unsupported`, as
  nothing would be left in it. `missingHardware()` stays and returns an empty list.
- **BREAKING:** `Sid` has many more fields. `registers` stays.
- A C64 takes about a fifth longer to emulate with sound off, and half as long again at worst: 1.4 and
  1.8 ms a picture in WebAssembly, where it takes 1.2 now. There are 20 to spend.
- Pictures of our programs stay the same, as sound changes nothing they draw.
- More test programs to download, never committed.
