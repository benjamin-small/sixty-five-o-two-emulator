# Design

## Context

`Machine`, `Debugger` and `History` already work with any machine. What is tied to
the C64 is the JavaScript class, the page, and the list of programs.

## Decisions

### The cartridge is a machine part, not a detail of memory

`nes.cartridge` holds the chips on the board, all public:

- `prg_rom`: the program. `chr_rom` or `chr_ram`: the shapes.
- `prg_ram`: extra memory, with `battery` saying whether it lasts.
- `board`: which kind it is, with that chip's own registers inside.

`board` is an enum and not a trait. A trait would let anyone add a board without
touching the crate, but it hides the state behind an interface, can't be compared
or printed, and leaves a reader nothing to match on. Six boards cover most of the
games ever sold: NROM, MMC1, UxROM, CNROM, MMC3 and AxROM.

**Windows** are the idea everything else rests on. `cartridge.program_windows()`
and `picture_windows()` list each stretch of addresses with the chip, bank and
offset showing there. The emulator reads through the same function that people
look at, so what is shown can't differ from what runs.

**Switches** are remembered. When a write changes a window, the cartridge notes the
cycle, the instruction that did it, the window, and the bank before and after.
Listing the last 64 costs little and answers "what just happened?"

ROMs are shared between copies (`Arc`). Going back keeps 120 copies of the machine,
and a 512 KB game would otherwise need 60 MB for that.

### Timing

The video chip runs three dots for each processor cycle. It is modelled a dot at a
time, with the fetches in the order the real chip makes them, because boards listen
to those: MMC3 counts lines by watching one address wire go up. A shortcut that
draws whole lines would need a pretend version of that.

Copying sprites pauses the processor for 513 or 514 cycles through `rdy`, the same
line the C64's video chip uses. While paused, the bus cycles show the copying.

### Processor

`cpu.has_decimal` is true except on an NES, whose maker left that circuit out.

### Breakpoints and names with banks

`Machine::bank_at(address)` gives the bank showing at an address, or `None` where
nothing switches. `Breakpoint::bank` limits one to a bank. It is written `3:8123`.

A program's names can have a bank too. Only those showing now are used, so that
`8123` is never given the name of a routine that isn't there.

### One page, two computers

The page's `Machine` holds a C64 or an NES. The JavaScript classes share all the
methods the panels use, from one macro, so a panel works with either without
asking. What differs (its picture's size, its keys, its chips) comes from one small
description of each. Panels that only make sense for one are left out of the
other's views.

### Our own cartridges

**Deep Roots** uses MMC1 with RAM for shapes and a battery, as Zelda does. Four
regions have a bank each, holding their maps, shapes, colors and inhabitants. The
bank that stays put has the rest. Walking into a new region shows all of it at once:
five writes to choose a bank, a stretch of copying, a new place.

**Night Train** uses MMC3. The board counts lines and interrupts part of the way
down the picture, so that hills, trees and track move at different speeds. It also
swaps shape banks to turn the wheels.

Neither may look like an existing game.

### Checking it

- **Processor:** the NES set of SingleStepTests, all 2,560,000 cases.
- **Timing, video, interrupts and boards:** Shay Green's test programs and others in
  the `nes-test-roms` collection. They have no license, so they are downloaded,
  like the C64's, and never committed.
- **Boards:** Holy Mapperel, a test for cartridge makers under the zlib license.
- **AccuracyCoin is not used.** Its license excludes Anthropic and its tools, and
  this work was done with one.

## Risks

- **Speed.** Three dots a cycle is a lot of work. It must hold real time in a
  browser slowed down four times, as the C64 does. Measure early.
- **The page was written for one machine.** Its existing tests must pass unchanged
  except where they name something that moved.
- **Unknown quirks.** Some games rely on details nobody has written down. The page
  says so when a file is opened.
