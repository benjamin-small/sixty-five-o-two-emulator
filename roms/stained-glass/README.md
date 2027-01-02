# Stained Glass

A church window, the story of how it was made, and an organ.

![Stained Glass, with the chip's help](../../crates/roms/tests/stained-glass.png)

- It plays by itself. To hear the organ, turn the sound on.
- Press A to take the chip's help away, and again to give it back.

It is an NES cartridge,
[`stained-glass.nes`](../../crates/roms/stained-glass/stained-glass.nes), of 32 KB. Nobody
has tried it on a real NES yet.

It isn't a game. It is here to show what the chip in a cartridge can do for the console. This one
has Nintendo's MMC5, the largest that they made, which *Castlevania III* is the best known for.

## Glass for every tile

The video chip draws a picture out of tiles, 8 dots wide and 8 high. It has four sets of three
colors. But it has only 64 bytes to say which tiles get which set, so every square of four tiles has to
share one.

This window has red, blue, green and violet glass, and its panes don't come in squares of four.
Press A to see what happens: colors run from one pane into the next.

With the chip's help, each tile has a byte to itself. This is the start of the table that those come
from, in `glass.s`:

```
glass_map:
        its_bank .set 0
        glass ".........bb........."
        glass "......bbbbbbbb......"
```

Two bits of the byte say which set. The other six say which bank the tile's shape is in, and
that matters too. A tile has a number from 0 to 255, and there are more shapes than that in this window.

How does the chip do it? It is on the wires between the video chip and the cartridge. For every tile,
the video chip asks what colors it has, and then for its shape. The chip answers from its own memory, and
the video chip never knows the difference.

## The same window, alone

Without help, `alone.s` does what it can. `share_colors` takes the first tile's set for each
square. The shapes are still right, as the program changes banks while the picture is being drawn: once for each third
of the window.

That takes care. The chip interrupts when the last line of a third begins. Change the bank at
once, and the rest of that line comes out wrong. So `next_third` waits until the line has been drawn. It
then has 21 cycles before the video chip reads the next one.

With help there is no need for any of that. Nothing interrupts, and the program has nothing to do until the next picture.
All that A does is change one byte:

```
        lda help                ; This is all it takes to have the chip's help, or not
        sta MEMORY_USE
```

## A story that goes up by itself

When the video chip moves, the whole picture moves. Here the story goes up, and the window stays.

The chip splits the picture from top to bottom. To the right of the 20th column, it answers with a
picture of its own, which starts from a line of its own. So the story is written into the chip's memory once.
After that, `move_story` changes the line, and everything moves.

It goes up by a row of letters at a time. The chip only picks the row. Which of a letter's eight lines to draw
is left to the video chip, on every board that Nintendo made.

The story is exactly as tall as the screen, and goes round and round.

The chip's memory has room for one screen. The window's glass and the story share it: of every row of 32
bytes, the first 20 are for the window.

## The organ

It has three parts. The chip has two voices of its own, and they play the upper two. The console's triangle is the
pedal. In a game, that leaves the console's other voices free for everything else.

The tune is in `organ.s`, and was written for this. Each line is a chord: how long it lasts, and its
notes from the top.

```
        chord 2, C5,  A4,   F3
        chord 1, A4,  F4,   SAME
```

To save a minute of it:

```sh
cargo run -p emu6502-cli -- sound crates/roms/stained-glass/stained-glass.nes --seconds 60 --wav organ.wav
```

## Reading the source

It is about 800 lines, and a third of them are pictures:

| File | What to look for |
|---|---|
| `mmc5.inc` | The chip's registers that this uses |
| `main.s` | Start-up, and then `new_picture`: everything that happens 60 times a second |
| `glass.s` | Which glass each tile has |
| `draw.s` | Filling the chip's memory and the screen, once |
| `alone.s` | What the console does without help |
| `story.s` | The story, and moving it |
| `organ.s` | The organ and its tune |
| `window.s`, `letters.s` | The shapes, drawn as text |

[The guide to cartridges](../../docs/cartridges.md#see-the-mmc5-at-work) shows how to watch all this on the
web page.

## Changing it

Edit the source, then:

```sh
./scripts/build-games.sh
cargo run -p emu6502-cli -- screen crates/roms/stained-glass/stained-glass.nes --frames 300 --png window.png
cargo test -p emu6502-roms
```

The first command needs [ca65](https://cc65.github.io) or Docker.

Things to try:

1. Change a letter in `glass.s`, and a pane is made of other glass.
2. Write a story of your own. It has 30 lines of ten letters.
3. Add 1 instead of 8 in `move_story`. Why does every letter roll around by itself?
4. Change `ldx #11` in `next_third` to `ldx #1`. What goes wrong, and only without help?
5. Make the sun go down, by changing the palette a little at a time.
6. Give the organ a fourth part, on one of the console's pulses.
