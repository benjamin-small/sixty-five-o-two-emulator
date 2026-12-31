# Design

## The board

It has one chip, a latch that keeps what was last written anywhere from `$8000` up:

| Bits | What they choose |
|---|---|
| 0 and 1 | Which 8 KB of shapes |
| 4 and 5 | Which 32 KB of the program |

The other bits aren't wired to anything. `Board::Gxrom` keeps the two choices apart, as
`program_bank` and `picture_bank`, because that is what someone looking wants to know.

No part of the program stays put, as on AxROM, so each bank needs its own copy of
whatever does the switching. Showing someone a bank sets only `program_bank`.

On real boards, the ROM answers during a write too, and the latch hears both. Programs
avoid trouble by writing a value over a copy of itself. As with our other simple
boards, the emulated latch hears only the processor. Every program that works on the
real one gets the same result.

## How we know it is right

Holy Mapperel, which we test the other boards with, has a cartridge for this one, of
the same size as the one that started this.
