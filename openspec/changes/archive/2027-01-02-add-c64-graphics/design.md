# Design

## Context

The video chip already draws every character mode, 8 pixels a cycle, and pauses the
processor while it fetches a row. Sprite registers are stored and nothing more. Bitmap
modes draw black.

A prototype, thrown away since, answered the risky questions. It was written from
[Christian Bauer's article](https://cebix.net/VIC-Article.txt) on the chip, as the code
here was, and added about 300 lines. VICE was only run and compared with. None of its
code was read.

| Question | Measured |
|---|---|
| Public test programs for this chip, of the 157 that can run here: match VICE **today** | 49 |
| Match with the prototype | 121 |
| Existing C64, game and Lorenz tests that broke | 0 |
| Cycles a reading processor loses on a line to 1, 4 and 8 sprites | 5, 11, 19 of 63 |
| The same with 8 sprites on a line that also fetches characters | 62 of 63 |
| WebAssembly in Node.js, no sprites: today, and prototype | 24 and 19 times real speed |
| Eight sprites on almost every line, over a bitmap: first version, and second | 5.9 and 8.8 times |
| That worst case in the page, slowed 4 and 6 times, in every view | real speed |

There are 169 programs. VICE can't run 12 of them with our free ROMs either, so those
prove nothing. The timings are from a busy computer, so read them as rough.

## Decisions

All of these are mine unless the proposal lists them for the owner.

### Follow the chip's rules on each cycle

Three ways were considered:

1. **Draw sprites over each finished picture.** Simple and fast. But no reuse, no changes
   partway down, wrong timing, and nothing to watch.
2. **Draw a line at a time,** and take the cycles in one lump. Most games would work.
   Anything that changes partway along a line wouldn't, and the Line panel would have to
   make up its contents.
3. **Do what the chip does, when it does it.** Chosen. Tricks then need little or no code
   of their own. In the prototype all or nearly all of VICE's programs matched for reusing
   sprites, squashing them, new colors on every line ("FLI"), pushing the picture down,
   sliding it sideways, and opening the borders.

### Where to stop

A wrong cycle can break a game. A wrong pixel for one instant can't. So timing, touches
and tricks must be exact. What may stay different, listed in `docs/testing.md`:

- A few pixels where a program changes something partway through a character: 4 to 174 in
  the tests that change mode, and 531 in the one that changes where characters come from.
- The light pen, which needs hardware we don't have.
- A fault that makes some real C64s crash during one scrolling trick. Copying it would
  make programs fail at random.

The rest of the prototype's 36 differences are to be fixed, or listed with a reason. Most
are at the very edge of a line. The finished work must match at least as many as it did.
With sprites built, 144 of the 157 match, and the 13 that don't are of the first two kinds.

### Mistakes in what we have now

The same tests found four in the code that is already here, and building this found the
last one. They get fixed first:

- Switching between 24 and 25 rows partway along a line can open or close the top and
  bottom borders on the wrong line.
- With 38 columns, a late change to the right border is missed.
- When a row is forced late, its first three characters get a fixed color. A real C64
  uses whatever the processor has on its wires.
- Reading the screen as text gives nonsense while a bitmap is showing.
- When a row is forced late, its pixels start one cycle too early.

### Sprites are plain, public state

`vic.sprites` holds eight `Sprite`s, each with its counters and the pixels it is about to
draw. `vic.touched_sprites` and `vic.touched_picture` are the two records of touches. A
program clears those by reading them, so looking uses `peek`, which doesn't.

When a change to a sprite's register shows was measured, as nobody has written it down:
color from the second of the 8 pixels, width and priority from the seventh, multicolor
from the eighth, and position on the next cycle.

The edge of the line, where the chip is busy fetching a sprite it may also be drawing,
was measured too, from VICE's programs and a record made on a real C64 that comes with
one of them. From place 355 the first sprite stays at the same dot, from 362 it isn't
drawn, and from 367 it can be drawn again with its new row. For each of the others it is
16 further on.

Three more things turned out to matter, and are in the state as well:

- **`vic.missed_byte`.** The chip goes through the motions of fetching sprites that aren't
  shown. If a program then has one start at the very end of a line, one line of it is
  whatever the chip read, which can be what the processor was reading.
- **`vic.refresh`.** The chip reads five places on each line only so that memory doesn't
  forget them. Programs can see that by reading an address where nothing is connected.
- **An opened top or bottom border keeps the colors of the last character** the chip
  drew, and only its dots are empty.

### Two records for people to look at

- **`vic.line_cycles`:** what the chip read in each half of all 63 cycles, from where,
  whether it asked the processor to wait, and whether the processor did. It may finish
  writing first, so those two differ. Like the picture, it is part this line and part the
  one before.
- **`vic.sprites_shown`:** each time a sprite started in this picture, with its place, its
  shape as it was fetched, what it touched, whether any of it was in sight, and whether
  the program changed it partway down. The last whole picture's list is kept too. Without
  this, a reused sprite only shows where it was last. `vic.sprites_in_picture()` puts the two
  lists together for the picture as it is, with the beam partway down.
  How a sprite looks is taken from when the beam first gets to it. One that has moved can
  have some rows from each picture, and is then listed at both places.

The prototype's record cost nothing that could be measured. The finished one says more and
takes 1 to 4% longer without sprites, and 9% with eight on almost every line. That leaves it
at 8 times real speed. Nearly all of it is there whether or not anyone looks.

### What the page shows

**Sprites** is in Split and Inside. **Line** is in Inside, where people step by cycle. On
the C64, Memory stays the tab that opens first, as many programs have no sprites.

```
 Memory  Map [Sprites]                      6 on, shown 13 times in this picture
 +--------+--------+--------+--------+
 |  ><((o |  ><((o |  ><((o |  ><((o |    Sprite 2, shown twice
 |   0    |   1    |  [2]   |   3    |    Place    x 120, y 90  and  x 64, y 170
 +--------+--------+--------+--------+    Shape    from 2480
 |  ><((o |  ><((o |   ..   |   ..   |    Colors   orange, white, black
 |   4    |   5    |  off   |  off   |    Order    behind the picture
 +--------+--------+--------+--------+    Touching sprite 0, and the picture
```

Choosing a sprite outlines it on the screen everywhere it was shown, and its address opens
in Memory. Shapes are drawn in their own colors.

```
 Line 99   cycle 58 of 63
 1         11   16                                     55 58          63
 [3 4 5 6 7][ r ][ . . . dots, one byte a cycle . . . ][   0  1  2    ]  chip, first half
 [3 4 5 6 7][   ][ . . . characters and colors  . . . ][   0  1  2    ]  chip, second half
 [ waits   ][ ===][ waits on lines that need a new row ][ waits        ]  processor

 Cycle 58: the chip reads where sprite 0's shape is, from 07F8. The processor has
 waited since cycle 55, as the chip needs three cycles to be sure of the bus.
```

Colors and labels both tell the kinds apart. **Chips** says in words where a bitmap's dots
and colors come from, and **Bus** says what the processor is waiting for.

A place, a color and the five switches can be changed there, which pauses, as in the other
panels. A change shows when the picture is next drawn, and the program may set its own
again. A sprite the beam is partway down counts as being in sight, and is outlined whole.

At full speed Line only shows where the machine happened to be, four times a second. It
says to pause. Nothing can wait for a line yet, so the guide slows the machine down and
pauses when the beam gets there.

The chip can use RAM where the processor sees a ROM or other chips. Memory shows what the
processor sees, so the panel then says where a shape is without a link to it.

Scripts get the same from `spritesInPicture()` in JavaScript, `line` and `sprites` in both
consoles, and `video_chip` in `trace --cycles --json`.

Left out to keep this small: editing shapes, and a C64 version of the NES's Tiles panel.

### Koi Pond

Twelve koi, drawn with six sprites used twice, swim in a pond drawn dot by dot. Some pass
behind the reeds and leaves. You steer a duckling with the joystick, or watch it swim by
itself, and koi it touches dart away. It has no score, and no sound. Its guide has one
short lesson each on reuse, order and touching. The program draws the pond itself, which
keeps the file under 8 KB: it is 4.7.

Two things change partway down the picture besides the sprites. The background goes from
the black of the sky to the blue of the pond, and the sky's reflection ripples, because
an interrupt shifts it sideways on every second line. The program may take 5,500 cycles
a turn, well short of the 9,800 there are before the beam reaches the reflection.

The video chip says which sprites touched something, but not what, and the duckling always
touches its own ring. So for a koi the chip names, the program also checks that the duckling
is near, and then compares their shapes row by row, for one koi a turn. Otherwise koi that
only touch the ring, or each other, would dart away too.

A whole game would be a change of its own. Adding sprites to Turnip Patrol would spoil the
lesson it teaches now.

### Checking it

- **Our own programs, with pictures from VICE,** as now. About ten more: sizes and colors,
  order, touches, reuse, both bitmap modes, new colors on every line, opened borders, and
  stripes that show each cycle sprites take. These are committed.
- **VICE's own test programs,** downloaded by the script and never committed. They have no
  license, and some name an author who keeps the copyright, so they are treated like the
  NES ones. Ten report by themselves whether touches are right, and one whether sprites
  take the right cycles. The prototype passed all eleven.
- **The pictures that come with them don't fit.** They were taken with Commodore's ROMs, and
  116 of 139 differ from what VICE draws with ours. So we take our own in VICE once and
  commit only checksums. That publishes nothing of theirs, and CI needs no Docker.
- **VICE doesn't always draw the same picture.** It takes a slightly different time to
  start a program each time, and 13 of the 157 show that. Each was run 20 times, and every
  picture it drew counts as right. Our test types `RUN` as VICE does, and tries a few
  starting times too. The prototype's comparison used one run, so its 49 and 121 are a
  little low: by the finished rules, the code before this change matches 51.
- **VICE shows a line only once it is finished.** So if a program ends partway along one,
  the test compares that line with the picture before.
- **Lorenz's suite doesn't help.** It has no programs for sprites or pictures. It must
  still pass, as sprites change the processor's timing.

Pictures are never retaken to make a test pass.

### Older requirements

`add-c64-core` and `add-web-page` say that sprites are reported as missing. Neither is
archived, so that is corrected there as this is built, as was done when the page began to
open on Turnip Patrol.

## Risks

- **Speed.** Looking at every sprite for every pixel was too slow. Handling one sprite at
  a time, and skipping those that can't show, was enough. The worst case joins the page's
  speed tests. As built, it runs at 8 times real speed, and 16 times without sprites.
- **No commercial game was tried,** as we don't download them. That the tests stand in for
  real games is an assumption. A person should try their own.
- **VICE could be wrong.** Some of its programs say which real C64s they were checked on.
  We have none to check on.
- **Many games need more than this.** Those that load from a disk still won't get far.
