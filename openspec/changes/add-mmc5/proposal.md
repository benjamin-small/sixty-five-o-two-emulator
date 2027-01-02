# Proposal

## Why

The MMC5 is the biggest chip Nintendo put in its cartridges, and the most useful one we can't
run. *Castlevania III: Dracula's Curse* needs it, and so do about a dozen other games. Open one
today and the page only says that mapper 5 isn't emulated.

It is also the best answer to the question this project keeps asking: what does it mean for a
game to have hardware in it? The NES gives each square of four tiles one set of colors, and
shows 256 background shapes at a time. This chip sits between the console and its own screen,
and changes both rules. The console never finds out.

## What Changes

Cartridges for **mapper 5** run. What the chip can do comes in two parts, and a third shows it
to people who don't own a game that has it.

**Part 1: banks, screens and lines**, which should be enough for *Castlevania III*

- **Banks in many sizes.** The program shows in one piece of 32 KB, or up to four of 8 KB, and
  cartridge memory can go where the program usually is. Shapes go from one piece of 8 KB to
  eight of 1 KB.
- **Shapes for sprites and for the background are separate**, when sprites are tall.
- **1 KB of memory in the chip itself.** It can be a third screen, or hold data, or even code.
- **A screen that isn't there.** In "fill" mode every tile is the same one, and takes no memory.
- **A line counter that knows where the picture is.** The MMC3 counts a wire going up and down.
  This one works out from what the video chip reads which line is being drawn.
- **A multiplier.** The processor has no instruction to multiply, so the cartridge does it.

**Part 2: what other games use**

- **Colors and shapes for each tile.** Every tile of the background gets its own set of colors,
  and can be any of 16,384 shapes, where the console alone allows 256.
- **A split screen, side by side.** Part of the screen, left or right, scrolls up and down by
  itself.
- **Three more voices:** two pulses, and one for recorded sound.

**Part 3: *Stained Glass*, a small cartridge of our own**

- A church window in which each pane has its own color, which the console can't draw by itself. A
  story scrolls up beside it, and an organ plays with the two extra voices.
- It isn't a game. It is there so that anyone can open the page and watch this chip work. Press A
  to switch the chip's help off, and see what the console does alone.

In **Inside**, the Cartridge panel shows what the chip is up to: where each bank is, for sprites
and for the background, what its own memory is used for, where the split is, and which line it
thinks is being drawn. The Sound panel gets the three voices. Every register gets an explanation,
as the other boards have.

Each part is a pull request that works by itself.

### Out of scope

- **The timer and the two spare wires of the later version, the MMC5A.** No released game is known
  to use them.
- The one register that a few games write to at `$5800`. Nobody knows what it did, and nothing
  listens to it here.
- Other chips with sound, such as the Japanese *Castlevania III*'s VRC6. That version of the game is
  on a different board, and still won't run.
- European consoles, and the light gun.

## To decide

1. **Whether to make *Stained Glass*.** I recommend it. Without it, the only people who can see this
   chip are those who own one of its games. The first two parts don't depend on it, so it can also
   wait.
2. **Whether to build sound and the split screen in part 2.** I recommend it. Few games use either,
   but the plan for part 3 uses both. Without them, part 2 is only the colors and shapes.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `nes-cartridges`: mapper 5, and what its chip does.
- `nes-sound`: voices that come from a cartridge.
- `javascript-api`: what the background sees, and the chip's registers and memory.
- `web-debugger`: the Cartridge, Tiles and Sound panels with this board.
- `bundled-roms`: Stained Glass.

## Impact

- `crates/nes`: one new kind of `Board`. The cartridge also hears more than it did: each cycle,
  reads as well as writes, and what the program tells the video chip.
- `crates/facts`, `crates/cli`, `crates/wasm` and `web/ui`: its registers and panels.
- **For people using the library:** code that matches on every `Board` has to handle the new one. So
  this goes in a version after 0.5.
- Cartridges that run today behave as before. In a sketch, they ran at most a few percent slower,
  at about ten times the speed of a real NES on this computer.
