# Watching a sprite take its time

A sprite is a small picture that the C64's video chip moves over the screen by
itself. A program says what it looks like and where it goes, and never has to draw
it. But it isn't free: on every line a sprite covers, the processor has to stop while
the chip reads it.

Here you put a sprite on the screen with a few lines of BASIC, then stop time
partway down it and watch that happen.

![Line, paused partway down a sprite](sprites.png)

## Make one

1. Open [BASIC in Inside](https://benjamin-small.github.io/sixty-five-o-two-emulator/#view=inside&program=basic),
   and click the screen so that it takes what you type.
2. A sprite's shape is 63 bytes. Fill some memory with 255, which is all dots:

   ```basic
   FOR I=832 TO 894:POKE I,255:NEXT
   ```

3. Say where the shape is. The chip counts in steps of 64 bytes, and 832 is step 13:

   ```basic
   POKE 2040,13
   ```

4. Say where the sprite goes, across and down, and make it yellow:

   ```basic
   POKE 53248,100:POKE 53249,100
   POKE 53287,7
   ```

5. Switch it on:

   ```basic
   POKE 53269,1
   ```

There's a yellow square over your text. The text is still there underneath.

## Look at it

Open the **Sprites** tab, at the bottom right. It has a box for each of the eight, and
only 0 is on. Choose it:

- A white line goes around the square on the screen.
- **Place** is what you typed: x 100, y 100.
- **Touched** says "The picture" if your text is under it. A game uses that to notice
  that something has been hit.
- **Shape** leads to the bytes in Memory.

Further down is what the program has set. Change **x** to 200: the page pauses, and when you
press **Frame** the square has moved. Then press **Resume**. BASIC never set it again, so
it stays there.

## Stop in the middle of it

The picture is drawn a line at a time, 312 lines and 50 times a second.

1. Drag **Speed** down to about 1,000 cycles a second. The picture now takes 20 seconds, and
   a bright mark shows where the beam is.
2. Wait until the beam is about halfway down the square, then press **Pause**. If you miss
   it, press Resume and wait for it to come around.
3. Open the **Line** tab.

A line is 63 clock cycles, and the strip has all of them, from left to right. In each, the
video chip has the first half, and the processor normally has the second. The three rows
are the chip's two halves and the processor.

What is pale hasn't happened yet on this line. It is left from the line before.

## Go through one line

Point at any cycle, or move along with the arrow keys, and the words below say what
happened on it. **Follow** goes back to the cycle that ran last. Look at these:

| Cycle | What happens |
|---|---|
| 11 to 15 | The chip reads some memory only so that it isn't forgotten. The memory of a C64 loses what it holds unless it is read now and then |
| 16 to 55 | The chip reads the dots of your text, 8 at a time |
| 55 | The processor has to wait. The chip needs the second halves soon, and asks three cycles early in case the processor is in the middle of writing |
| 58 | The chip reads where the shape of sprite 0 is, from 07F8. That's the 2040 you typed, in hexadecimal. In the second half it reads the first 8 dots |
| 59 | It reads the other 16 dots, one byte in each half |
| 60 | The processor runs again |

So one sprite cost five cycles of 63, on this line and on every other that it covers.

Now watch it happen. Press **Cycle** until the title says cycle 54, then a few times more.
Under the registers it says "waiting for sprite 0", and the address of the next instruction
stays the same. Then the processor carries on as if nothing had happened.

Every eighth line is different. The chip then also reads a new row of characters and their
colors, and the processor waits from cycle 12 to 54. People call that a "bad line".

## Then try all eight

Drag Speed back to the right, press Resume, and type:

```basic
FOR I=0 TO 7:POKE 2040+I,13:NEXT
FOR I=0 TO 7:POKE 53248+2*I,30+30*I:NEXT
FOR I=0 TO 7:POKE 53249+2*I,100:NEXT
POKE 53269,255
```

Stop in the middle of them again. The processor now waits from cycle 55 until cycle 10 of
the next line, 19 cycles in all, or a little less if it was in the middle of writing. On a
line that also needs a new row, it is left with one.

That's why games use sprites with care, and why some switch the screen off while they
load.

## Twelve from six

Eight sprites aren't many. But a sprite that has been drawn is free again, and the picture
is drawn from the top down.

1. Open [Koi Pond in Split](https://benjamin-small.github.io/sixty-five-o-two-emulator/#view=split&program=koi-pond).
   There are twelve koi, a duckling, and sometimes a ring on the water. That's fourteen.
2. Open the **Sprites** tab and choose sprite 2. Two koi are outlined, one in each half of the
   pond. They have different colors and face their own ways, but they're the same sprite.
3. The panel lists both, as "time 1 of 2" and "time 2 of 2". Under those is what the program
   has set now, which is only ever one of them.
4. Open the console and type:

   ```
   break change_koi
   ```

   It pauses with the beam at line 190, just below the upper koi. This is where the program
   gives the six sprites their second places. It has nine lines to do it in, or the lower
   koi would be late.

Try a koi that's crossing a leaf, too. Its outline goes all the way around, but the leaf is
in front, because the sprite is behind the picture. The panel says so.

[Koi Pond's guide](../roms/koi-pond) explains how it does this, and how a koi knows that
the duckling touched it.

## The same without the page

[`emu6502 debug --machine c64`](cli.md) has `line` and `sprites`, and so does the page's
[console](console.md). For your own scripts, `trace --cycles --json` says what the chip
read on each cycle, and [the JavaScript API](../crates/wasm/README.md) has the same.
