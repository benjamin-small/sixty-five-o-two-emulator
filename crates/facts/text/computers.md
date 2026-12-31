# Computers

A first few entries about memory and chips.

Sources: Commodore's *Programmer's Reference Guide*, Christian Bauer's article on the video chip,
the memory map at pagetable.com, and the NESdev wiki. Everything is in our own words.

## The zero page

```fact
id: memory/zero-page
see: mode/zero-page, memory/stack
check: with 0010 = 00, 0011 = 04, y = 02, 0402 = 22: LDA ($10),Y gives a = 22
quicker: LDA $10 than LDA $1000
```

The first 256 bytes of memory, which the processor gets to quickest.

An address here fits in one byte, so instructions that use it are shorter and quicker. It's also
where a load or a store looks for a pointer: two bytes that say where something else is.

That makes it the best place for whatever a program uses most, and there is never enough of it. On
an NES, a game has all of it. On a C64, the first two bytes are switches in the processor itself.
BASIC and the C64's own software use most of the rest, unless a game takes over the machine.

## The stack

```fact
id: memory/stack
see: register/sp, jsr
guide: debugging.md#who-called-it
check: with sp = FF, a = 22: PHA gives 01FF = 22, sp = FE
check: with sp = FE, 01FF = 22: PLA gives a = 22, sp = FF, 01FF = 22
```

256 bytes, from 0100 to 01FF, for things that the processor has to come back to.

It works like a stack of plates: the last one on is the first one off. A call leaves its way back
here. An interrupt leaves that and the flags. Programs put a byte here for a moment, with `PHA`, and
take it back with `PLA`.

It fills from the end, 01FF, downwards. Taking something off doesn't wipe it, so below the stack
pointer you see what used to be there.

The bytes don't say what they are for. The debugger knows only because it watched each call being
made.

## Screen control

```fact
id: c64/d011
see: sta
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

## The KERNAL ROM

```fact
id: c64/kernal-rom
see: memory/zero-page, jsr
```

The C64's own software, from E000 to FFFF: it reads the keys, prints, and loads files.

A program can call its routines instead of writing its own. `JSR $FFD2` prints a character, for one.
Those addresses are the same on every C64, and "KERNAL" is how Commodore spelled it.

There is memory behind it, with the same addresses. Reading gives the ROM, and storing goes to the
memory behind. A program that wants to use that memory can switch the ROM off at address 0001. Then
it has to handle interrupts by itself, as the last bytes of the ROM say where those go.

The one on this page is a free replacement, as Commodore's still belongs to its owners.

## Bank

```fact
id: nes/bank
see: board/mmc1, sta
guide: cartridges.md#bank-switching
```

One piece of a cartridge's memory that is too large to be seen all at once.

The processor has room for 32 KB of program, from 8000 to FFFF. A larger one is cut into equal
pieces, called banks, and the cartridge shows a few of them at a time. The program asks for another
by storing a number at an address in the cartridge.

So one address can lead to different code at different times. That's why we write the bank first:
`3:8123` is address 8123 while bank 3 is there.

On many boards one bank always stays. The code that switches the others is in it, as code that
switched itself away would carry on in the middle of something else.

## MMC1

```fact
id: board/mmc1
see: nes/bank
guide: cartridges.md#the-boards
```

A chip in the cartridge that switches banks, and takes its orders one bit at a time.

Nintendo made it, and *The Legend of Zelda* and *Metroid* have one. It switches the program and the
shapes, and says how the console's screens are arranged.

It has few wires, so it hears only one bit of each number that is stored. A program stores five
times, lowest bit first. The address of the fifth says what the order is about: the arrangement
(8000), the shapes (A000 and C000), or the program (E000).

If the top bit of the number is 1, the chip forgets what it has heard and waits for five new ones.
