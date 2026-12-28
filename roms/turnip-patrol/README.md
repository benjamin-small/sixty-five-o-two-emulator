# Turnip Patrol

Aliens have found out about your turnips. You are a mole with a pea shooter.

![Turnip Patrol being played](../../crates/roms/tests/turnip-patrol.png)

- Move with a joystick in port 2, or A and D. Fire or space shoots, and starts a
  game.
- You have no lives, only turnips. The game ends when the last of the eight is
  gone.
- Raiders leave the fleet to pull one up and carry it off. Shoot a raider and its
  turnip falls. Catch it and it goes back in the patch. Miss it and it's
  squashed.
- Slime leaves you stuck for a second. Pull down, or press S, to duck into your
  burrow until it has passed. You can't shoot from there.
- Clear a fleet and one turnip grows back. The next fleet is faster, and flies in
  another shape.

An alien in the fleet is worth 10 to 40, more the higher its row. Shot while
raiding, it is worth double. Catching a turnip scores 100.

It is an ordinary C64 program,
[`turnip-patrol.prg`](../../crates/roms/turnip-patrol/turnip-patrol.prg), so it
also runs on a PAL C64 and in other emulators.

## Reading the source

It is about 3,300 lines of 6502 assembly, a fifth of them pictures. If you are
new to assembly, read [Pellet Eater](../pellet-eater) first. It is simpler, and
its guide explains a few habits of 6502 programs. Then this order works well:

| File | What to look for |
|---|---|
| `main.s` | Start-up, then `turn`: the whole game, once per frame |
| `variables.inc` | Everything the game remembers |
| `levels.s` | The difficulty, and the fleets, drawn as text |
| `mole.s` | Telling a joystick from the keyboard, though they share wires |
| `things.s` | Things that come and go, kept in a table with a fixed number of places |
| `raiders.s` | A small creature that is always doing one of five things |
| `rules.s` | What happens when, from the first fleet to the last turnip |
| `fleet.s` | How to move 32 aliens for the price of six characters |
| `draw.s` | Two screens, and an interrupt that changes colors halfway down |
| `demo.s` | How it plays itself, with the same stick as you |
| `patch.s`, `art.s`, `status.s` | The soil, pictures and text |

What it shares with Pellet Eater, such as the letters, is in
[`roms/shared`](../shared).

## How it moves so much

A frame lasts 19,656 clock cycles, and everything has to be done in one. Three
ideas make that possible.

**Change the shapes, not the screen.** The screen is a grid of characters, and a
program can redraw what each character looks like. All the aliens in a row are
the same six characters. Redraw those six a pixel further along, and the whole
row moves at once.

**Draw where nobody is looking.** There are two whole screens. The game draws on
the one that isn't showing, then swaps them while the beam is below the picture.
Nothing flickers, however long the drawing takes. The price is that anything
that changes has to be drawn twice, once on each.

**Spread out the work.** Only one row of the fleet moves at a time, so no turn has
to do it all. That is also why the fleet ripples.

## Watching it run

On [the web page](https://benjamin-small.github.io/sixty-five-o-two-emulator/#view=split&program=turnip-patrol),
open the console and type:

```
break soil_colors
```

`soil_colors` is never called. The video chip interrupts the processor when the
beam reaches the soil, and the processor drops what it was doing and goes there.
`stack` shows the three bytes it left itself to find its way back: its flags, and
the address it was at. `delete soil_colors`, then `continue`, carries on.

[The console's guide](../../docs/console.md) has more to try.

## Changing it

Edit the source, then:

```sh
./scripts/build-games.sh
cargo run -p emu6502-cli -- screen crates/roms/turnip-patrol/turnip-patrol.prg --frames 500 --png game.png
cargo test -p emu6502-roms
```

The first command needs [ca65](https://cc65.github.io) or Docker. After a change
that alters play, one test will say the picture no longer matches VICE's; once
the others pass, `./scripts/vice/make-references.sh` takes a new one.

Things to try:

1. Draw a new fleet in `levels.s`. It is four lines of eight letters.
2. Make it harder, or easier: the numbers are at the top of the same file.
3. Redraw an alien in `art.s`. The pictures are made of letters.
4. Let the mole have three peas in the air. The table in `things.s` has seven
   places. Is there time to draw an eighth?
