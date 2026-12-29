# Night Train

Drive the last train of the day, and stop where people are waiting.

![Night Train being driven](../../crates/roms/tests/night-train.png)

- A, or right on the control pad, makes the train go faster. B, or left, is the
  brake. Start begins the journey.
- Stop alongside a platform and the doors open. Set off when everyone is on. Anyone
  still outside goes home.
- Signs by the track count down to each station: 3, 2, 1. At full speed, brake at the
  1.
- The top shows the time, the next station and when you are due there. A minute lasts
  a second.

It is an NES cartridge,
[`night-train.nes`](../../crates/roms/night-train/night-train.nes), of 48 KB. Nobody
has tried it on a real NES yet.

## A picture in five parts

Look out of the side of a train and the hills go by slowly, the trees faster, and the
track in a blur. This game does that with a video chip that can only move the whole
picture at once.

The trick is time. The video chip draws the picture a line at a time, from the top, 60
times a second. Change where it is looking when it is partway down, and what it has
drawn already stays put. So the program has to do something at just the right moment,
five times in every picture:

| Part | Lines | How fast it moves |
|---|---|---|
| Sky and text | 0 to 63 | Not at all |
| Hills | 64 to 95 | An eighth of the train's speed |
| Trees | 96 to 127 | Half |
| Train | 128 to 175 | Not at all. It's the world that moves |
| Ground | 176 to 239 | The train's speed |

How does it know the moment? The cartridge tells it. Beside the ROMs is a chip,
Nintendo's MMC3, that listens to the wires between the console's video chip and the
shapes. One of those goes up and down once in every line. The MMC3 counts, and when
it has seen as many lines as it was told to, it interrupts the processor.

It does two more things:

- **The wheels turn by themselves.** There are eight copies of their shapes, each in a
  position of its own, in eight banks of the shape ROM. Choosing another bank turns
  every wheel on the train, in two writes. Nothing is copied or redrawn.
- **The program could be bigger.** It can switch program banks too, as
  [Deep Roots](../deep-roots) does with another chip. This program fits in one, so
  the rest are empty.

## Reading the source

It is about 2,100 lines, a sixth of them pictures. This order works
well:

| File | What to look for |
|---|---|
| `parts.s` | The five parts, and how the cartridge says when |
| `main.s` | Start-up, then `turn`: the whole game, 60 times a second |
| `variables.inc` | Everything the game remembers |
| `driving.s` | Speed in 256ths of a pixel, and stopping in the right place |
| `line.s` | The stations and the timetable |
| `ground.s` | A line of 1,600 columns, on screens with room for 64 |
| `driver.s` | How the title drives itself |
| `people.s` | Getting everyone to a door |
| `sky.s` | Text, kept in memory and sent a row at a time |
| `scene.s`, `sprites.s` and the pictures | Drawing the rest |

## Watching it run

On [the web page](https://benjamin-small.github.io/sixty-five-o-two-emulator/#view=inside&program=night-train),
open the console and type:

```
break new_part
```

Nothing ever calls `new_part`. It stops there because the cartridge interrupted, and
the picture on the screen is only drawn down to the line where that happened.
Press continue, and it goes on to the next part.

The Cartridge panel shows the wheels' bank changing as the train moves.

## Changing it

Edit the source, then:

```sh
./scripts/build-games.sh
cargo run -p emu6502-cli -- screen crates/roms/night-train/night-train.nes --frames 500 --png game.png
cargo test -p emu6502-roms
```

The first command needs [ca65](https://cc65.github.io) or Docker.

Things to try:

1. Add a station in `line.s`, or make the timetable tighter. The tests check that it
   can still be kept.
2. Make the hills taller in `scene.s`. They are drawn as text.
3. Give the stations your own names.
4. Make the moon move too. What would that need?
