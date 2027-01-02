# Design

## What was tried first

Mappers 9, 10, 11, 34 (as BNROM) and 118 were sketched in throwaway code and given to Holy
Mapperel, which has eight cartridges for them. All eight passed. So the way cartridges
are built now can hold these boards, with the three additions below.

Then the sketch was broken on purpose:

| Broken | Noticed? |
|---|---|
| 118 with ordinary screens | Yes |
| MMC2 switches before the video chip has its byte, not after | **No** |
| MMC2 listens to eight addresses on the left, as MMC4 does, not one | **No** |

Those last two are what makes MMC2 hard to get right, so our own tests have to cover them.

## A chip and a board are different things

`Board` has a variant for each kind of board, holding its registers. Where two boards have
the same chip, they hold the same struct:

- `Mmc3`, `Txsrom` and `Tqrom` each hold an `Mmc3`.
- `Mmc2` and `Mmc4` each hold an `Mmc2`, as the two chips have the same registers: four
  bank numbers for the shapes, and
  which of each pair was picked last.

What differs is the wiring, and that is in `Board`. It is how the real ones were made.

The rest hold a few numbers: `Dxrom`, `ColorDreams`, `Bnrom`, `Nina001` and `Camerica`.
Nothing uses the MMC3 to stand in for DxROM, though many games would run. A counter that
isn't on the board shouldn't show up in the panel.

## The picture switches banks

The cartridge already hears every address the video chip sends. MMC2 and MMC4 need to know
that a byte has been *read*, because the shape that causes the switch is itself drawn from
the old bank. So the video chip tells the cartridge after each read, as well as before.

| | Left half, `$0000` | Right half, `$1000` |
|---|---|---|
| MMC2 | `$0FD8` and `$0FE8` only | `$1FD8`–`$1FDF` and `$1FE8`–`$1FEF` |
| MMC4 | `$0FD8`–`$0FDF` and `$0FE8`–`$0FEF` | The same as MMC2 |

`peek_memory` and the Tiles panel look without being heard, so looking never switches
anything.

These switches **don't go in `cartridge.switches`**. That list says which instruction did
each, and here none did. A picture can also cause many, which would push out the ones that
people look for. The windows always say what is showing, and the latch is public.

## Which screen shows where

`Mirroring` has five arrangements, and TxSROM isn't limited to them: a program picks one of
the console's two screens for each of the four places. So:

- `Cartridge::screens()` says which screen is in each place, as four numbers. The video chip
  uses it for every board, so there is one way to ask.
- `Mirroring` gains `Chosen`, for when none of the other names fits.

In JavaScript that is `nes.screens`, such as `[0, 1, 1, 0]`. The page says "Chosen one by
one: first, second, second, first".

## Shapes in ROM and in memory

A cartridge has had one or the other until now. On TQROM, bit 6 of each bank number picks
the chip. `Window` already says which chip it shows, so the panel can draw both, and only
the code that finds a byte has to ask window by window. A window can now go from one chip to
the other, so a `Switch` also says which chip it came from.

`.nes` files in the original format have no way to mention the 8 KB of memory beside the ROM,
so the board adds it.

## Two boards, one number

Mapper 34 is BNROM or NINA-001. The newer format says which. For the original one, the usual
rule is that more than 8 KB of shapes means NINA-001, as BNROM can't switch any.

NINA-001 is told what to do at `$7FFD`–`$7FFF`, on top of its memory. A write there reaches
both, and reading gives back what was written.

Mapper 71 has the same trouble in small. Only *Fire Hawk* picks which screen shows, by writing to
`$9000`. The board keeps to its wires until something writes to `$9000`–`$9FFF`, and ignores
`$8000`–`$8FFF`, as other emulators do. That works for every game, so what the newer format
says about it isn't needed.

`Board::new` only takes the mapper number, and switching the console off uses it to start the
board again. That would turn a NINA-001 into a BNROM, so a board learns to start itself again.

## What stays simple

- As with our other boards, a write reaches the board as the processor sent it. On some real
  ones the ROM answers at the same time, and programs are written so that it doesn't matter.
- What these chips hold when switched on isn't known. Ours start at 0, with MMC2 and MMC4
  on the second of each pair. Games set them up before relying on them.

## How we know it is right

| Mapper | Holy Mapperel | Our own small cartridges |
|---|---|---|
| 9, 10 | Yes | The moment of the switch, and which addresses cause it |
| 11, 118 | Yes | Every bit of each register |
| 34 | BNROM only | NINA-001, and telling the two apart |
| 206, 71, 119 | No | All of it, from published descriptions |

No public test was found for 206, 71 or 119. Our tests for those can only show that we
built what is described, so they need trying with games that people own. The docs will say so.
