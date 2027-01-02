# Design

## What was tried first

The whole chip was sketched in throwaway code. Three test programs for it are in the collection that
we already download, and all three run:

| Program | What it showed |
|---|---|
| `mmc5test_v2` | Sprites, the background and the program each get their own shapes. With the chip's memory on, each tile gets its own |
| `mmc5test` | Interrupts on the right lines |
| `exram` | Code that runs from the chip's own memory |

They report with pictures, and there is no other emulator's picture to compare them with, so they were
read by eye and against their source. A cartridge built for the sketch also showed that:

- An interrupt asked for at line 40 comes at line 40, and at line 239 at 239. None comes at 240.
- Both sides of the split are right in all 240 lines, at four places of its scrolling.
- The chip's pulse has the same pitch and loudness as the console's own.

Then the sketch was broken on purpose, to see what the three programs would notice:

| Broken | Noticed? |
|---|---|
| Counting starts a line early | Yes |
| The sprites' and background's shapes swapped | Yes |
| The chip thinks sprites come one shape late | Yes |
| The program sees the wrong one of the two sets | Yes |
| Colors for each tile ignored | Yes |
| One bit of a tile's bank ignored | **No** |
| The chip's memory can be written at any time | **No** |
| The chip doesn't hear that the picture ended | **No** |
| It takes too long to notice that the video chip rests | **No** |

So those last four need small cartridges of our own, and so do the split and the sound, which none of the
programs use.

**Speed:** cartridges we already run were at most a few percent slower, which is hard to tell from
chance. With everything the MMC5 has switched on, it ran at 8.9 times real speed.

## The chip only knows what it hears

Nobody tells the real chip which line is being drawn, or whether a read is for a sprite. It works that out from
the addresses the video chip sends, and ours does too:

- **A new line** begins when the same screen address is read three times running. The video chip does that only at
  the end of a line, where it reads the next line's first tile twice for nothing, and then for real.
- **Sprites** are reads 128 to 159 of the line. All others are for the background.
- **Between pictures** nothing is read. After three of the processor's cycles without a read, the
  chip knows that the picture is over.
- The program tells the video chip how tall sprites are, and whether to show anything, by writing to `$2000`
  and `$2001`. Those writes go past the cartridge as well, and it remembers them.

The alternative is for our video chip to say "this read is for a sprite". That is simpler, but then the emulator
would explain something other than what the hardware did, and it would hide the cases where the real chip is fooled.

**The sketch found a trap.** If a program never moves the video chip's address between pictures, the last two
reads of one picture and the first of the next are the same address. That makes three, and the count began a line early. So the
chip forgets what it heard last when it notices a rest.

## What changes in the cartridge code

| Today | With this |
|---|---|
| Boards hear writes from `$6000` up | From `$5000` up |
| Reading never changes a board | `Cartridge::read` can. Reading `$5204` clears an interrupt, and reading `$FFFA` says that the picture ended |
| Nothing happens in a cycle without a read or write | `Cartridge::tick`, for noticing rests and for sound |
| A screen is the console's, or extra memory | The chip may answer by itself, tile by tile |

`peek` stays as it is: looking never changes anything, and the chip never hears it.

`Board::Mmc5` holds an `Mmc5`, with every register and everything it has worked out, all public. It is in a `Box`, as it
is far larger than any other board's, and every copy of a machine would pay for that.

The 1 KB of memory is `cartridge.extra_screens`, which is where memory for screens is already kept. So it is saved,
restored and stepped back with everything else.

## Banks

**Banks are always counted in the smallest size**, 8 KB for the program and 1 KB for shapes, whatever
size is in use. A 16 KB piece shows as two banks side by side. The MMC1 already works this way here. It
means that bank 12 stays bank 12 when a program changes the size, so breakpoints, names and comments stay
where they were put.

**Memory among the program.** A window from `$8000` up can show cartridge memory. `Window.chip` already has a way to
say so. `bank_at` gives no bank there, as bank numbers are for the program.

**Two views of the shapes.** `picture_windows()` is what sprites see, and a new
`background_windows()` what the background sees. On all other boards they are the same.

`show_bank`, which the debugger uses to look at a bank that isn't in view, puts it at `$A000`, or in the piece that `$A000` is part of.
In the one arrangement where everything is a single piece, that moves the whole program, as on AxROM.

**How much memory a cartridge has.** Files in the older format don't say, and some games need more than the usual 8 KB. So
those get 64 KB, the most the chip can use. Files in the newer format get what they say. With a battery, all of it is saved.

## Screens

`screens()` gives a number for each of the four places. 0 and 1 are the console's, and 2 is the chip's own
memory. Fill mode is **4**, as 3 already means a cartridge's second extra screen. `mirroring()` uses the usual names where they fit,
and `Chosen` where they don't.

## Each tile by itself

Normally the video chip reads which tile comes next, then its colors, and then its shape in two halves. With this on, the chip in the cartridge
remembers where the first read was, and looks up the same place in its own memory:

```
 bits 7-6   which colors    answers the second read
 bits 5-0   which 4 KB      picks the bank for the third and fourth
```

So the console asks its usual four questions and gets better answers. Since the tile's own number picks
one of 256 shapes, and those six bits one of 64 banks, there are 16,384 to choose from. A register adds two
more bits for the largest cartridges.

The Tiles panel shows shapes by bank, and can't show 64 at once. It stays on what the background would see without
this. The Cartridge panel says that each tile picks its own, and marks the banks that are in the picture now.

## The split

The chip counts the tiles in each line. On one side of a given column it answers with tiles from its own memory, scrolled up
or down by its own amount, and shapes from a bank of its own.

**One thing isn't known.** The first two tiles of a line are read at the end of the line before. For the top line of the picture, that happens before the chip
has noticed that a picture began, and it only notices during the third. Ours draws those three as if there were no split, and the first two without
colors and shapes of their own. Most televisions hid that line.

The split counts its own lines. It takes the first from `$5201` when a picture begins, so a change in the middle of a picture
waits for the next.

It only decides the row of tiles. The chip can also say which of a tile's eight lines to draw, but only if a board connects
three more wires, and [no game's board did](https://www.nesdev.org/wiki/MMC5#Vertical_Behavior). So that comes from the video chip,
as on Nintendo's boards, and the story in Stained Glass goes up a row of letters at a time.

## Sound

The two pulses are like the console's, with three differences: they can't slide, very high notes aren't cut off, and fading goes
by a clock of their own, about 240 times a second. The third voice plays a number from 0 to 255 directly, or takes it from bytes that the program reads.

`Nes::voices()` lists eight voices for this board and five for others. Eight is the most that `Levels` holds,
so nothing in the sound code has to grow. How loud the chip is beside the console depended on the
wiring. The documentation says that its pulses matched, and ours do. For recordings there are only estimates, and the docs will say so.

## On the page

The Cartridge panel, for this board only, gets a list under the banks:

```
 The chip itself
   Its memory      a screen | colors and shapes for each tile | data
   Screens         first, second, its own, filled with tile 25
   Split           left of column 10, 100 lines down, bank 2
   Line            57 of the picture, interrupts at 120
   Multiplier      12 × 30 = 360
```

Where sprites and the background see different shapes, "The video chip sees" becomes two rows: **Sprites see** and **The
background sees**. Cartridge memory shows as a chip of its own when it is among the program.

Each register gets an entry in `crates/facts`, so hovering over `STA $5105` says what that store will
do. There are about 30.

## Stained Glass

Made like our other cartridges, with `ca65`, from drawings and music of our own. 64 KB of shapes at most.

- The window: one picture that fills most of the screen, with a color for each pane. A is the switch: without the chip's help, each
  square of four tiles has to share its colors, and the panes bleed into each other.
- The story: a few sentences that we write, on the right, going up by means of the split.
- The organ: the chip's two pulses, with the console's triangle as the pedal.
- It plays by itself, and its code is written to be read.

A person has to judge how it looks and sounds.

## How we know it is right

| | Public test programs | Our own small cartridges |
|---|---|---|
| Banks of shapes, in two sets | Yes | Every size, and every bit |
| Banks of the program, and memory among it | No | All of it |
| Line counter | Partly | Each line, the trap above, and every way the count ends |
| The chip's memory | Partly | When it can be read and written, in each of its four uses |
| Colors and shapes for each tile | Yes | Every bit |
| Split | No | All of it |
| Multiplier | No | All 65,536 pairs |
| Sound | No | All of it, against the console's own pulses |

Our own tests can only show that we built what is published. So this needs trying with games that people
own, *Castlevania III* first, and the docs will say so.

The three programs have no license, so they are downloaded and never committed, like the rest of that collection. They need a picture to
judge by. We keep a checksum of each picture that a person has looked at, and not the picture.

## Sources

The [MMC5](https://www.nesdev.org/wiki/MMC5) and [MMC5 audio](https://www.nesdev.org/wiki/MMC5_audio) pages of the NESdev wiki. No
emulator's code was read.
