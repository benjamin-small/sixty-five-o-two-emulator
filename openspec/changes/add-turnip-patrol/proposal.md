# Proposal

## Why

The public beta needs a second game. An alien shooter shows what a maze game
can't: dozens of things moving at once on a processor that does one thing at a
time.

## What Changes

- Add **Turnip Patrol**, our own alien shooter in 6502 assembly. Like Pellet
  Eater, it is an ordinary C64 program that plays itself until someone presses a
  key, and its source is written to be read.
- List it beside Pellet Eater wherever programs are listed. The web page still
  opens on Pellet Eater.
- Make the console's opening suggestions fit the game that is running. Today it
  would suggest Pellet Eater's names in any game.
- Move the few pieces both games need, such as the names of the hardware
  registers and the letters, into a folder they share. Pellet Eater's file stays
  the same, byte for byte.

Out of scope: sound and sprites, which are milestone 5; saved high scores; two
players; BASIC, which gets its own proposal.

### The game

Aliens have found out about your turnips. You are a mole with a pea shooter.

![A sketch: a V of aliens over a turnip patch, one of them carrying a turnip off](sketch.png)

The picture is from a throwaway test running on the emulator. The final drawings
will be better.

**You have no lives. You have turnips.** Eight grow in the patch, and the game
ends when the last is gone.

- **The fleet** sways from side to side and sinks a little at each edge.
- **Raiders** leave it one or two at a time, swoop down, pull up a turnip and
  carry it off. If one gets away over the top, that turnip is gone.
- **Shoot a raider that has a turnip** and the turnip falls. Catch it and it goes
  back in the patch. Miss it and it is squashed.
- **Slime** falls from the fleet. It doesn't kill you, but it leaves you stuck for
  a second while raiders carry on. Pull down to duck into your burrow, where
  slime can't reach you and you can't shoot.
- **Clear the fleet** and a turnip grows back. The next one is faster and flies in
  another shape.

So each theft is a choice: shoot the raider now and run to catch the turnip, or
let it climb to buy time and risk losing it.

Controls: left and right to move, fire to shoot, down to duck. On a keyboard,
that is A, D, Space and S.

### Keeping it ours

Rows of aliens that march and descend are an old idea that anyone may use. The
look of a particular game is not. Turnip Patrol has its own name, characters and
drawings, fleets in shapes instead of a block, and a rule the game turns on,
rescuing what was stolen. It has no bunkers, no lives, no mystery ship and no
cannon.

## Capabilities

### New Capabilities

- `turnip-patrol`: how the game plays.

### Modified Capabilities

- `bundled-roms`: there is more than one game to choose from.
- `web-console`: its suggestions fit the program that is running.

## Impact

- New: `roms/turnip-patrol` (source and guide), `roms/shared`,
  `crates/roms/turnip-patrol` (the built game and its names).
- `crates/roms` lists one more program, and each program gains a few suggested
  console commands. Both are additions.
- The web page downloads a few more kilobytes. The library's other crates and the
  emulated hardware don't change.
- `add-c64-core` and `add-web-page` are built but still open, waiting for people
  to play. They should be archived before this one, as it adds to their specs.
