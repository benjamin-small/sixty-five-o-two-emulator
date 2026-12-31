# The C64's video chip

What its registers do. So far there is one.

Sources: Commodore's *Programmer's Reference Guide*, Christian Bauer's article on the video chip,
and the memory map at pagetable.com. Everything is in our own words.

## Screen control

```fact
id: c64/d011
at: c64 Video chip, D011-D3FF by 40
see: c64/video-chip, c64/screen-memory, sta
guide: sprites.md#go-through-one-line
```

Switches the picture on, and says what kind it is and how far down it starts.

| Bits | Name | What it does |
|---|---|---|
| 7 | Line, ninth bit | D012 has the other eight. Reading gives the line being drawn, and writing sets the one to interrupt at |
| 6 | Four backgrounds | Each character picks one of four background colors, and only 64 shapes are left |
| 5 | Bitmap | 1 for a picture made dot by dot, 0 for characters |
| 4 | Screen on | 0 leaves only the border |
| 3 | 25 rows | 0 makes it 24, and the border covers the rest |
| 0-2 | Down | Moves the picture down by 0 to 7 lines, to scroll smoothly. 3 is usual |

`1B` is what a C64 starts with: on, characters, 25 rows, and 3 lines down.

With the screen off, the chip doesn't have to fetch any characters, so the processor never waits for
them. Programs that load something slow, or work out something long, often switch it off for a
while.
