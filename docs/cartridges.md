# The hardware inside a cartridge

A Commodore 64 is a whole computer, and a game is something you load into it. A
Nintendo Entertainment System (NES) is different. With no cartridge it can't do
anything: it has no program of its own, and no shapes to draw. Those come in the
cartridge, on chips that are wired straight into the console when you push it in.

So a cartridge is not a recording of a game. It is the other half of the
computer, and its makers could put anything they liked in it.

[Open Deep Roots in Inside](https://benjamin-small.github.io/sixty-five-o-two-emulator/#view=inside&program=deep-roots)
to see everything below as it happens.

## What the console leaves to the cartridge

The processor can name 65,536 places, from `$0000` to `$FFFF`. The console answers
for some of them, and the cartridge for the rest:

| Addresses | Who answers |
|---|---|
| `$0000`–`$1FFF` | The console: 2 KB of memory, which shows up four times |
| `$2000`–`$401F` | The console: the video chip, [sound](sound.md), copying sprites, and controllers |
| `$4020`–`$5FFF` | The cartridge, though most leave it empty. The [MMC5](#a-chip-with-a-bit-of-everything) has its registers here |
| `$6000`–`$7FFF` | The cartridge: extra memory, if it has any |
| `$8000`–`$FFFF` | The cartridge: the program |

The video chip has a separate set of addresses, and the cartridge answers there too.
It holds the shapes that everything on the screen is made of.

That leaves 32 KB for a program and 8 KB for shapes. Early games fit in that. Later
ones needed far more, and no new console could be sold for each game. The answer was
to put a chip in the cartridge that changes what the console sees.

## Bank switching

Divide a big ROM into equal pieces, called **banks**. Show the processor one or two of
them at a time, and give the program a way to ask for another. The processor can't
tell. It reads `$8000` as it always did, and something else answers.

```
                      $8000           $C000
 The processor sees  [ bank 2       ][ bank 7       ]
                          |               |
 The cartridge has   [ 0 ][ 1 ][ 2 ][ 3 ][ 4 ][ 5 ][ 6 ][ 7 ]
```

How do you ask? You write to the ROM. That sounds like a mistake, as a ROM can't be
written. But the write still goes out on the wires, and the chip in the cartridge is
listening for it. In the simplest cartridges, storing 2 anywhere from `$8000` up puts bank 2
at `$8000`.

There is a trap. If code switches away the bank that it is in itself, the next
instruction comes from the new one. That is why one bank usually stays put, with the
code that does the switching in it.

*The Legend of Zelda* works this way. Its program is 128 KB, and a chip called the MMC1
shows it 16 KB at a time beside a bank that stays. What gets switched is ROM. The
cartridge has 8 KB of memory too, but that is always in the same place: a battery
keeps it going when the console is off, and it is where your saved games are.

### See it

1. Open [Deep Roots](https://benjamin-small.github.io/sixty-five-o-two-emulator/#view=inside&program=deep-roots)
   and leave it to play by itself. The **Cartridge** panel shows its eight banks, and
   lines from the two in view to where the processor sees them.
2. Before long the mole walks into another region. The window at `8000` moves to another
   bank, and **Latest switches** says which routine did it.
3. Click a bank that isn't in view. The game pauses and the code panel shows what is in it.
   When you press **Resume**, the game gets back the bank it had, and never knows.
4. Open the console, type `break choose_bank`, and press **Resume**. When it stops, step
   through it. This cartridge takes its orders one bit at a time, to save on wires, so
   it needs five writes. Watch `8000` change on the fifth.

An address alone isn't enough to say where something is now. Our tools put the bank
first: `3:8123` is `$8123` when bank 3 is there. A breakpoint can wait for just that.

## Shapes in ROM, or in memory

The video chip draws everything from 8 by 8 shapes, and reads them from the cartridge
as it goes. Cartridge makers had two choices:

- **Shapes in ROM.** The video chip reads them directly. The program can't change one, but
  switching banks changes hundreds at once, in no time at all.
- **Shapes in memory.** The program has to copy them there first, a few at a time, but can
  then change any of them.

The **Tiles** panel shows the shapes the video chip sees now. Those that aren't on the
screen are faint.

Deep Roots has memory. When the mole goes somewhere new, the screen is dark for a moment while
that region's shapes are copied. Night Train has ROM, with eight banks that hold the same
wheels in eight positions. To turn every wheel on the train it writes twice.

## A chip that counts lines

The video chip draws the picture from the top, a line at a time, 60 times a second.
If a program changes something when the picture is half drawn, the top half stays
as it was. That is how a game can have a score that stays still over a
world that moves. The hard part is knowing when.

Some cartridges help. The MMC3 listens to the wires that the video chip reads shapes
through. One of them goes up and down once in every line. The chip counts,
and when it has seen as many lines as it was told, it interrupts the processor.

[Open Night Train in Inside](https://benjamin-small.github.io/sixty-five-o-two-emulator/#view=inside&program=night-train)
and type `break new_part` in the console. Nothing calls that routine. It runs because
the cartridge interrupted, and the picture is only drawn down to the line where it
did. Under **Chips**, the cartridge's counter says how many lines are left.

## A picture that switches its own shapes

Punch-Out!! has a boxer who fills half of the screen, and there are too many shapes in him and the crowd
to see at once. An interrupt would be too slow, as the change comes partway through a line.

So the MMC2 lets the picture do it. Each half of the shapes has two banks. When the video chip
has read shape `FD`, the chip in the cartridge shows the first bank, and after shape `FE` the second. The game
puts those two shapes in its picture wherever it wants the change, and the processor has nothing to do.

With a game on this board, the **Cartridge** panel lists both banks for each half, under
**The picture picks**. These changes aren't in **Latest switches**, as no instruction made them.

## A chip with a bit of everything

The MMC5 is the largest chip that Nintendo put in cartridges, and *Castlevania III* is the best known of some
twenty games that have it. It does all of the above, each a little better, and more:

- **Banks of four sizes.** A program chooses how finely to divide itself up, and its shapes too. Memory can show
  among the program, so code can be unpacked there and then run.
- **Shapes for sprites, and others for the background.** The video chip has room for 512, which both have to share.
  This chip swaps them twice in every line, so each can have its own.
- **Four screens, in any order.** Each of the four places can show one of the console's two, the chip's own memory,
  or a single tile everywhere.
- **Interrupts at a line.** The program names the line, and doesn't have to count down to it.
- **Multiplying.** The processor can't. Here a program stores two numbers, and reads the result.
- **Colors and shapes for each tile.** The console has one set of colors for every four tiles, and 256 shapes for the
  background. With this, each tile picks its own colors, and its shape from over 16,000.
- **A second picture beside the first.** The chip splits the picture from top to bottom, and fills one side from its own
  memory. That side goes up or down by itself, a row of tiles at a time. Nintendo's boards leave the lines within a tile to the
  video chip.
- **Three more voices:** two pulses like the console's, and one for recordings.

Nobody tells the chip what the video chip is doing. It is on the same wires, so it listens. At the
end of each line the video chip reads one address three times in a row, and does so nowhere else. That is how the
chip knows that a line has begun. It counts the reads after that, and so it knows which are for sprites.

It also overhears what a program tells the video chip at `$2000`, as it has to know how large sprites are.

The colors for each tile come from the same trick. For every tile the video chip asks four questions: which tile it
is, what colors it has, and then for its shape in two halves. The chip notes which place the first question is about. It
looks that place up in its own memory, and answers the other three from there. The video chip never
finds out.

With a game on this board, the **Cartridge** panel has two lists once the two differ: **Sprites see** and **The
background sees**. The **Tiles** panel lets you switch between them. Under **The chip itself** is the rest of what it is
up to: what its memory is for, where the picture is split, and which line it has counted to. The **Sound** panel has its voices
below the console's.

One thing isn't known. The first tiles of a picture's top line are read before the chip can have
noticed that a picture began. Ours leaves those two or three to the console. Most televisions hid that line.

### See the MMC5 at work

[Stained Glass](../roms/stained-glass) is a cartridge of ours that isn't a game. It shows what this chip adds.

1. Open [Stained Glass](https://benjamin-small.github.io/sixty-five-o-two-emulator/#view=inside&program=stained-glass).
   Every pane of the window has its own color. Scroll down the **Cartridge** panel to **The chip itself**, which says why:
   its memory has colors and shapes for each tile.
2. Click the screen and press X, which is A on the controller. Now the console is alone, and the colors run into each
   other. **Latest switches** fills up, as `show_third` has to change the background's bank three times in every picture.
   Press X again, and all of that is over.
3. The chip also splits the picture. The story is on columns 20 to 31, and the line it starts at goes up by 8, a row
   of letters. Open the
   console and type `watch story_line`. It pauses at the instruction that moves the whole story.
4. Type `delete story_line`, and then `poke help 0`, which does the same as the button. Type `break next_third` and
   `continue`. Nothing calls that routine: the chip interrupted, at the last line of a third of the window.
5. Type `delete next_third` and `continue`. Then open the **Sound** panel, and turn the sound on. The organ's upper parts are **Pulse 3** and **Pulse 4**, which are in
   the cartridge. Press the headphones beside **Triangle** to hear the console's part alone.

## The boards

The chips sat on a small circuit board, and games are grouped by which one they
used. Seventeen are emulated, from NROM, which switches nothing, to the MMC5. [The list of boards](../crates/facts/text/boards.md) has what each can do, what a program
tells it, bit by bit, and games that used it.

On the page, rest the pointer on the board's name in the **Cartridge** panel, on a bank, or on an
instruction that stores into the cartridge. The last says which of the board's registers hears it and what
that register holds. **Look up** has every board, whichever game runs. On the command line,
`emu6502 explain mmc3` says the same.

Not all of these are Nintendo's. Color Dreams, American Video Entertainment (who made NINA-001)
and Camerica sold games without its permission, and each found its own way to wire a cartridge.

A `.nes` file names its board by number, and two boards share the number 34. If the file
doesn't say which, we go by the shapes: BNROM can't switch any, so a file with more than it could
show must be for the other.

Camerica, DxROM and TQROM have no public test that we know of, and neither does NINA-001. Ours follow published
descriptions. If a game for one of them goes wrong, please
[tell us](https://github.com/benjamin-small/sixty-five-o-two-emulator/issues).

Cartridges went further than that. Some multiplied numbers, or had more memory for
the screens, or even added sound to the console's own. If you open a game that needs a
board we don't have, the page names it.

None of those games are here, as they belong to other people. A `.nes` file you own
works: choose it with **Open a .prg file or .nes cartridge**. It stays on your computer.
If it has a battery, your browser stands in for that, and keeps what the game saves.
There is no light gun yet, so Duck Hunt starts but can't be played.

## Without the page

`emu6502 cartridge game.nes` describes a cartridge, and
`emu6502 disasm game.nes --bank 3` lists one bank. In `emu6502 debug`, `banks` shows
what is in view. See [the command line guide](cli.md).

In Rust, everything about a cartridge is public, in `emu6502_nes::cartridge`. From
JavaScript, `nes.programWindows()` says what is in view and `nes.switches` what
changed. On the page, `nes` in the browser's own console is the running machine.

To write a cartridge of your own, start with
[Deep Roots' source](../roms/deep-roots), [Night Train's](../roms/night-train) or [Stained
Glass's](../roms/stained-glass), which is the shortest.
