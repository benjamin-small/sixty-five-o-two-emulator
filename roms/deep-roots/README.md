# Deep Roots

A mole looks for eight lost seeds, in a world too big to see at once.

![Deep Roots being played](../../crates/roms/tests/deep-roots.png)

- Walk with the control pad. Start begins a game, or carries on with the last one.
  Select starts a new one.
- A digs away the soft soil in front of you. Your tunnels stay dug.
- Some seeds are buried. Soil with one inside looks like any other.
- Bump into a creature and you are back where you came into the screen. You never
  lose a seed.

It is an NES cartridge,
[`deep-roots.nes`](../../crates/roms/deep-roots/deep-roots.nes), of 128 KB. Nobody
has tried it on a real NES yet.

## A game that is bigger than the computer

An NES has room for 32 KB of program at once. This one is four times that. The
trick is in the cartridge, not the console: beside the ROM is another chip,
Nintendo's MMC1, that decides which part of the ROM the processor sees.

The ROM is divided into eight **banks** of 16 KB. The last is always at `$C000`, and
holds the game itself. Each region of the world has a bank of its own, with its
maps, shapes, colors, and even the code that moves its creatures. Only one of
them is at `$8000` at a time.

| Bank | What it has |
|---|---|
| 0 | The garden, and its snails |
| 1 | The old roots, and their beetles |
| 2 | The cellar, and its mice |
| 3 | The crystal caves, and their bats |
| 4 to 6 | Nothing. There is room for a bigger world |
| 7 | Everything that has to be there all the time |

Walk from the garden into the roots, and one routine, `choose_bank`, writes to the
cartridge five times. From the fifth write on, every address from `$8000` to
`$BFFF` holds something else. Then the new region's shapes are copied to the video
chip, and you are somewhere new.

The cartridge has two more chips worth knowing about:

- **Memory for shapes.** Many cartridges keep their shapes in ROM, where the video
  chip reads them directly. This one has 8 KB of memory instead, so a program can
  put any shapes there that it likes.
- **Memory with a battery.** 8 KB at `$6000` that lasts when the console is off. The
  seeds you found, and every tunnel you dug, are kept there.

*The Legend of Zelda* is built the same way: the same kind of chip, 128 KB of
program, memory for its shapes, and a battery.

## Reading the source

It is about 2,900 lines, over a third of them maps and pictures. If you are new to
assembly, read [Pellet Eater](../pellet-eater) first. Then this order works well:

| File | What to look for |
|---|---|
| `game.cfg` | The cartridge's banks, and what goes in each |
| `cartridge.s` | Switching banks, in five writes |
| `region.inc` | Every region starts with the same table, so any of them will do |
| `main.s` | Start-up, then `turn`: the whole game, 60 times a second |
| `variables.inc` | Everything the game remembers, and what the battery keeps |
| `garden.s` | A region: its maps and shapes drawn as text, and its snails |
| `screens.s` | Going somewhere new, in the dark |
| `mole.s` | Walking, digging, and leaving by the edge of the screen |
| `creatures.s` | Asking the bank in view to move its own creatures |
| `saving.s` | Telling a saved game from the noise in new memory |
| `sprites.s`, `title.s`, `demo.s`, `art.s` | Drawing, and the rest |

## Watching it run

On [the web page](https://benjamin-small.github.io/sixty-five-o-two-emulator/#view=inside&program=deep-roots),
the Cartridge panel shows the banks, and which of them is in view. Watch it as the
mole leaves the garden. Then open the console and type:

```
break choose_bank
```

It stops when the mole reaches the next region. Step through the five writes, and
watch the code at `$8000` change under you after the last.

## Changing it

Edit the source, then:

```sh
./scripts/build-games.sh
cargo run -p emu6502-cli -- cartridge crates/roms/deep-roots/deep-roots.nes
cargo run -p emu6502-cli -- screen crates/roms/deep-roots/deep-roots.nes --frames 500 --png game.png
cargo test -p emu6502-roms
```

The first command needs [ca65](https://cc65.github.io) or Docker.

Things to try:

1. Change a map in `garden.s`. A test checks that every seed can still be reached.
2. Give a region different colors.
3. Make the bats chase you. They have their own `move` in `caves.s`.
4. Add a fifth region. Bank 4 is empty, and waiting for one.
