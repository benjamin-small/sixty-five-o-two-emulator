# The C64's video chip

How it makes the picture, and what each of its registers does.

Sources: Commodore's *Programmer's Reference Guide*, Christian Bauer's article on the video chip,
and the memory map at pagetable.com. Everything is in our own words.

## Picture line

```fact
id: c64/line
see: c64/d012, c64/bad-line, idea/cycle
guide: sprites.md#stop-in-the-middle-of-it
```

The picture is drawn one line at a time: 312 lines of 63 clock cycles, 50 times a second.

People also call it a raster line, after the pattern that the beam of an old television follows. 200
of them have text on them. The others are border, or nobody sees them, as the beam is on its way back
to the top.

A program that knows which line is being drawn can change something there. That is how a game has a
blue sky above green ground, or a score that stays put while everything else moves.

In each cycle, the video chip uses memory during the first half and the processor during the second.
When the chip needs the second half too, the processor waits.

## Bad line

```fact
id: c64/bad-line
see: c64/line, c64/d011, c64/sprite
guide: sprites.md#go-through-one-line
```

A line where the chip needs the processor's turns as well, to read a new row of characters.

It reads 40 characters and their colors, which takes 40 cycles. It also asks three cycles early, as
the processor could be in the middle of writing. That leaves the processor about 20 of the line's 63
cycles.

This happens on every eighth line of the text, so 25 times in each picture. A bitmap has bad lines
too, for its colors.

A program that needs to be exact has to plan around them. It can also cause one: D011 says how far
down the picture starts, and with that, which lines are the bad ones.

## Sprite

```fact
id: c64/sprite
see: c64/d015, c64/sprite-pointer, c64/d000, c64/d01e
guide: sprites.md#watching-a-sprite-take-its-time
```

A small picture that the video chip moves over the screen by itself. It has eight.

Each is 24 dots wide and 21 lines tall. That is 63 bytes, three for each line. A program says what it
looks like, where it goes and in which color, and never has to draw it or to clean up behind it.

It isn't free. On each line that a sprite is on, the processor waits while the chip reads it: 5 cycles
for one, and 19 for all eight.

Once a sprite has been drawn, a program can move it further down and have it again in the same
picture. That is how games show more than eight.

## Sprite pointer

```fact
id: c64/sprite-pointer
see: c64/sprite, c64/video-bank, c64/screen-memory
```

One byte for each sprite that says where its shape is. The eight are at the end of the screen's 1 KB.

A C64 starts with the screen at 0400, so they are at 07F8 to 07FF. If a program puts the screen
somewhere else, they go with it.

The byte counts in steps of 64 bytes, within the 16 KB that the chip sees. `0D` is 13, and 13 times 64
is 0340 in hexadecimal.

Storing another number gives the sprite another shape at once. Most things that walk, flap or explode
do it with this one byte.

## What the video chip sees

```fact
id: c64/video-bank
see: c64/dd00, c64/d018, c64/character-rom
```

Only 16 KB of the memory at a time. DD00 says which 16 KB, and D018 where to look in it.

Characters, their shapes, bitmaps and sprites all have to be in there, so games plan carefully what
goes where.

The chip always sees the memory itself, even where the processor has a ROM or chips in front of it. There
is one exception: at 1000 and 9000 it sees the character ROM.

Color memory isn't part of it. That has wires of its own.

## Bitmap

```fact
id: c64/bitmap
see: c64/d011, c64/d018, c64/multicolor
```

A picture made dot by dot, 320 across and 200 down. It takes 8 KB.

Each byte is 8 dots in a row. The byte after it isn't to the right but below, as in the shape of a
character. After 8 bytes, the next 8 are to the right of those. That makes it slow to draw in, as a
program has to work out where each dot is.

The colors are somewhere else. Each square of 8 by 8 dots has two of them, both in one byte of screen
memory. So a red line through a green one changes more than the dot where they meet.

## Multicolor

```fact
id: c64/multicolor
see: c64/d016, c64/d01c, c64/d022, c64/bitmap
```

Dots go in pairs, so that each pair can have one of four colors.

One bit can only say one of two things, and two bits can say four. The price is that dots are twice as
wide, so there are half as many across.

It can be used for characters, bitmaps and sprites. Among characters it is only for those whose own
color is 8 or more. The others stay fine, so both kinds can be on one screen.

It is why so many C64 games look as if they were made of small bricks.

## Sprites, across

```fact
id: c64/d000
at: c64 Video chip, D000-D3FF by 40
at: c64 Video chip, D002-D3FF by 40
at: c64 Video chip, D004-D3FF by 40
at: c64 Video chip, D006-D3FF by 40
at: c64 Video chip, D008-D3FF by 40
at: c64 Video chip, D00A-D3FF by 40
at: c64 Video chip, D00C-D3FF by 40
at: c64 Video chip, D00E-D3FF by 40
see: c64/d010, c64/d001, c64/sprite
```

How far to the right a sprite is. D000 is for sprite 0, D002 for sprite 1, and so on up to D00E.

| Bits | Name | What it does |
|---|---|---|
| 0-7 | Place | The lower eight bits of it. The ninth is in D010 |

At 24, the sprite's left edge is where the text begins. At 0 it is out of sight, behind the border.

The picture is wider than a byte can count, so each sprite has one more bit. Forgetting that one is
why something can jump back to the left when it gets to the right side of the screen.

## Sprites, down

```fact
id: c64/d001
at: c64 Video chip, D001-D3FF by 40
at: c64 Video chip, D003-D3FF by 40
at: c64 Video chip, D005-D3FF by 40
at: c64 Video chip, D007-D3FF by 40
at: c64 Video chip, D009-D3FF by 40
at: c64 Video chip, D00B-D3FF by 40
at: c64 Video chip, D00D-D3FF by 40
at: c64 Video chip, D00F-D3FF by 40
see: c64/d000, c64/line, c64/sprite
```

How far down a sprite is. D001 is for sprite 0, D003 for sprite 1, and so on up to D00F.

| Bits | Name | What it does |
|---|---|---|
| 0-7 | Place | The line before the one that the sprite begins on |

At 50, its top is on the first line of the text. At 229, its bottom is on the last.

The chip compares this with the line that it is drawing, and starts the sprite when they are the same.
A program that stores a larger number once the sprite is done gets it again further down.

## Sprites, far right

```fact
id: c64/d010
at: c64 Video chip, D010-D3FF by 40
see: c64/d000, idea/bit
```

The ninth bit of each sprite's place across. The other eight are in D000 to D00E.

| Bits | Name | What it does |
|---|---|---|
| 0-7 | Sprites 0 to 7 | 1 puts that sprite 256 dots further to the right |

A byte counts to 255, and the text goes on for 88 dots after that.

All eight sprites share this byte. To move one of them, a program reads it, changes a single bit with
`ORA` or `AND`, and stores it again.

## Screen control

```fact
id: c64/d011
at: c64 Video chip, D011-D3FF by 40
see: c64/d016, c64/bitmap, c64/bad-line, c64/d012
guide: sprites.md#go-through-one-line
```

Switches the picture on, and says what kind it is and how far down it starts.

| Bits | Name | What it does |
|---|---|---|
| 7 | Line, ninth bit | D012 has the other eight. Reading gives the line being drawn, and storing sets the one to interrupt at |
| 6 | Four backgrounds | Each character picks one of four background colors, and only 64 shapes are left |
| 5 | Bitmap | 1 for a picture made dot by dot, 0 for characters |
| 4 | Screen on | 0 leaves only the border |
| 3 | 25 rows | 0 makes it 24, and the border covers the rest |
| 0-2 | Down | Moves the picture down by 0 to 7 lines, to scroll smoothly. 3 is usual |

`1B` is what a C64 starts with: on, characters, 25 rows, and 3 lines down.

With the screen off, the chip doesn't have to fetch any characters, so the processor never waits for
them. Programs that load something slow, or work out something long, often switch it off for a
while.

## The line being drawn

```fact
id: c64/d012
at: c64 Video chip, D012-D3FF by 40
see: c64/line, c64/d01a, c64/d011, idea/irq
```

Reading says which line of the picture is being drawn. Storing says at which one to interrupt.

| Bits | Name | What it does |
|---|---|---|
| 0-7 | Line | The lower eight bits of it. The ninth is bit 7 of D011 |

A program that wants to do something at a certain line can read this again and again until it gets
there. Many do that once per picture, to go no faster than the screen.

An interrupt saves that waiting. The program stores the line's number here and a 1 in D01A, and does
something else until it is called.

There are 312 lines, and a byte only goes to 255. So a program that waits for line 20 without looking at
the ninth bit also stops at line 276.

## Light pen

```fact
id: c64/d013
at: c64 Video chip, D013-D3FF by 40
at: c64 Video chip, D014-D3FF by 40
see: c64/line, c64/d019
```

Where a light pen was held to the screen: how far across in D013, and which line in D014.

| Bits | Name | What it does |
|---|---|---|
| 0-7 | Place | In steps of two dots across, or in lines down |

A light pen is a tube with a light sensor in its tip. When the beam goes past, the pen says so, and
the chip keeps the place where it was at that moment.

It is plugged in where a joystick goes. This emulator has none, so both read 0.

## Sprites, on or off

```fact
id: c64/d015
at: c64 Video chip, D015-D3FF by 40
see: c64/sprite, c64/d000, c64/d010
guide: sprites.md#make-one
```

Which of the eight sprites are switched on.

| Bits | Name | What it does |
|---|---|---|
| 0-7 | Sprites 0 to 7 | 1 switches that sprite on |

One that is off takes no time from the processor. One that is on takes some even if nobody can see it,
as every place down is on some line, and the chip reads the sprite there all the same.

The chip looks at this when it gets to the line where a sprite begins. One that has begun is finished,
even if it is switched off halfway.

## Columns, and colors in pairs

```fact
id: c64/d016
at: c64 Video chip, D016-D3FF by 40
see: c64/d011, c64/multicolor
```

Says how many columns the picture has, how far right it starts, and whether its dots go in pairs.

| Bits | Name | What it does |
|---|---|---|
| 4 | Multicolor | 1 lets characters and bitmaps have four colors, with dots twice as wide |
| 3 | 40 columns | 0 makes it 38, and the border covers the rest |
| 0-2 | Right | Moves the picture right by 0 to 7 dots, to scroll smoothly |

`08` is what a C64 starts with. The upper two bits aren't connected and read as 1, so reading gives
`C8`.

To scroll further than 7 dots, a program moves every character by one column and starts at the other
end again. With 38 columns, the border hides the edge where new characters come in.

## Sprites, twice as tall

```fact
id: c64/d017
at: c64 Video chip, D017-D3FF by 40
see: c64/d01d, c64/sprite
```

Which sprites are 42 lines tall and not 21.

| Bits | Name | What it does |
|---|---|---|
| 0-7 | Sprites 0 to 7 | 1 draws each line of that sprite twice |

There are no more details in it, only larger dots. It also takes twice as much of the processor's
time, as it is on twice as many lines.

## Where to read the picture

```fact
id: c64/d018
at: c64 Video chip, D018-D3FF by 40
see: c64/video-bank, c64/screen-memory, c64/character-rom, c64/bitmap
```

Says where the screen's characters and their shapes are, in the 16 KB that the chip sees.

| Bits | Name | What it does |
|---|---|---|
| 4-7 | Screen | Where the characters are, in steps of 1 KB |
| 1-3 | Shapes | Where their shapes are, in steps of 2 KB. For a bitmap, only bit 3 counts: its dots are in the first 8 KB or the second |

A C64 starts with the screen at 1, which is 0400, and the shapes at 2, which is 1000. That is where the
chip sees the character ROM. With the shapes at 3 it has the small letters.

A program can have two screens, draw in the one that nobody sees, and then show it at once by storing
one byte here.

Bit 0 isn't connected, and reads as 1.

## What the video chip noticed

```fact
id: c64/d019
at: c64 Video chip, D019-D3FF by 40
see: c64/d01a, c64/d012, idea/irq
```

Says why the chip interrupts. Storing a 1 in a bit clears it.

| Bits | Name | What it does |
|---|---|---|
| 7 | Interrupt | 1 while the chip is asking the processor to stop for it |
| 3 | Light pen | It saw the beam |
| 2 | Two sprites | They touched each other |
| 1 | Sprite and picture | They touched |
| 0 | Line | The one that the program chose in D012 has begun |

A routine for an interrupt has to clear the bit. If it forgets, the chip goes on asking, and the
routine starts again as soon as it is done, for ever.

It seems backward that a 1 clears. But it lets a program clear just one bit, and leave the others for
later. Storing back what it read clears all that it knows of.

The bits are also set for what D01A doesn't allow, so a program can look here without any interrupts.

## What the video chip may interrupt for

```fact
id: c64/d01a
at: c64 Video chip, D01A-D3FF by 40
see: c64/d019, c64/d012, idea/irq
```

Which of the four things in D019 may interrupt the processor.

| Bits | Name | What it does |
|---|---|---|
| 3 | Light pen | 1 interrupts when it sees the beam |
| 2 | Two sprites | 1 interrupts when they touch |
| 1 | Sprite and picture | 1 interrupts when they touch |
| 0 | Line | 1 interrupts when the line in D012 begins |

Nearly every game uses the last one. It is the most exact clock that a C64 has for anything about the
picture.

The interrupt can still be late by a few cycles, as the processor finishes its instruction first. The
screen shows that: a border that changes color there has a ragged edge.

## Sprites, behind the picture

```fact
id: c64/d01b
at: c64 Video chip, D01B-D3FF by 40
see: c64/sprite, c64/d021
```

Which sprites are behind the picture and not in front of it.

| Bits | Name | What it does |
|---|---|---|
| 0-7 | Sprites 0 to 7 | 1 puts that sprite behind |

One that is behind can still be seen wherever the picture has only its background. So a fish can swim
under the leaves of a pond, though both are flat.

Among each other the order is fixed. Sprite 0 is in front of all the others, and sprite 7 behind them.

## Sprites, multicolor

```fact
id: c64/d01c
at: c64 Video chip, D01C-D3FF by 40
see: c64/multicolor, c64/d025, c64/d027
```

Which sprites have three colors and not just one.

| Bits | Name | What it does |
|---|---|---|
| 0-7 | Sprites 0 to 7 | 1 gives that sprite three colors, with dots twice as wide |

Two bits of the shape make one dot. `00` is clear, `10` is the sprite's own color, and `01` and `11`
are the two that all sprites share.

For more colors, or fine lines, some games put two sprites on top of each other.

## Sprites, twice as wide

```fact
id: c64/d01d
at: c64 Video chip, D01D-D3FF by 40
see: c64/d017, c64/sprite
```

Which sprites are 48 dots wide and not 24.

| Bits | Name | What it does |
|---|---|---|
| 0-7 | Sprites 0 to 7 | 1 makes each dot of that sprite twice as wide |

It doesn't cost anything, as the chip reads the same three bytes for each line.

## Sprites that touched each other

```fact
id: c64/d01e
at: c64 Video chip, D01E-D3FF by 40
see: c64/d01f, c64/d019, c64/sprite
```

Which sprites have touched another one. Reading this also clears it.

| Bits | Name | What it does |
|---|---|---|
| 0-7 | Sprites 0 to 7 | 1 if that sprite touched another |

Only dots count, not the clear parts between them. So it is more exact than anything that a program
could work out in time.

It doesn't say who touched whom. If four sprites have their bits set, those could be two pairs, and the
program has to compare their places.

As reading clears it, a program reads it once and keeps the answer. The bits stay until then, even if
the sprites have long moved apart.

## Sprites that touched the picture

```fact
id: c64/d01f
at: c64 Video chip, D01F-D3FF by 40
see: c64/d01e, c64/d019, c64/multicolor
```

Which sprites have touched something in the picture. Reading this also clears it.

| Bits | Name | What it does |
|---|---|---|
| 0-7 | Sprites 0 to 7 | 1 if that sprite touched the picture |

The background doesn't count, only what is drawn on it. In multicolor, dots made of `01` count as
background too. So a game can have clouds that nothing bumps into.

It works the same if the sprite is behind the picture.

## The border's color

```fact
id: c64/d020
at: c64 Video chip, D020-D3FF by 40
see: c64/d021, c64/line
```

The color of the frame around the picture.

| Bits | Name | What it does |
|---|---|---|
| 0-3 | Color | One of 16 |

The upper four bits aren't connected, and read as 1.

Changing it while the picture is drawn makes stripes. Programmers use that to see how long something
takes: they change the color before it and change it back after, and the stripe is as tall as the time
that it took.

## The background's color

```fact
id: c64/d021
at: c64 Video chip, D021-D3FF by 40
see: c64/d020, c64/d022, c64/color-memory
```

The color behind the characters.

| Bits | Name | What it does |
|---|---|---|
| 0-3 | Color | One of 16 |

Every dot of a character that is 0 has this color. The dots that are 1 have the character's own, from
color memory.

A plain bitmap doesn't use it, as each of its squares has two colors of its own. A multicolor bitmap
does.

## More background colors

```fact
id: c64/d022
at: c64 Video chip, D022-D3FF by 40
at: c64 Video chip, D023-D3FF by 40
at: c64 Video chip, D024-D3FF by 40
see: c64/d021, c64/multicolor, c64/d011
```

Three more colors for characters to share: D022, D023 and D024.

| Bits | Name | What it does |
|---|---|---|
| 0-3 | Color | One of 16 |

Multicolor characters use the first two, for the dots made of `01` and `10`.

With four backgrounds, which bit 6 of D011 switches on, each character has one of D021 to D024 behind
it. The upper two bits of its number say which.

## Colors that sprites share

```fact
id: c64/d025
at: c64 Video chip, D025-D3FF by 40
at: c64 Video chip, D026-D3FF by 40
see: c64/d01c, c64/d027, c64/multicolor
```

The two colors that all multicolor sprites have in common: D025 and D026.

| Bits | Name | What it does |
|---|---|---|
| 0-3 | Color | One of 16 |

D025 is for the dots made of `01`, and D026 for those made of `11`. Artists often made them a dark one
for outlines and a light one for shine, as those go with anything.

## Sprites' own colors

```fact
id: c64/d027
at: c64 Video chip, D027-D3FF by 40
at: c64 Video chip, D028-D3FF by 40
at: c64 Video chip, D029-D3FF by 40
at: c64 Video chip, D02A-D3FF by 40
at: c64 Video chip, D02B-D3FF by 40
at: c64 Video chip, D02C-D3FF by 40
at: c64 Video chip, D02D-D3FF by 40
at: c64 Video chip, D02E-D3FF by 40
see: c64/d01c, c64/d025, c64/sprite
```

The color of each sprite. D027 is for sprite 0, D028 for sprite 1, and so on up to D02E.

| Bits | Name | What it does |
|---|---|---|
| 0-3 | Color | One of 16 |

Storing here is enough to make something flash when it is hit. It is also how one shape can be a whole
team of players, or ghosts that are easy to tell apart.

## After the video chip's registers

```fact
id: c64/d02f
at: c64 Video chip, D02F-D3FF
see: c64/video-chip, idea/nothing, idea/mirror
```

Nothing. The chip has 47 registers, and these addresses come after the last one.

Reading gives `FF`, and storing does nothing.

There is room for 64, so 17 are left over. From D040 on, the same registers come round again.
