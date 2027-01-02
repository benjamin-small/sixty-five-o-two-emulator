# Proposal

## Why

The NES has the same processor as the Commodore 64, and almost everything else
about it is different. Seeing both side by side shows what a processor is, and
what it isn't.

It also has something the C64 mostly lacks: **games with hardware of their own.**
The processor can only see 64 KB, and an NES game gets half of that. Bigger games
put a chip in the cartridge that swaps pieces of the game in and out of view
while it runs. That is usually invisible. Here, it can be the thing you watch.

## What Changes

- Add an **NES** to the library, stepped one clock cycle at a time, with its video
  chip, controllers, timers and sprite copying.
- Make the **cartridge** a part of the machine in its own right, with six of the
  most common boards. Anyone can ask which piece of the game is showing where, and
  what changed it.
- Everything the C64 has works here too: breakpoints, steps, going back, reading
  and changing any part, the command line, JavaScript, and the page's three views.
- Breakpoints can name a bank, because one address can hold several routines.
- The page gains two panels. **Cartridge** shows the chips on the board, which
  bank is in which window, and each switch as it happens. **Tiles** shows the
  shapes the video chip can see now.
- Two cartridges of our own, written to be read:
  - **Deep Roots**, a small adventure. Each region lives in a bank of its own, and
    what you find is kept in the cartridge's memory.
  - **Night Train**, a moving picture made with a chip that counts lines.
- People can open their own `.nes` files, which stay on their computer.

### What Zelda's cartridge does

The Legend of Zelda is a good example of why this matters. Its board has:

- **128 KB of ROM** in eight banks of 16 KB. The last is always in view, and the
  chip chooses which other one is beside it.
- **8 KB of RAM with a battery**, where saved games live.
- **8 KB of RAM for shapes.** The game has no picture chip. It copies shapes out of
  whichever bank is in view, whenever you walk somewhere new.

So it is the ROM that it switches. The RAM stays put, though the same chip can
switch RAM too, and a few larger cartridges do. Deep Roots uses the same kind of
board, so people can watch all three of those happen without needing Zelda.

### Out of scope

- **Sound.** The sound chip keeps time and interrupts, as games rely on that, but
  plays nothing. The C64 is silent too, and both should get sound together.
- European consoles, light guns, disks, and rarer boards. The page names a board
  it doesn't know.
- Any commercial game, or test program without a license that allows it.

## Capabilities

### New Capabilities

- `nes`: the console, its memory, controllers and timing.
- `nes-video`: what the video chip draws, and when.
- `nes-cartridges`: files, boards, banks, and seeing them switch.

### Modified Capabilities

- `debugging`: a breakpoint can be for one bank.
- `bundled-roms`: programs can be for either machine.
- `cli`, `javascript-api`, `web-page`: all three can run an NES.

## Impact

- New: `crates/nes`, `roms/deep-roots`, `roms/night-train`.
- `crates/cpu` gains one setting. The NES's processor can't do decimal sums.
- `crates/machine` gains one method with a default, and `Breakpoint` one field.
- The page's `Machine` can hold either computer. The C64 looks and works as before.
- New tests are downloaded, not committed, except those whose license allows it.
