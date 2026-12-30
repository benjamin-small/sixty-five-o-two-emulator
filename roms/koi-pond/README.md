# Koi Pond

Dusk, a pond, and twelve koi. You are a duckling.

![Koi Pond](../../crates/roms/tests/koi-pond.png)

- Swim with a joystick in port 2, or W, A, S and D.
- Touch a koi and it darts away.
- There's no score and nothing to lose. Leave the duckling alone for 20 seconds
  and it swims off by itself.

It is here to show what the C64's video chip can do, with a slow tune to go with it. It is an ordinary C64 program,
[`koi-pond.prg`](../../crates/roms/koi-pond/koi-pond.prg), so it also runs on a PAL
C64 and in other emulators.

## Reading the source

It is about 2,600 lines of 6502 assembly, a fifth of them pictures. If you are new to
assembly, read [Pellet Eater](../pellet-eater) first. Then this order works well:

| File | What to look for |
|---|---|
| `main.s` | Start-up, then `turn`: everything that happens, once per frame |
| `variables.inc` | Everything the program remembers, and how the pond is divided |
| `show.s` | The point of it all: telling the video chip what to show, three times in each picture |
| `koi.s` | How a koi wanders, and how it knows that it was touched |
| `duckling.s` | Speed that builds up and dies away, and swimming without anyone at the stick |
| `paint.s` | Drawing a picture dot by dot, which takes far less room than storing it |
| `shapes.s`, `art.s` | Pictures made of letters, turned over to face eight ways |
| `music.s` | The tune, and a filter that is always on the move |

What it shares with the games is in [`roms/shared`](../shared).

## Three lessons

**Reuse: twelve koi from six sprites.** The video chip has eight sprites, and each can be in
one place. But the beam draws the picture from the top down. Once it has passed a sprite,
that sprite can be moved further down, given another shape and color, and drawn again.

So six koi stay in the upper half of the pond, and six in the lower. Between the halves
are nine lines with no koi. At the first of them the video chip interrupts the
processor, which moves all six sprites in about 300 cycles. The duckling has a sprite to
itself, so it can go anywhere. So has the ring it leaves on the water.

**Order: under the leaves.** The chip has one switch for each sprite: in front of the
picture, or behind it. Behind doesn't mean hidden. Of the four colors in a cell of the
picture, two count as background, and a sprite shows in front of those. The water and its
glints use those two. The leaves and reeds use the others, so koi pass under them. The
program does nothing to make that happen.

The duckling floats over leaves but goes behind reeds. The switch is for the whole
picture, so the program flips it when the duckling gets near them.

**Touching: who, but not whom.** The chip notices when dots of two sprites are in the same
place. It is exact, and costs the program nothing. But it only says which sprites touched
something. If the duckling touches one koi while two others cross, it names all four. And
the duckling always touches its own ring. So the chip only rules koi out. For those that it
names, the program checks if the duckling is near, and then compares the two shapes row by
row. That takes about 1,000 cycles, so it does it for one koi a turn.

There are two more things to see in the reflection. It ripples because an interrupt shifts
the picture sideways on every second line. And the sky has black where the pond has
blue, though they share one background color, because it changes between them.

## How it sounds

The tune is ours too. It is in `music.s`, takes 28 seconds, and then goes round.

**Three voices.** One holds long low notes, one has the tune, and one plays high notes like a
bell. They use only five notes of each octave: D, F, G, A and C. Any of those go well
together, so it doesn't matter how long one note goes on into the next.

**A filter that moves.** The low voice goes through the chip's filter, which takes away what is
above its edge. In each turn `move_filter` moves that edge by an eighth of a step, up for 12
seconds and then down. So the same notes get slowly brighter and darker.

**Drips.** Each time the duckling leaves a ring on the water, you hear a drip. There is no
fourth voice, so it borrows the bell's. The tune goes on counting meanwhile, and the bell comes
in again with its next note, still in time.

To hear it, press **Sound off** on the page, which then says **Sound on**. The **Sound** panel in
Split and Inside shows each voice at work. To save 30 seconds of it playing by itself:

```sh
cargo run -p emu6502-cli -- sound crates/roms/koi-pond/koi-pond.prg --seconds 30 --wav pond.wav
```

## Watching it run

Open [Koi Pond in Split](https://benjamin-small.github.io/sixty-five-o-two-emulator/#view=split&program=koi-pond).

- Under **Sprites**, choose sprite 2. Two koi are outlined, as it is both of them.
- Drag **Speed** down until you can see the beam. The lower koi don't move until it is
  between the halves.
- In the console, type `break change_koi`. It pauses at the line where the sprites change
  hands. Press **Resume** to go around to the next.
- Type `poke duck_y 90`. The duckling jumps to the top of the pond.

[The guide to sprites](../../docs/sprites.md) shows what they cost the processor.

## Changing it

Edit the source, then:

```sh
./scripts/build-games.sh
cargo run -p emu6502-cli -- screen crates/roms/koi-pond/koi-pond.prg --frames 500 --png pond.png
cargo test -p emu6502-roms
```

The first command needs [ca65](https://cc65.github.io) or Docker. After a change that alters
what is on the screen, one test will say the picture no longer matches VICE's. Once the
others pass, `./scripts/vice/make-references.sh koi-pond` takes a new one.

Things to try:

1. Give the koi other colors. They are in `koi_colors`, in `show.s`.
2. Draw a boat in `art.s` instead of the duckling.
3. Make the waves bigger, or slower: `prepare_ripple` is at the end of `show.s`.
4. Write another tune in `music.s`. Three tracks of the same length is all it needs.
5. Let koi swim over the whole pond. What happens when seven are level with each other?
