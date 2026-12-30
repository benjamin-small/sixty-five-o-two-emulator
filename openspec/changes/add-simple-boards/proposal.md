# Proposal

## Why

An NES cartridge only runs here if we emulate the board inside it. We have seven, and
people find out about the rest one at a time, when a game they own is refused. Eight
more are close relatives of those seven, and can be added before anyone runs into them.

They are also worth seeing. In *Mike Tyson's Punch-Out!!* the picture switches banks
by itself: when the video chip reads a certain shape, the cartridge notices and shows it
different ones. And two boards have the same chip as *Super Mario Bros. 3* with one wire
moved, which gives it a new power.

## What Changes

These mapper numbers run:

| Mapper | Board | Games | What is new about it |
|---|---|---|---|
| 206 | DxROM | Gauntlet, Karnov | An earlier, simpler MMC3, with no line counter |
| 11 | Color Dreams | Bible Adventures, Crystal Mines | GxROM with its bits the other way around, and more shapes |
| 34 | BNROM, and NINA-001 | Deadly Towers; Impossible Mission II | Two different boards that share a number |
| 71 | Camerica | Fire Hawk, Bee 52 | UxROM, told what to do at other addresses |
| 9 | MMC2 | Mike Tyson's Punch-Out!! | The picture switches its own shapes |
| 10 | MMC4 | Fire Emblem, in Japan | MMC2 with bigger program banks, and memory for saved games |
| 118 | TxSROM | NES Play Action Football, Armadillo | An MMC3 that also picks what each screen shows |
| 119 | TQROM | Pin-Bot, High Speed | An MMC3 with shapes in ROM and in memory at once |

- Each works **everywhere boards do**: the Cartridge and Tiles panels, `emu6502 cartridge`
  and `banks`, breakpoints for one bank, stepping back, and JavaScript.
- For MMC2 and MMC4, the **Cartridge panel shows both choices** for each half of the
  shapes, and which one the picture picked last.
- The guide to cartridges gains two sections: **When the picture does the switching**, and
  **The same chip with different wires**.

It takes two pull requests. The first has the four that only choose banks: 206, 11, 34 and
71. The second has the four that need something our cartridges can't do yet: 9, 10, 118
and 119.

### Out of scope

- **MMC5**, for *Castlevania III*. It is a much bigger chip, and gets a proposal of its own.
- FME-7, RAMBO-1, and Japanese boards that add their own sound.
- The light gun.
- A cartridge of our own that uses one of these boards. MMC2 would make a good one later.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `nes-cartridges`: eight more mapper numbers, and what is new about their boards.
- `javascript-api`: which screen shows where.

## Impact

- `crates/nes`: nine new kinds of `Board`, as mapper 34 is two. Reading the file's
  second number, the submapper, where it has one.
- **For people using the library:** code that matches on every `Board` or `Mirroring` has
  to handle the new ones, so this goes in 0.4.0.
- Nothing that runs today changes.
