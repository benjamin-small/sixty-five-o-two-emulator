# The NES's video chip

How the chip builds a picture, and what each of its registers does.

Sources: the NESdev wiki. Everything is in our own words.

## Sprite

```fact
id: nes/sprite
see: nes/4014, nes/2000, nes/shapes, nes/colors
```

A shape that can be anywhere on the screen, on top of the background or behind it. The chip has 64.

Each takes four bytes: the line above it, which shape, how to show it, and how far across it is. "How to
show it" is which set of colors, whether it is behind the background, and whether it is flipped.

A sprite is only 8 dots wide, so a hero is several of them that move together.

On one line, the chip can only draw eight. The rest of them are missing there. So games change the order
in every picture, and then each is missing only some of the time. That is why things flicker when
there is a crowd.

There is no way to switch one off. Programs put those they don't need below the picture.

## Background

```fact
id: nes/background
see: nes/screens, nes/shapes, nes/colors, nes/2005
```

The picture behind the sprites. It is a grid of shapes, 32 across and 30 down.

One screen of it is 1024 bytes in the chip's own memory. The first 960 say which shape is where, one byte
for each. The last 64 say which colors to use.

Those are in short supply: one choice of colors is for a square of two by two shapes. Look closely at
a game, and you can often see where those squares are.

People call the two parts the "nametable" and the "attribute table".

## Colors

```fact
id: nes/colors
see: nes/sprite, nes/background, nes/2006, nes/2001
```

The colors in use, in 32 bytes at 3F00 of the video chip's own memory. Each is a number from 0 to `3F`.

They are in eight sets of three: four for the background and four for the sprites. A shape says 1, 2 or 3
for each dot, and the set says which colors those are. So a set of its own turns a green enemy into a
red one.

A 0 in a shape isn't a color. A sprite lets you see through there, and the background shows the color at
3F00, which is the same everywhere.

People call the sets "palettes".

## The pause between two pictures

```fact
id: nes/pause
see: nes/2002, nes/2000, nes/2007, idea/nmi
```

After the last line, the chip rests for 20 lines. That is about 2,270 cycles, 60 times a second.

It is the only time when a program can change the chip's memory without spoiling the picture. While it
draws, it needs that memory for itself.

So a game gets everything ready first. When the interrupt comes, it copies the sprites, stores the few
bytes of background that changed, and sets how far the picture has scrolled. If that takes too long, the
top of the picture breaks up.

An old television needed the time to get back from the bottom of the screen to the top. People call it
"vblank".

## How to draw, and when to interrupt

```fact
id: nes/2000
at: nes Video chip, 2000-3FFF by 8
see: nes/2001, nes/pause, nes/screens, nes/shapes
```

Says where the shapes are, how large sprites are, and whether to interrupt after each picture.

| Bits | Name | What it does |
|---|---|---|
| 7 | Interrupt | 1 interrupts the processor with an NMI when a picture is done |
| 5 | Tall sprites | 1 makes each sprite two shapes high |
| 4 | Background's shapes | 0 for the 256 at 0000 of the chip's own memory, 1 for those at 1000 |
| 3 | Sprites' shapes | The same for sprites. Tall ones don't use this |
| 2 | Step | 0 moves on by 1 with each use of 2007, which is to the right. 1 moves by 32, which is down |
| 0-1 | Screen | Which of the four screens the picture starts in |

It can only be told things. A program that wants to change one bit has to remember the others itself.

Bit 7 is how nearly every game keeps time. The processor can't refuse this interrupt, but the chip can be
told not to ask.

A tall sprite picks its half of the shapes by itself: an odd number has it take those at 1000.

## What to show

```fact
id: nes/2001
at: nes Video chip, 2001-3FFF by 8
see: nes/2000, nes/pause, nes/colors
```

Switches the background and the sprites on and off, and can tint the whole picture.

| Bits | Name | What it does |
|---|---|---|
| 7 | Blue | 1 darkens the other colors, so that blue stands out |
| 6 | Green | The same for green |
| 5 | Red | The same for red |
| 4 | Sprites | 1 shows them |
| 3 | Background | 1 shows it |
| 2 | Sprites at the left | 0 hides them in the first 8 dots of each line |
| 1 | Background at the left | The same for the background |
| 0 | Gray | 1 leaves only shades of gray |

`1E` shows everything. Games that scroll sideways often hide the first 8 dots, as a shape that is half in
view there can have the wrong colors.

With both off, the chip doesn't read its memory, and a program can fill it at any time. That's why games go
dark for a moment before a new place.

On a European NES, red and green are the other way round.

## What the video chip noticed

```fact
id: nes/2002
at: nes Video chip, 2002-3FFF by 8
see: nes/pause, nes/2005, nes/sprite
```

Says whether the picture is done, and two things about sprites. It can only be read.

| Bits | Name | What it does |
|---|---|---|
| 7 | Picture done | 1 from the end of a picture until this is read, or until the next one begins |
| 6 | First sprite | 1 once a dot of the first sprite was on a dot of the background |
| 5 | Too many | 1 if a line had more than eight sprites. The chip often gets this wrong |

Reading it also has the chip expect the first of two bytes again in 2005 and 2006. Programs read it for that
alone, and throw away the answer.

Bit 6 tells a program how far the picture is. A game puts the first sprite at the bottom of the score, waits
for the bit, and then scrolls the rest. The score stays where it is.

Reading it just as bit 7 is about to be set makes the chip forget to do so, and no interrupt comes either. So
waiting for it in a loop misses a picture now and then.

## Which byte of the sprites

```fact
id: nes/2003
at: nes Video chip, 2003-3FFF by 8
see: nes/2004, nes/4014, nes/sprite
```

Where in the memory for sprites the next byte goes.

| Bits | Name | What it does |
|---|---|---|
| 0-7 | Byte | From 0 to 255. Each sprite has four, so the first is at 0 and the next at 4 |

Nearly every program stores 0 here, and then has 4014 copy all of them.

The chip moves on by itself with every byte. While it draws, it sets this back to 0.

## A byte of the sprites

```fact
id: nes/2004
at: nes Video chip, 2004-3FFF by 8
see: nes/2003, nes/4014, nes/sprite
```

The byte that 2003 chose. Storing one goes on to the next, and reading doesn't.

| Bits | Name | What it does |
|---|---|---|
| 0-7 | Byte | One of a sprite's four: the line above it, its shape, how to show it, or how far across |

Storing all 256 like this would take thousands of cycles, so programs use 4014.

While the chip draws, it is busy with this memory. Storing then changes nothing but the place, and reading
gives whatever it is looking at.

## Scrolling

```fact
id: nes/2005
at: nes Video chip, 2005-3FFF by 8
see: nes/2002, nes/2006, nes/2000, nes/screens
```

Where in the background the picture starts. It takes two bytes: how far across, then how far down.

| Bits | Name | What it does |
|---|---|---|
| 0-7 | Dots | The first store is how many dots across, from 0 to 255. The second is how many down, from 0 to 239 |

Past the edge of one screen comes the next. A game that scrolls fills in that one bit by bit, just outside
the view.

The chip takes over "across" at the start of each line, but "down" only at the start of a picture. So a
program can have the lower part of the picture scroll and the upper part stand still.

2006 uses the same place in the chip. So this has to come last, or the picture jumps.

## An address in the video chip's memory

```fact
id: nes/2006
at: nes Video chip, 2006-3FFF by 8
see: nes/2007, nes/2002, nes/pause, idea/low-byte-first
```

Where 2007 stores and reads. It takes two bytes: the upper half first, then the lower.

| Bits | Name | What it does |
|---|---|---|
| 0-7 | Half an address | The first store is the upper half, from 0 to 3F. The second is the lower half |

That is the other way round from how the processor keeps addresses.

The shapes are from 0000 to 1FFF, the screens from 2000, and the colors at 3F00. None of that has anything to do
with what the processor has at those addresses.

A program that isn't sure which half is next reads 2002 first.

## A byte of the video chip's memory

```fact
id: nes/2007
at: nes Video chip, 2007-3FFF by 8
see: nes/2006, nes/2000, nes/pause
```

The byte that 2006 chose. Each use goes on to the next one.

| Bits | Name | What it does |
|---|---|---|
| 0-7 | Byte | Part of a shape, a screen or the colors |

It moves on by 1, or by 32 if 2000 says so. That is one shape to the right, or one down.

Reading is one byte late. The first gives whatever was fetched before, so programs read once and throw it
away. Only the colors come at once.

While the chip draws, it uses the same address to find its place. Using this then leads to the wrong byte, and
spoils the picture.
