# Proposal

## Why

Most C64 programs people load use sprites or bitmap graphics. Today the page warns
that they may look wrong or get stuck, and they do.

These are also the parts of the C64 most worth watching. A **sprite** is a small
picture that the video chip moves over the screen by itself. The chip has eight, and
games show many more by reusing them further down the picture. Each one costs the
processor time, and here people can see exactly when.

## What Changes

- **Sprites:** all eight, in both sizes and color modes, in front of or behind the
  picture, with the chip's record of what touched what.
- **Bitmap graphics:** pictures drawn dot by dot, in both color modes.
- **Scrolling:** smooth scrolling already works. What changes is that the tricks built
  on it are right: a new row of characters forced on any line, and opened borders.
- **The right cost.** The chip takes cycles from the processor for each sprite, on the
  same cycles as a real one.
- **Two new panels on the page,** sketched in [the design](design.md):
  - **Sprites** shows each sprite's shape, place, colors and what it touched, and every
    time it was reused in the picture.
  - **Line** shows what the chip read on each of a line's 63 cycles, and when the
    processor had to wait.
- **Koi Pond,** a small moving picture of our own that shows all of this at work.
- The warning about sprites and bitmaps goes. Sound is the only thing left to report.

It comes as four pull requests, each with something to try: bitmaps, sprites, the
panels, then Koi Pond.

### What the page will say

About a program that plays sound:

> bird.prg plays sound, which this C64 can't do yet. You won't hear it, but the rest should work.

Where people open a file:

> There is no sound yet. C64 programs that load more from a disk, or were made for
> American C64s, may not work.

### Out of scope

- Sound, American timing, disks, and the light pen.
- Changing Pellet Eater or Turnip Patrol. They show what characters alone can do.
- Differences between versions of the chip. This is the 6569, as now.

## Decisions for the owner

1. **Bundle Koi Pond?** Recommended. Nothing we ship uses a sprite, so without it the
   new panels are empty until someone brings a program. It comes last and can be dropped
   without changing the rest.
2. **Keep a notice about sound?** Nearly every game plays some, so most people who load
   one will see it. Recommended: keep it, in the calmer words above, until there is sound.
3. **Before or after the 0.1.0 beta?** Recommended: after. The release notes already say
   that sprites are missing, and this would be a good 0.2.0.

The design marks every other choice, and why it was made.

## Capabilities

### New Capabilities

- `c64-sprites`: what sprites show, touch and cost, and how to look at them.

### Modified Capabilities

- `c64-video`: bitmap graphics, tricks with rows and borders, and a record of each cycle.
- `c64`: sprites and bitmaps are no longer reported as missing.
- `bundled-roms`: Koi Pond.
- `cli`, `javascript-api`, `web-page`, `web-debugger`: showing all of it.

## Impact

- `crates/c64`: mostly the video chip. **BREAKING:** `unsupported.sprites` and
  `unsupported.bitmap` go, in Rust and JavaScript.
- Programs that use no sprites run about a fifth slower than now, at 19 times real speed
  in WebAssembly instead of 24.
- New: `roms/koi-pond`, and more test programs to download, which are never committed.
- `add-nes-sound`, planned at the same time, changes the same notice. Whichever lands
  second adjusts it.
