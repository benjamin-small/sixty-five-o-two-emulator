# Proposal

## Why

Someone opened the cartridge that came with many American consoles, Super Mario Bros.
and Duck Hunt together, and the page said its board isn't emulated yet. It is a simple
one, and it was in a lot of homes.

## What Changes

- The NES gains a seventh board: **GxROM, mapper 66**. One write switches the whole
  program, 32 KB at a time, and all of the shapes.
- It shows up wherever boards do: the Cartridge panel, `emu6502 cartridge` and `banks`,
  breakpoints for one bank, and JavaScript.

### Out of scope

- The light gun that Duck Hunt is played with. The cartridge starts, and Super Mario Bros.
  plays, but there is nothing to shoot with yet.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `nes-cartridges`: one more board.

## Impact

`crates/nes` gains `Board::Gxrom`. Code that matches on every `Board` has to handle it.
Nothing that ran before changes.
