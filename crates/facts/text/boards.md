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
