# How the C64 makes sound

The Commodore 64's sound chip has only three voices, and people still write music for it. Each voice can take four shapes, every note rises and fades the way you
ask, and a filter can sweep through all of them. That was a lot for a home computer of 1982.
People who write about the chip call it the **SID**.

If you haven't read [How the NES makes sound](sound.md), start there: it explains what a wave, a
voice and a note are. This guide is about what is different here.

In **Sound**, click **Voice 1** or **Filter** to read what each is for. Rest the pointer on one of the latest
writes, and a card explains the register it went to, bit by bit.

## Play a note yourself

You don't need a game for this. BASIC can store a number anywhere, with `POKE`, and the chip
listens from address 54272, which is `$D400`.

1. [Open BASIC in
   Split](https://benjamin-small.github.io/sixty-five-o-two-emulator/#view=split&program=basic)
   and choose the **Sound** tab. All three voices are silent. To hear what follows, press
   **Sound off**, which then says **Sound on**.
2. Click the screen, and type this with Return after each line. It sets the volume to 15 of
   15, and the first voice's pitch to an A:

   ```basic
   POKE 54296,15
   POKE 54272,69:POKE 54273,29
   ```

   Nothing plays yet.
3. Ask for a note that takes 9 seconds to fall, and start it:

   ```basic
   POKE 54277,13
   POKE 54276,33
   ```

   **Voice 1** draws its wave, a sawtooth. Beside it is the note's curve, with a dot at where
   the note is now. Watch the dot go down.
4. Before it gets to the bottom, let go of the note with `POKE 54276,32`. It ends at once.
   `POKE 54276,33` starts it again.
5. Press **Pause**. Under **Latest writes** is all you told the chip, in words. Choose the one
   that says **a note, sawtooth**. The code panel shows the instruction in BASIC that did it for
   you, a `STA`.

Why 69 and 29? The chip counts to 16,777,216 for each wave, 985,248 times a second, and you say
how much to add each time. An A of 440 waves a second takes 7,493, and that is 29 × 256 + 69. On
the NES a bigger number was a lower note. Here it is a higher one.

## How a note rises and fades

Hit a piano key and the note is loudest at once, then fades. Blow a flute and it swells, and stays
for as long as you blow. Most of what tells the two apart is that shape. Here each note has one,
in four parts:

| Part | What happens | How you say it |
|---|---|---|
| Attack | It rises from nothing to full | One of 16 speeds, from 2 ms to 8 seconds |
| Decay | It falls to the level you chose | One of 16 speeds, from 6 ms to 24 seconds |
| Sustain | It stays there while the note is held | One of 16 levels |
| Release | You let go, and it fades to nothing | One of 16 speeds, as for decay |

The curve in the panel has these four parts, and its words use these names, in brackets. That is
all in two bytes. The lowest bit of a third one is your finger on the key: 1 holds the note, and
0 lets go. That is why 33 started the note above and 32 ended it.

A real note fades fast at first and then ever slower. The chip does that with one counter that slows down
at 93, 54, 26, 14 and 6 of 255. You can see the bends in the curve.

### See it slowly

1. Type `POKE 54277,9`, for a note that takes 750 ms to fall, and `POKE 54276,32`.
2. Type `POKE 54276,33`, and press **Pause** as soon as you see the dot move.
3. Drag **Speed** down to a tenth or less, and press **Resume**. Now you can follow the dot.
   **Frame** moves it a 50th of a second at a time instead, and **Back** goes the other way.

## Four waves

| Wave | Number for 54276 | Good for |
|---|---|---|
| Triangle | 17 | Flutes, and soft bass |
| Sawtooth | 33 | Brass and strings |
| Pulse | 65 | Tunes. You choose how much of it is high, in 4,096 steps |
| Noise | 129 | Drums, wind, explosions |

A pulse needs its width too, in 54274 and 54275, or it is always high and you hear nothing. The
panel says so. Changing the width while the note plays makes it shimmer, and many C64 tunes do that all the
time.

A voice can also be disturbed by the one before it, and the first by the third. **Sync** starts its wave
over each time the other's does, which sounds like tearing metal. **Ring** turns a
triangle upside down in time with the other, which sounds like a bell.

## The filter

This is what the NES has nothing like. Voices can go through a filter, which takes some of
the sound away: what is above its edge, below it, or all but what is near it. Move the edge while
a note plays and you get the "wow" that this chip is known for.

1. Start a note that stays: type `POKE 54278,240`, then `POKE 54276,32` and `POKE 54276,33`.
2. Send the first voice through the filter with `POKE 54295,1`. It goes silent, as the filter lets
   nothing through yet.
3. Type `POKE 54296,31`. That is the volume, 15, with 16 more for "let through what is low". The
   filter's edge is still as low as it goes, so you hear a dull hum at most.
4. Move the edge up:

   ```basic
   FOR E=0 TO 255:POKE 54294,E:NEXT
   ```

   The picture beside **Filter** goes from low notes on the left to high ones on the right. Its line is
   how much of each gets through, and you can watch it open.
5. `POKE 54295,241` adds strength, 15 of 15: what is near the edge now gets louder. Run the last
   line again.

No two C64s sound quite the same here, as the filter was made from parts that varied. Ours is in
the middle of what people have measured.

## Three voices are even fewer

A tune, a bass and drums already take all three. So C64 musicians got one voice to do the work of several. The best
known trick is to go round the notes of a chord, 50 times a second, on one voice. You hear a
bubbling chord. Games take a voice away from the tune for each effect, as on the NES.

Our own programs show three ways to share them out, with the same short routine,
[`sid.s`](../roms/shared/sid.s):

- [Turnip Patrol](../roms/turnip-patrol#how-it-sounds) has no tune, only a beat that quickens. Its
  effects are in order of importance.
- [Pellet Eater](../roms/pellet-eater#how-it-sounds) tells you how full your cheeks are, by ear.
- [Koi Pond](../roms/koi-pond#how-it-sounds) has a tune in all three voices, with a moving filter, and
  lends one of them to each drip.

## In the console, and without the page

`voices` in the console lists what each voice does, and the filter. `writes` lists the orders. In
`emu6502 debug`, `voices` shows both. Try it on `examples/note-c64.prg`, whose
[source](../examples/note-c64.s) starts three notes, one of each kind that this guide talks about.
`emu6502 sound game.prg --wav out.wav` saves what a program plays.

A `poke` in the console isn't the same as one in BASIC. The console changes the number that the
chip holds, and nobody presses the key. So `poke d401 3a` changes a note that is playing,
and `poke d404 21` doesn't start one.

In Rust, the chip is `c64.sid`, all of it public, and `c64.sid.note(voice)` says what a voice plays or why
it is silent. From JavaScript those are `c64.sid` and `c64.notes`. On the page, `c64` in the
browser's own console is the running machine.
