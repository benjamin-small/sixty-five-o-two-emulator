# How the NES makes sound

Three minutes of music on a CD takes 30 megabytes. Most cartridges for the Nintendo
Entertainment System (NES) held less than half a megabyte. So a game holds something closer to
sheet music, and the console has a chip that can play an instrument. Five of them, in fact. The
program says which note, how loud and what kind of sound, a few numbers at a time, and gets on
with the game.

[Open Deep Roots in
Split](https://benjamin-small.github.io/sixty-five-o-two-emulator/#view=split&program=deep-roots)
and choose the **Sound** tab to see everything below as it happens. You don't need sound on for
that. To hear it, press **Sound off**, which then says **Sound on**.

## A sound is a wave

A speaker is a cone that moves in and out. Push it once and you hear a click. Push it 440 times
a second and you hear a note: the A that orchestras tune to. Faster is higher. Twice as fast is
the same note an octave up. How far it moves is how loud it is.

*How* it moves in between is why a flute and a trumpet don't sound the same on the same note.
Each of the chip's five **voices** moves the cone in its own way:

| Voice | Its wave | Good for |
|---|---|---|
| Pulse 1 and 2 | Jumps between high and low | Tunes, and a second line under them |
| Triangle | Climbs and falls in 32 steps | Bass. It has no volume: it plays or it doesn't |
| Noise | Jumps at random | Drums, wind, explosions |
| Recording | Whatever the cartridge holds | A drum or a word, as it takes a lot of room |

People who write about the chip call it the **APU**, and the recorded voice the **DMC**.

A silent voice draws a straight line. The triangle often stops partway up, and its line stays there:
only a cone that moves makes a sound.

## Numbers in, notes out

The chip answers to 22 addresses, from `$4000`. Each voice has four, and storing a number at one
is how a program gives an order:

| Addresses | What they are for |
|---|---|
| `$4000`–`$4003` | Pulse 1 |
| `$4004`–`$4007` | Pulse 2 |
| `$4008`–`$400B` | Triangle |
| `$400C`–`$400F` | Noise |
| `$4010`–`$4013` | Recording |
| `$4015` | Which voices are switched on |
| `$4017` | How the chip keeps time |

These are the orders that play a G on the first pulse, from
[`examples/note.s`](../examples/note.s):

```
        LDA #%10111001          ; high for half of each wave, until told to stop,
        STA $4000               ; at volume 9
        LDA #<284               ; 1,789,773 / 16 / (284 + 1) is 392 waves a second,
        STA $4002               ; which is a G
        LDA #>284
        STA $4003               ; this starts the note
```

You don't ask for a note by name. The chip has a clock that ticks 1,789,773 times a second, and
you say how many ticks to wait before the wave moves on. A bigger number is a longer wait, so a
lower note. The number doesn't fit in one byte, so it goes in two, and the second one starts the
note.

### See it

1. Open [Deep
   Roots](https://benjamin-small.github.io/sixty-five-o-two-emulator/#view=split&program=deep-roots)
   and choose **Sound**. Each voice has its wave, its note and how loud it is. All the waves are
   a 60th of a second wide, so a higher note has more of them.
2. Press **Only this** beside **Triangle**. With sound on, the bass is all you hear. The others
   are still playing, and still drawn: muting is like covering one ear, and the game can't tell.
   Press it again for all of them.
3. Press **Pause**. Under **Latest writes** are the last 64 numbers that the chip was given, and
   what each one told it to do. Choose one that says **start a note**. The code panel shows the
   instruction that gave the order, in a routine called `start_note`.
4. Open the console, type `break start_note`, then `continue`. It stops when the game is about
   to play its next note. Type `out` to let the routine finish, then `writes` to see what it
   did.

## Things a voice does by itself

A program that had to shape every sound by hand would have no time for the game. So each voice
has some small helpers, which are nothing more than counters. The panel uses plain words for
them, with these names in brackets:

- **Duty.** How much of each wave of a pulse is high: an eighth, a quarter, half or three
  quarters. An eighth is thin and nasal, and half is round and hollow.
- **Envelope.** Fades a note from full volume to nothing, like a plucked string.
- **Sweep.** Slides a pulse up or down. It is behind many jumps and lasers.
- **Length counter.** Ends a note after a while, so that the program needn't come back to do it.
- **Linear counter.** A second, finer timer that only the triangle has.

The triangle and noise break some of these rules. The triangle can't fade. Noise has no pitch
that you could sing, only 16 speeds, from a hiss down to a rumble. It gets its random jumps by
shuffling 15 bits.

A recording is different again. Each bit of it nudges the cone up or down, and the chip fetches
it from the cartridge a byte at a time. The processor has to wait while it does, so the game
runs a little slower.

### Try it yourself

Everything can be changed while it is paused. In the console:

1. Type `pause`, then `voices`. It lists what each voice is doing, or why it is silent.
2. Type `poke 4015 04`. A `poke` changes the number that the chip holds, but isn't the same as
   the program writing it, and `4015` is one where that matters: nothing changes.
3. Look for a voice that is playing. If it is **Triangle**, type `poke 400a ff`, and see its
   wave get wider or narrower, and its note change. The next note that the game starts puts it
   right.

The panel is always about now. When you step back, it goes back too.

## Five voices are not many

A game wants music, and a sound for everything that happens. Deep Roots does what most games
did. A tune plays on all the voices it needs. When the mole eats a seed, the sound for that
takes the second pulse for a moment, and the tune goes on counting without it. When it is over,
the tune has it back, at the right place. You rarely notice.

[How Deep Roots does it](../roms/deep-roots#how-it-sounds) goes through the code, and [Night
Train](../roms/night-train) has an engine whose beat follows its wheels.

Some cartridges bring voices of their own. Nintendo's MMC5 has two more pulses and another way to play recordings,
and the panel shows those after the console's. Hear them in
[Stained Glass](https://benjamin-small.github.io/sixty-five-o-two-emulator/#view=split&program=stained-glass), where the
cartridge plays two of the organ's three parts.

## Slower and backwards

Below real speed everything sounds lower by as much, as a record does when you slow it with a
finger. Below a tenth there is nothing left to hear. Slow it to 1,000 cycles a second or less,
or pause it, and a line on each wave shows where in it the chip is.

The C64's chip has fewer voices and more tricks. [How the C64 makes sound](sound-c64.md) goes on from here.

## Without the page

`emu6502 sound game.nes --wav out.wav` saves what a cartridge plays as a file. In `emu6502
debug`, `voices` shows what each voice is doing and the latest writes. Try it on
`examples/note.nes`. See [the command line guide](cli.md).

In Rust, the chip is `nes.apu`, all of it public, and `nes.apu.note(voice)` says what a voice
plays or why it is silent. From JavaScript those are `nes.apu` and `nes.notes`. On the page,
`nes` in the browser's own console is the running machine.
