# Boards

The boards inside NES cartridges, and what a program tells them.

Sources: the NESdev wiki, and published descriptions of each board. The games are from its lists.
Everything is in our own words.

## NROM

```fact
id: board/nrom
at: nes NROM
see: nes/board, nes/cartridge, board/uxrom
guide: cartridges.md#the-boards
```

Nothing to switch. All of the program and all of the shapes are in view, all the time.

There is room for 32 KB of program and 8 KB of shapes, and that is what a game had to fit into. The
first games for the console did, among them *Super Mario Bros.* and *Donkey Kong*.

Storing something in the program's addresses does nothing, as nobody listens.

## UxROM

```fact
id: board/uxrom
at: nes UxROM
at: nes UxROM, 8000-FFFF
see: nes/bank, nes/fixed-bank, board/camerica
guide: cartridges.md#the-boards
```

Switches the first half of the program, from 8000 to BFFF. The other half always shows the last
bank.

| Bits | Name | What they do |
|---|---|---|
| 0-7 | Bank | Which 16 KB show at 8000. A board uses only as many of the bits as it has banks for |

It takes one store, anywhere from 8000 up, and one cheap chip. *Mega Man* and *Castlevania* have it.

The shapes are in memory, so a program that switches banks also has to copy shapes from them.

## CNROM

```fact
id: board/cnrom
at: nes CNROM
at: nes CNROM, 8000-FFFF
see: nes/picture-rom, nes/bank, board/gxrom
guide: cartridges.md#the-boards
```

Switches all of the shapes at once. The program always stays.

| Bits | Name | What they do |
|---|---|---|
| 0-7 | Shapes | Which 8 KB of shapes the video chip sees. A board uses only as many of the bits as it has banks for |

A store anywhere from 8000 up is enough. *Arkanoid* and *Gradius* have it.

The program still has to fit into 32 KB. But a game can have other shapes for its title, and for
each part of its world.

## AxROM

```fact
id: board/axrom
at: nes AxROM
at: nes AxROM, 8000-FFFF
see: nes/screens, nes/fixed-bank, board/bnrom
guide: cartridges.md#the-boards
```

Switches the whole program at once, and picks which of the two screens shows.

| Bits | Name | What they do |
|---|---|---|
| 4 | Screen | Which of the console's two screens shows, everywhere |
| 0-2 | Bank | Which 32 KB show at 8000 |

*Battletoads* and *Marble Madness* have it. The shapes are in memory.

As no bank stays, each needs its own copy of the code that switches.

With one screen at a time, a program can draw on the other and then swap them, or show one above a
certain line and the other below.

## GxROM

```fact
id: board/gxrom
at: nes GxROM
at: nes GxROM, 8000-FFFF
see: board/color-dreams, nes/bank, nes/picture-rom
guide: cartridges.md#the-boards
```

Switches the whole program and all of the shapes, both with one store.

| Bits | Name | What they do |
|---|---|---|
| 4-5 | Bank | Which 32 KB of the program show at 8000 |
| 0-1 | Shapes | Which 8 KB of shapes the video chip sees |

That suits a cartridge with several games in it. The one with *Super Mario Bros.* and *Duck Hunt*
has it, and each game gets a bank for its program and one for its shapes.

As no bank stays, each needs its own copy of the code that switches.

## Color Dreams

```fact
id: board/color-dreams
at: nes Color Dreams
at: nes Color Dreams, 8000-FFFF
see: board/gxrom, nes/bank, nes/picture-rom
guide: cartridges.md#the-boards
```

Switches the whole program and all of the shapes with one store, and has room for more shapes than
GxROM.

| Bits | Name | What they do |
|---|---|---|
| 4-7 | Shapes | Which 8 KB of shapes the video chip sees |
| 0-1 | Bank | Which 32 KB of the program show at 8000 |

It does what GxROM does, with the two numbers the other way around. *Crystal Mines* and *Bible
Adventures* have it.

A company called Color Dreams made it, and sold its games without Nintendo's permission.

## BNROM

```fact
id: board/bnrom
at: nes BNROM
at: nes BNROM, 8000-FFFF
see: board/axrom, board/nina-001, nes/fixed-bank
guide: cartridges.md#the-boards
```

Switches the whole program at once, and nothing else.

| Bits | Name | What they do |
|---|---|---|
| 0-7 | Bank | Which 32 KB show at 8000. A board uses only as many of the bits as it has banks for |

It is an AxROM without the choice of screens. *Deadly Towers* has it.

In files it has the number 34, and so does NINA-001, which works in another way. If a file doesn't
say which, a cartridge with more than 8 KB of shapes must be the other, as this one can't switch
them.

## NINA-001

```fact
id: board/nina-001
at: nes NINA-001
see: nina-001/program, nina-001/shapes, board/bnrom
guide: cartridges.md#the-boards
```

Switches the whole program, and each half of the shapes. It listens at the end of its own memory.

Other boards listen where the program is. This one has 8 KB of memory at 6000, and the last three
bytes of it are also its registers. They keep what is stored, so a program can read back which bank
it chose.

*Impossible Mission II* has it. American Video Entertainment made it, without Nintendo's permission.

## NINA-001: which program

```fact
id: nina-001/program
at: nes NINA-001, 7FFD
see: board/nina-001, nes/bank
```

Picks the bank of the program, all 32 KB of it.

| Bits | Name | What they do |
|---|---|---|
| 0 | Bank | Which 32 KB show at 8000 |

It is a byte of memory too, so reading it gives back what was stored.

## NINA-001: which shapes

```fact
id: nina-001/shapes
at: nes NINA-001, 7FFE
at: nes NINA-001, 7FFF
see: board/nina-001, nes/shapes
```

Picks the shapes: 7FFE for the first half that the video chip sees, and 7FFF for the second.

| Bits | Name | What they do |
|---|---|---|
| 0-3 | Shapes | Which 4 KB of shapes show in that half |

Many games keep the background's shapes in one half and the sprites' in the other, so they can
change one without the other.

## Camerica

```fact
id: board/camerica
at: nes Camerica
see: camerica/program, camerica/screen, board/uxrom
guide: cartridges.md#the-boards
```

Switches the first half of the program, as UxROM does, but listens only from C000 up.

In one game, *Fire Hawk*, the board also picks which of the two screens shows. The shapes are in
memory.

*Bee 52* has it too. Camerica sold its games, which Codemasters wrote, without Nintendo's
permission.

## Camerica: which program

```fact
id: camerica/program
at: nes Camerica, C000-FFFF
see: board/camerica, nes/bank
```

Picks the bank in the first half of the program.

| Bits | Name | What they do |
|---|---|---|
| 0-3 | Bank | Which 16 KB show at 8000 |

C000 to FFFF always shows the last bank, so the code that stores here is safe there.

## Camerica: which screen

```fact
id: camerica/screen
at: nes Camerica, 9000-9FFF
see: board/camerica, nes/screens
```

Picks which of the console's two screens shows. Only *Fire Hawk* uses it.

| Bits | Name | What they do |
|---|---|---|
| 4 | Screen | Which of the two screens shows, everywhere |

Until a program stores something here, the wires on the board decide, as on simpler ones.

## MMC1

```fact
id: board/mmc1
at: nes MMC1
see: mmc1/control, mmc1/program, nes/bank
guide: cartridges.md#the-boards
```

A chip in the cartridge that switches banks, and takes its orders one bit at a time.

Nintendo made it, and *The Legend of Zelda* and *Metroid* have one. It switches the program and the
shapes, and says how the console's screens are arranged.

It has few wires, so it hears only one bit of each number that is stored. A program stores five
times, lowest bit first. The address of the fifth says what the order is about: the arrangement
(8000), the shapes (A000 and C000), or the program (E000).

If the top bit of the number is 1, the chip forgets what it has heard and waits for five new ones.

## MMC1: how it is all arranged

```fact
id: mmc1/control
at: nes MMC1, 8000-9FFF
see: board/mmc1, nes/screens, nes/fixed-bank
```

Says how the screens lie, and how large the windows for the program and the shapes are.

| Bits | Name | What they do |
|---|---|---|
| 4 | Shapes | 0 switches all 8 KB at once, and 1 each half by itself |
| 2-3 | Program | 0 and 1 switch all 32 KB. With 2, the first bank stays at 8000. With 3, the last stays at C000 |
| 0-1 | Screens | 0 shows only the first and 1 only the second. 2 puts them side by side, and 3 one above the other |

It takes five stores, one bit each. What it holds is what it last heard in full.

3 is the usual choice for the program, and what the chip goes back to when a program has it start
over.

## MMC1: shapes, first half

```fact
id: mmc1/shapes-first
at: nes MMC1, A000-BFFF
see: board/mmc1, mmc1/shapes-second, mmc1/control
```

Picks the shapes in the first half of what the video chip sees, or all of them.

| Bits | Name | What they do |
|---|---|---|
| 0-4 | Shapes | Which 4 KB show. If both halves are switched as one, bit 0 is left out |

If the shapes are in memory, there is little to choose. Larger boards use the spare bits for
something else: to pick between two halves of a program of 512 KB, or between banks of extra memory.

## MMC1: shapes, second half

```fact
id: mmc1/shapes-second
at: nes MMC1, C000-DFFF
see: board/mmc1, mmc1/shapes-first, mmc1/control
```

Picks the shapes in the second half of what the video chip sees.

| Bits | Name | What they do |
|---|---|---|
| 0-4 | Shapes | Which 4 KB show there |

If both halves are switched as one, nothing listens to this.

## MMC1: which program

```fact
id: mmc1/program
at: nes MMC1, E000-FFFF
see: board/mmc1, mmc1/control, nes/bank
```

Picks the bank of the program, and switches the extra memory on and off.

| Bits | Name | What they do |
|---|---|---|
| 4 | Memory off | 1 makes the memory at 6000 disappear |
| 0-3 | Bank | Which 16 KB show in the window that switches. If all 32 KB are switched as one, bit 0 is left out |

Switching the memory off keeps saved games safe when the power goes, and the processor stores
nonsense for a moment.

## MMC2

```fact
id: board/mmc2
at: nes MMC2
see: mmc2/shapes, mmc2/program, board/mmc4
guide: cartridges.md#a-picture-that-switches-its-own-shapes
```

Lets the picture switch its own shapes while it is being drawn, with no help from the program.

It was made for *Punch-Out!!*, whose boxers are so large that the shapes for one screen don't fit in
what the video chip sees.

Each half of the shapes has two banks to choose from. When the video chip has read shape FD, the
first one shows from then on, and after shape FE the second. The game puts those two shapes in its
picture wherever it wants the change.

It also switches 8 KB of the program at a time. The other 24 KB always stay.

## MMC4

```fact
id: board/mmc4
at: nes MMC4
see: board/mmc2, mmc2/shapes, mmc4/program
guide: cartridges.md#a-picture-that-switches-its-own-shapes
```

An MMC2 with larger pieces of program: 16 KB at a time.

The picture switches its own shapes in the same way, with shapes FD and FE. Only three games have
it, all of them sold in Japan. *Fire Emblem* is one.

It listens a little differently. In the first half of the shapes, the MMC2 goes by the top line of
FD and FE only, and the MMC4 by any of their lines.

## MMC2: which program

```fact
id: mmc2/program
at: nes MMC2, A000-AFFF
see: board/mmc2, nes/bank, nes/fixed-bank
```

Picks the bank at the beginning of the program.

| Bits | Name | What they do |
|---|---|---|
| 0-3 | Bank | Which 8 KB show at 8000 |

A000 to FFFF always shows the last three banks. So a store here comes from code that stays, even if
the address is in the middle of it.

## MMC4: which program

```fact
id: mmc4/program
at: nes MMC4, A000-AFFF
see: board/mmc4, nes/bank, nes/fixed-bank
```

Picks the bank in the first half of the program.

| Bits | Name | What they do |
|---|---|---|
| 0-3 | Bank | Which 16 KB show at 8000 |

C000 to FFFF always shows the last bank.

## MMC2 and MMC4: which shapes

```fact
id: mmc2/shapes
at: nes MMC2, B000-BFFF
at: nes MMC2, C000-CFFF
at: nes MMC2, D000-DFFF
at: nes MMC2, E000-EFFF
at: nes MMC4, B000-BFFF
at: nes MMC4, C000-CFFF
at: nes MMC4, D000-DFFF
at: nes MMC4, E000-EFFF
see: board/mmc2, board/mmc4, nes/shapes
guide: cartridges.md#a-picture-that-switches-its-own-shapes
```

Says which two banks of shapes the picture can choose from, for each half.

| Bits | Name | What they do |
|---|---|---|
| 0-4 | Shapes | Which 4 KB of shapes |

There are four of these, 4 KB of addresses apart. B000 is for the first half after the picture has
shown shape FD, and C000 for after FE. D000 and E000 are the same for the second half.

The program sets them once, and the picture then switches back and forth by itself, many times in
each picture.

## MMC2 and MMC4: how the screens lie

```fact
id: mmc2/screens
at: nes MMC2, F000-FFFF
at: nes MMC4, F000-FFFF
see: nes/screens, board/mmc2, board/mmc4
```

Says how the console's two screens are arranged.

| Bits | Name | What they do |
|---|---|---|
| 0 | Screens | 0 puts them side by side, and 1 one above the other |

A game can change it at any time, for a part that scrolls the other way.

## MMC3

```fact
id: board/mmc3
at: nes MMC3
see: mmc3/select, mmc3/count, nes/line-counter
guide: cartridges.md#a-chip-that-counts-lines
```

Switches program and shapes in small pieces, and counts the picture's lines.

Nintendo made it, and hundreds of games have it, among them *Super Mario Bros. 3* and *Kirby's
Adventure*.

The program is in pieces of 8 KB, and two of the four windows switch. The shapes are in pieces of 1
or 2 KB, so a game can change the shapes of one enemy and leave the rest.

It interrupts the processor after as many lines as the program asked for. That is how the row at the
bottom of *Super Mario Bros. 3* stays where it is.

It has eight registers. It looks at only three wires of the address, so each answers at half of 8
KB: the even addresses, or the odd ones.

## MMC3: what comes next

```fact
id: mmc3/select
at: nes MMC3, 8000-9FFE by 2
at: nes TxSROM, 8000-9FFE by 2
at: nes TQROM, 8000-9FFE by 2
see: mmc3/bank, board/mmc3, nes/window
```

Says which window the next number at 8001 is for, and how the windows are laid out.

| Bits | Name | What they do |
|---|---|---|
| 7 | Shapes | 0 has the two large pieces first, and 1 the four small ones |
| 6 | Program | 0 has bank 6 at 8000, and 1 has it at C000. The other shows the last bank but one |
| 0-2 | Which | 0 and 1 are for 2 KB of shapes each, and 2 to 5 for 1 KB. 6 and 7 are for 8 KB of the program |

So switching takes two stores: which one here, and what to show at 8001.

With an interrupt between the two, that could change this register as well. So the code for an
interrupt has to put back what was here.

## MMC3: which bank

```fact
id: mmc3/bank
at: nes MMC3, 8001-9FFF by 2
see: mmc3/select, board/mmc3, nes/bank
```

Picks the bank for the window that 8000 named.

| Bits | Name | What they do |
|---|---|---|
| 0-7 | Bank | Which piece to show, counted in 8 KB for the program and 1 KB for the shapes |

For the two large pieces of shapes, bit 0 is left out, as they are two small ones side by side. For
the program, the top two bits are.

## MMC3: how the screens lie

```fact
id: mmc3/screens
at: nes MMC3, A000-BFFE by 2
at: nes TQROM, A000-BFFE by 2
see: nes/screens, board/mmc3
```

Says how the console's two screens are arranged.

| Bits | Name | What they do |
|---|---|---|
| 0 | Screens | 0 puts them side by side, and 1 one above the other |

A few cartridges have memory for all four screens. Then there is nothing to arrange, and this does
nothing.

## MMC3: extra memory

```fact
id: mmc3/memory
at: nes MMC3, A001-BFFF by 2
at: nes TxSROM, A001-BFFF by 2
at: nes TQROM, A001-BFFF by 2
see: nes/saved-memory, nes/cartridge-memory, board/mmc3
```

Switches the memory at 6000 on and off, and can keep it from being changed.

| Bits | Name | What they do |
|---|---|---|
| 7 | On | 0 makes the memory disappear |
| 6 | Read only | 1 ignores whatever a program stores there |

Games use it to keep saved games safe when the power goes, and the processor stores nonsense for a
moment.

## MMC3: how many lines

```fact
id: mmc3/count
at: nes MMC3, C000-DFFE by 2
at: nes TxSROM, C000-DFFE by 2
at: nes TQROM, C000-DFFE by 2
see: mmc3/start-over, mmc3/interrupts-on, nes/line-counter
guide: cartridges.md#a-chip-that-counts-lines
```

How many of the picture's lines to count before interrupting.

| Bits | Name | What they do |
|---|---|---|
| 0-7 | Lines | What the counter starts from |

The counter doesn't change right away. It takes this number the next time that it starts over, which
it does by itself after it has reached 0.

It can't see the lines themselves. It listens to a wire between the video chip and the shapes, which
goes up once in each line.

## MMC3: start counting again

```fact
id: mmc3/start-over
at: nes MMC3, C001-DFFF by 2
at: nes TxSROM, C001-DFFF by 2
at: nes TQROM, C001-DFFF by 2
see: mmc3/count, nes/line-counter
```

Has the counter start over at the next line, whatever is stored here.

It then takes the number from C000. A program does this once in each picture, before the first line,
so that the count begins at the top.

The byte makes no difference. Only the address counts.

## MMC3: interrupts off

```fact
id: mmc3/interrupts-off
at: nes MMC3, E000-FFFE by 2
at: nes TxSROM, E000-FFFE by 2
at: nes TQROM, E000-FFFE by 2
see: mmc3/interrupts-on, idea/irq, nes/line-counter
```

Stops the counter from interrupting, and calls off an interrupt that is waiting.

The routine for the interrupt has to do this, or the processor would be interrupted again as soon as
it returns. To be interrupted another time, it then stores something at E001.

The byte makes no difference. The counter itself goes on.

## MMC3: interrupts on

```fact
id: mmc3/interrupts-on
at: nes MMC3, E001-FFFF by 2
at: nes TxSROM, E001-FFFF by 2
at: nes TQROM, E001-FFFF by 2
see: mmc3/interrupts-off, mmc3/count, idea/irq
```

Lets the counter interrupt the processor when it gets to 0.

The byte makes no difference. Only the address counts.

The I flag has to be 0 as well, or the processor doesn't listen.

## DxROM

```fact
id: board/dxrom
at: nes DxROM
see: dxrom/select, dxrom/bank, board/mmc3
guide: cartridges.md#the-boards
```

Switches program and shapes in small pieces, as the MMC3 does, but can't count lines.

Namco made the chip, before there was an MMC3, and Nintendo's worked the same way and could do more.
This one always has the same layout, and can't arrange the screens.

*Gauntlet* and *Karnov* have it.

## DxROM: what comes next

```fact
id: dxrom/select
at: nes DxROM, 8000-9FFE by 2
see: dxrom/bank, board/dxrom, nes/window
```

Says which window the next number at 8001 is for.

| Bits | Name | What they do |
|---|---|---|
| 0-2 | Which | 0 and 1 are for 2 KB of shapes each, and 2 to 5 for 1 KB. 6 is for the program at 8000, and 7 at A000 |

So switching takes two stores: which one here, and what to show at 8001.

## DxROM: which bank

```fact
id: dxrom/bank
at: nes DxROM, 8001-9FFF by 2
see: dxrom/select, board/dxrom, nes/bank
```

Picks the bank for the window that 8000 named.

| Bits | Name | What they do |
|---|---|---|
| 0-5 | Bank | Which piece to show, counted in 8 KB for the program and 1 KB for the shapes |

For the two large pieces of shapes, bit 0 is left out, as they are two small ones side by side. The
program has at most 16 pieces, so it needs only four of the bits.

## TxSROM

```fact
id: board/txsrom
at: nes TxSROM
see: txsrom/bank, board/mmc3, nes/screens
guide: cartridges.md#the-boards
```

An MMC3 that also picks which screen shows in each of the four places.

One wire is moved. The highest bit of a bank of shapes no longer picks shapes, but one of the
console's two screens. So a program can arrange them in ways that other boards can't, such as one
screen in three of the places.

*Armadillo* and *NES Play Action Football* have it.

As the bit is gone, there is only room for 128 KB of shapes, which is half of what an MMC3 can have.

## TxSROM: which bank

```fact
id: txsrom/bank
at: nes TxSROM, 8001-9FFF by 2
see: mmc3/select, board/txsrom, nes/screens
```

Picks the bank for the window that 8000 named, and for shapes also a screen.

| Bits | Name | What they do |
|---|---|---|
| 7 | Screen | For shapes, which of the console's two screens shows in the place that goes with this window |
| 0-6 | Bank | Which piece to show, counted in 8 KB for the program and 1 KB for the shapes |

The video chip asks for a screen in the same way as for shapes, so the MMC3 answers with one of its
banks. The four windows for the first half of the shapes stand for the four places.

## TQROM

```fact
id: board/tqrom
at: nes TQROM
see: tqrom/bank, board/mmc3, nes/picture-ram
guide: cartridges.md#the-boards
```

An MMC3 with shapes in ROM and in memory, both at once.

So most shapes are there from the start, and the program can still draw a few of its own. *Pin-Bot*
and *High Speed* have it, which are both pinball tables.

One bit of each bank number says which of the two it is about.

## TQROM: which bank

```fact
id: tqrom/bank
at: nes TQROM, 8001-9FFF by 2
see: mmc3/select, board/tqrom, nes/picture-rom
```

Picks the bank for the window that 8000 named, and for shapes also which chip.

| Bits | Name | What they do |
|---|---|---|
| 6 | Memory | For shapes, 1 shows a piece of the memory, and 0 one of the ROM |
| 0-5 | Bank | Which piece to show, counted in 8 KB for the program and 1 KB for the shapes |

There are 8 KB of memory, so eight pieces of it.

## MMC5

```fact
id: board/mmc5
at: nes MMC5
see: mmc5/screens, mmc5/line, mmc5/program-size, nes/cartridge-chip, board/mmc3
guide: cartridges.md#the-boards
```

The largest chip that Nintendo put in cartridges. It changes how much the console can show.

It switches the program and the shapes in pieces of four sizes, and sprites can have other shapes than
the background. It has 1 KB of memory of its own, which can be one more screen. It knows which line is
being drawn, and it multiplies.

*Castlevania III* has it, and so do some twenty more, many of them war games with large maps.

Nobody tells it about the picture. It listens to what the video chip reads, and works out from that
where a line begins and whether a shape is for a sprite.

Its registers are from 5000 to 5206, where most cartridges have nothing. So a store there is for the
chip, and one in the program's addresses only matters if there is memory.

Ours can't do all of it yet. Three things are missing: colors and shapes for each tile, a second
picture beside the first, and the chip's own voices.

## MMC5: how large the program's pieces are

```fact
id: mmc5/program-size
at: nes MMC5, 5100
see: mmc5/program, mmc5/last-program, nes/window, board/mmc5
```

Says how the program's 32 KB of addresses are divided up.

| Bits | Name | What they do |
|---|---|---|
| 0-1 | Sizes | 0 is one piece of 32 KB, and 1 is two of 16 KB. 2 is one of 16 KB and then two of 8 KB. 3 is four of 8 KB |

Small pieces let a program swap a little and keep the rest. In large ones, it needs fewer stores.

The banks are always counted in pieces of 8 KB. So a larger piece leaves out the lowest bits of its
bank's number.

## MMC5: how large the pieces of shapes are

```fact
id: mmc5/shape-size
at: nes MMC5, 5101
see: mmc5/sprite-shapes, mmc5/background-shapes, nes/shapes, board/mmc5
```

Says how many shapes are switched at once.

| Bits | Name | What they do |
|---|---|---|
| 0-1 | Size | 0 is 8 KB, 1 is 4 KB, 2 is 2 KB and 3 is 1 KB |

1 KB is 64 shapes. With pieces that small a game can change one enemy, and leave everything else.

A piece listens to the last of the registers for its addresses, and counts banks in its own size. The
chip works out where a bank is when its number is stored. So a program sets this first.

## MMC5: the lock on its memory

```fact
id: mmc5/protect
at: nes MMC5, 5102
at: nes MMC5, 5103
see: nes/cartridge-memory, nes/saved-memory, board/mmc5
```

Keeps the cartridge's memory as it is, unless both halves of the lock are open.

| Bits | Name | What they do |
|---|---|---|
| 0-1 | Key | 2 in 5102 and 1 in 5103 let the program write. Anything else doesn't |

When the power goes, the processor stores nonsense for a moment. It is unlikely to get both of these
right first, so saved games stay whole.

## MMC5: what its own memory is for

```fact
id: mmc5/memory-use
at: nes MMC5, 5104
see: nes/chip-memory, mmc5/screens, board/mmc5
```

Picks one of four uses for the 1 KB inside the chip.

| Bits | Name | What they do |
|---|---|---|
| 0-1 | Use | 0 is one more screen. 1 is colors and shapes for each tile. 2 is memory like any other. 3 is the same, but nothing can be stored there |

With 0 or 1 it is for the picture, and the program can't read it. It can only store there while a
picture is being drawn. At other times the byte is lost.

With 2 or 3 it is for the program, and a screen that shows it is empty.

## MMC5: which screen goes where

```fact
id: mmc5/screens
at: nes MMC5, 5105
see: mmc5/memory-use, mmc5/fill-tile, nes/screens, board/mmc5
```

Says what shows in each of the four places for a screen, one by one.

| Bits | Name | What they do |
|---|---|---|
| 6-7 | Below right | The same four choices |
| 4-5 | Below left | The same four choices |
| 2-3 | Top right | The same four choices |
| 0-1 | Top left | 0 and 1 are the console's own screens, 2 is the chip's memory, and 3 is one tile everywhere |

On simple boards a wire decides, and there are only two ways. Here a program can have three
different screens, or the same one in all four places.

## MMC5: the tile that fills a screen

```fact
id: mmc5/fill-tile
at: nes MMC5, 5106
see: mmc5/fill-colors, mmc5/screens, nes/background
```

Which tile shows in all 960 places of a screen that is filled.

| Bits | Name | What they do |
|---|---|---|
| 0-7 | Tile | Its number among the background's shapes |

It takes one store, where drawing a screen takes about a thousand. A game can use it to have the
whole screen change or go blank at once.

## MMC5: the colors of a filled screen

```fact
id: mmc5/fill-colors
at: nes MMC5, 5107
see: mmc5/fill-tile, mmc5/screens, nes/colors
```

Which colors the tile has that fills a screen.

| Bits | Name | What they do |
|---|---|---|
| 0-1 | Colors | Which of the background's four sets |

The chip answers for the whole screen with this, so all of it has the same colors.

## MMC5: which memory shows at 6000

```fact
id: mmc5/memory
at: nes MMC5, 5113
see: nes/cartridge-memory, mmc5/program, mmc5/protect, board/mmc5
```

Picks 8 KB of the cartridge's memory, for 6000 to 7FFF.

| Bits | Name | What they do |
|---|---|---|
| 0-3 | Bank | Which 8 KB of memory show at 6000 |

A cartridge has up to 64 KB of it, on one chip or two. Bit 2 picks the chip. With only one, half of
the numbers lead to nothing.

## MMC5: which program

```fact
id: mmc5/program
at: nes MMC5, 5114
at: nes MMC5, 5115
at: nes MMC5, 5116
see: mmc5/last-program, mmc5/program-size, nes/bank, board/mmc5
```

Picks what shows in a piece of the program's addresses: a bank of the program, or of memory.

| Bits | Name | What they do |
|---|---|---|
| 7 | ROM | 1 shows the program, and 0 shows memory |
| 0-6 | Bank | Which 8 KB. A larger piece leaves out the lowest bits |

5114 is for 8000, 5115 for A000 and 5116 for C000, if all pieces have 8 KB. A piece of 16 KB at 8000
listens to 5115. Those that aren't needed do nothing.

Memory here is a good place for code that a program unpacks or writes for itself.

## MMC5: which program at the end

```fact
id: mmc5/last-program
at: nes MMC5, 5117
see: mmc5/program, mmc5/program-size, memory/vectors, board/mmc5
```

Picks the bank in the last piece of the program's addresses, up to FFFF.

| Bits | Name | What they do |
|---|---|---|
| 0-6 | Bank | Which 8 KB. A larger piece leaves out the lowest bits |

This one can't be memory. The processor looks here for where to begin, so there has to be a program.

When the console is switched on it shows the last bank, and the reset button brings that back.

## MMC5: shapes for sprites

```fact
id: mmc5/sprite-shapes
at: nes MMC5, 5120
at: nes MMC5, 5121
at: nes MMC5, 5122
at: nes MMC5, 5123
at: nes MMC5, 5124
at: nes MMC5, 5125
at: nes MMC5, 5126
at: nes MMC5, 5127
see: mmc5/background-shapes, mmc5/shape-size, mmc5/high-bits, nes/sprite
```

Which shapes sprites are made of, in eight pieces of 1 KB. While sprites are small, the background has
these too.

| Bits | Name | What they do |
|---|---|---|
| 0-7 | Shapes | The lower bits of the bank's number. 5130 has two more |

5120 is for the first 64 shapes, 5121 for the next 64, and so on. A larger piece only listens to the
last register for its addresses.

## MMC5: shapes for the background

```fact
id: mmc5/background-shapes
at: nes MMC5, 5128
at: nes MMC5, 5129
at: nes MMC5, 512A
at: nes MMC5, 512B
see: mmc5/sprite-shapes, mmc5/shape-size, mmc5/high-bits, nes/background
```

Which shapes the background is made of, while sprites are tall.

| Bits | Name | What they do |
|---|---|---|
| 0-7 | Shapes | The lower bits of the bank's number. 5130 has two more |

The video chip has room for 512 shapes, which sprites and the background have to share. With these,
each gets its own, as the chip swaps them in the middle of every line.

There are only four, for 4 KB. Both halves of the background's shapes are the same.

With small sprites nothing listens to these. The chip overhears from 2000 how large sprites are.

## MMC5: the highest bits for shapes

```fact
id: mmc5/high-bits
at: nes MMC5, 5130
see: mmc5/sprite-shapes, mmc5/background-shapes
```

Two more bits for the next bank of shapes that a program chooses.

| Bits | Name | What they do |
|---|---|---|
| 0-1 | Highest | Bits 8 and 9 of the bank's number |

Each register for shapes takes these along at the moment that it is stored. So changing this later
does nothing to those.

With 1 KB at a time, 8 bits only reach 256 KB. This lets a game have up to a megabyte.

## MMC5: the line to interrupt at

```fact
id: mmc5/line
at: nes MMC5, 5203
see: mmc5/line-state, nes/line-counter, idea/irq, board/mmc5
guide: cartridges.md#a-chip-that-counts-lines
```

Which line of the picture to interrupt at.

| Bits | Name | What they do |
|---|---|---|
| 0-7 | Line | From 1 to 239. With 0, or with more than there are lines, it never does |

The MMC3 counts down, so a program has to work out how many lines are left. Here it just names the
line, and that stays the same in every picture.

The chip finds the lines by listening. At the end of each one the video chip reads the same address
several times in a row, and it does so nowhere else.

## MMC5: where the picture is

```fact
id: mmc5/line-state
at: nes MMC5, 5204
see: mmc5/line, nes/line-counter, idea/irq, board/mmc5
```

Lets the chip interrupt, and says whether the line has come.

| Bits | Name | What they do |
|---|---|---|
| 7 | Interrupt | Storing 1 lets it interrupt, and 0 doesn't. Reading gives 1 once the picture has reached the line |
| 6 | Drawing | Reading gives 1 while a picture is being drawn |

Reading it also clears bit 7, and ends the interrupt. Until then the chip goes on asking, or until the
next picture begins.

It notices the line even if it may not interrupt. So a program can also wait for bit 7 by reading this
over and over.

## MMC5: multiplying

```fact
id: mmc5/multiply
at: nes MMC5, 5205
at: nes MMC5, 5206
see: board/mmc5, asl
```

Store two numbers here, and read what they make.

| Bits | Name | What they do |
|---|---|---|
| 0-7 | Number | One of the two numbers. Reading gives half of the result, the lower 8 bits at 5205 and the higher at 5206 |

The processor can't multiply. A program has to add and shift its way there, which takes over a hundred
cycles. Here the result is ready by the next instruction.
