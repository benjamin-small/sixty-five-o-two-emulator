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

## How it sounds

Each region has a tune, and it is in that region's bank with everything else. All of
them were written for this game. They aren't based on any other music.

**A tune** is up to four lists, one for each of the sound chip's voices: two pulses,
a triangle and noise. This is the start of the garden's:

```
tune_melody:
        tone HALF | STEADY | 5, 9       ; Fades one step every nine pictures
        bar G4,3, B4,1, Fs4,2, A4,2
```

A note is a name and how many steps it lasts. 60 times a second, `play_sound` counts
down what is left of each voice's note. When that gets to 0 it reads the next one and
writes four numbers to the chip, which plays it without any more help. The last line of
a list goes back to the first.

**An effect** is the same kind of list, but it ends. `effects.s` has five: digging, a
wall, a seed, and two at once for a creature. When the mole starts to dig, the game says
`lda #DIG` and `jsr play_effect`, and gets on with its turn.

**A borrowed voice** is how both fit in a chip with so few. A seed uses the second
pulse, which every one of the tunes uses too. While the effect lasts, the tune still
counts its notes on that voice, but doesn't write them to the chip. So when the effect
is over, the tune is where it would have been, and its next note is heard on time.

Three more things to look for:

- The tune is played from the interrupt that comes with each picture. Drawing a
  new screen takes the game several pictures, and the tune doesn't wait for it.
- A tune must stop before its bank goes away. If not, the notes would be read from the
  same place in the next bank, where something else is. See `change_region` in
  `screens.s`.
- The echo in the crystal caves is the melody's own list, read by a second voice a
  little later.

To hear it, press **Sound off** on the page, and to see it, choose the **Sound** tab in Split.
[How the NES makes sound](../../docs/sound.md) explains what is there. To save the garden's tune as a file, with the start of the demo over it:

```sh
cargo run -p emu6502-cli -- sound crates/roms/deep-roots/deep-roots.nes --seconds 15 --wav garden.wav
```

## Reading the source

It is about 3,100 lines, over a third of them maps and pictures. If you are new to
assembly, read [Pellet Eater](../pellet-eater) first. Then this order works well:

| File | What to look for |
|---|---|
| `game.cfg` | The cartridge's banks, and what goes in each |
| `cartridge.s` | Switching banks, in five writes |
| `region.inc` | Every region starts with the same table, so any of them will do |
| `main.s` | Start-up, then `turn`: the whole game, 60 times a second |
| `variables.inc` | Everything the game remembers, and what the battery keeps |
| `garden.s` | A region: its maps and shapes drawn as text, its snails, and its tune |
| `screens.s` | Going somewhere new, in the dark |
| `mole.s` | Walking, digging, and leaving by the edge of the screen |
| `creatures.s` | Asking the bank in view to move its own creatures |
| `saving.s` | Telling a saved game from the noise in new memory |
| [`sound.inc`](../shared/sound.inc), `effects.s` | How a sound is written down, and five of them |
| [`sound.s`](../shared/sound.s) | Playing them, a picture at a time. Night Train uses it too |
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

`break start_note` stops each time a voice is about to play a note.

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
4. Write the garden another tune. A test checks that its voices are as long as each
   other, and that every note is in its key.
5. Add a fifth region. Bank 4 is empty, and waiting for one.
