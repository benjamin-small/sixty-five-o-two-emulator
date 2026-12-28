# Pellet Eater

You are a hamster gathering pellets into your cheeks while owls hunt you.

![Pellet Eater being played](../../crates/roms/tests/pellet-eater.png)

- Move with a joystick in port 2, or W, A, S and D. Fire or space starts.
- Pellets only count once you carry them to the nest. A load of 8 scores 640; a
  single pellet scores 10.
- The fuller your cheeks, the slower you run. Owls can outrun a full hamster.
- An owl that catches you costs a life, and your pellets go back to the maze.
- Owls can't enter the nest.

The three owls think differently. The purple one hunts you. The green one waits
near the nest once you are carrying 4 or more. The blue one wanders.

It is an ordinary C64 program,
[`pellet-eater.prg`](../../crates/roms/pellet-eater/pellet-eater.prg), so it
also runs on a PAL C64 and in other emulators.

## Reading the source

It is about 2,500 lines of 6502 assembly, a fifth of them pictures. If you are new
to assembly, this order works well:

| File | What to look for |
|---|---|
| `main.s` | Start-up, then `turn`: the whole game, once per frame |
| `variables.inc` | Everything the game remembers |
| `hamster.s` | Reading keys, and moving by fractions of a pixel (`advance`) |
| `owls.s` | Three small minds, and Pythagoras without square roots |
| `rules.s` | Scoring in decimal, losing a life, moving to the next level |
| `demo.s` | How it plays itself: a breadth-first search, a bit at a time |
| `maze.s` | Turning a map made of text into walls and paths |
| `draw.s` | Smooth movement with nothing but characters |
| `art.s`, `status.s` | Pictures and text |

It shares a few pieces with [Turnip Patrol](../turnip-patrol), such as start-up,
random numbers and the letters. They are in [`roms/shared`](../shared).

A few 6502 habits to know:

- There is no multiply, so multiplying by 2 is a shift and anything else is a
  table or a loop.
- `X` and `Y` count and index; `A` does all the sums.
- The first 256 bytes of memory are quicker to reach, so variables live there.
- `:` marks a place too small to name. `:+` means the next one, `:-` the last.
- "Always" beside a branch means it is a jump that saves a byte.

## Watching it run

Find an address in
[`pellet-eater.labels`](../../crates/roms/pellet-eater/pellet-eater.labels),
such as the one for `bank_pellets`, and stop there:

```sh
cargo run -p emu6502-cli -- debug crates/roms/pellet-eater/pellet-eater.prg --machine c64
```

```
> break <address>
> continue
> step 10
```

The demo soon brings a load home, and you can step through the scoring.

## Changing it

Edit the source, then:

```sh
./scripts/build-games.sh
cargo run -p emu6502-cli -- screen crates/roms/pellet-eater/pellet-eater.prg --frames 500 --png game.png
cargo test -p emu6502-roms
```

The first command needs [ca65](https://cc65.github.io) or Docker. After a change
that alters play, one test will say the picture no longer matches VICE's; once
the others pass, `./scripts/vice/make-references.sh` takes a new one.

Things to try:

1. Make the hamster faster: `hamster_speed` in `hamster.s`.
2. Redraw an owl in `art.s`. The pictures are made of letters.
3. Dig a new maze: the map is at the end of `maze.s`.
4. Teach the drifter to go for pellets instead of wandering.
