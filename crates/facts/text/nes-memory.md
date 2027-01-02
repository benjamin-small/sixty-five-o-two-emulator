# The NES's memory

What the NES's processor and its video chip find at each address, and what a cartridge has to do
with it.

Sources: the NESdev wiki. Everything is in our own words.

## Memory

```fact
id: nes/memory
at: nes Memory
see: nes/memory-again, memory/zero-page, idea/variable
```

The rest of the console's own memory. With the zero page and the stack, it is 2 KB in all.

That was little even then, as memory cost more than ROM. So the program and everything that never
changes stays in the cartridge, and only what does change is here.

Many games use 0200 to 02FF for a list of where all the sprites are. Once in each picture they have
it copied to the video chip in one go.

## The same memory again

```fact
id: nes/memory-again
at: nes The same memory again
see: idea/mirror, nes/memory
```

The 2 KB from 0000 to 07FF, three more times. 0800 is the same byte as 0000.

Two wires of the address aren't connected to the memory, so it can't tell these addresses apart. It
saved a part, and nothing else needed the room.

Programs just use the first ones.

## PPU: the NES's video chip

```fact
id: nes/video-chip
at: nes Video chip
see: nes/2000, nes/pause, nes/shapes, nes/screens, idea/chip-register, idea/mirror
```

Draws the picture, 60 times a second, from shapes of 8 by 8 dots. Its registers are at 2000.

It has only eight registers, which come round again every 8 addresses, up to 3FFF.

Unlike in a C64, it has memory of its own, with addresses of its own. The processor can't see that.
To store something there, a program stores the address in 2006, in two halves, and then the bytes in
2007, one after another. And it has to do so between two pictures, or the picture breaks up.

The name is short for "picture processing unit".

## Sound, sprites and controllers

```fact
id: nes/sound-and-controllers
at: nes Sound, sprites and controllers
see: nes/4015, nes/4014, nes/controller, idea/chip-register, nes/video-chip
guide: sound.md#numbers-in-notes-out
```

Registers that are on the same chip as the processor, from 4000 to 401F.

4000 to 4013 and 4015 are for the sound: five voices, one of which plays recordings.

Storing a number in 4014 copies 256 bytes to the video chip, for the sprites. The processor stands
still until that is done, for 513 cycles or 514.

4016 and 4017 are the controllers. They answer with one button at a time, so a program reads each of
them eight times.

## Nothing in this cartridge

```fact
id: nes/nothing
at: nes Nothing in this cartridge
see: idea/nothing, nes/cartridge, nes/cartridge-memory
```

The console leaves these addresses to the cartridge, and this one has nothing here.

Everything from 4020 on is the cartridge's. Most put their program at 8000 and more memory, if they
have any, at 6000. A few have registers or memory from 4020 to 5FFF, such as the MMC5.

Reading here gives whatever was on the wires before.

## The cartridge's chip

```fact
id: nes/cartridge-chip
at: nes The cartridge's chip
see: board/mmc5, nes/chip-memory, idea/chip-register
```

Registers of a chip in the cartridge, which few games have here. A program sets them by storing numbers.

On most boards the chip listens where the program is. The MMC5 does so down here, and the console
leaves these addresses alone. Three of its registers can also be read.

Between them there are gaps, where nothing listens.

## The chip's own memory

```fact
id: nes/chip-memory
at: nes The chip's own memory
see: mmc5/memory-use, mmc5/screens, board/mmc5, nes/cartridge-memory
```

1 KB of memory inside the chip itself, apart from any other that the cartridge has.

It can be one more screen for the video chip, or memory for the program. It can even hold code. 5104
says which.

While it is for the picture, a program can't read it, and gets whatever was on the wires before.

## Cartridge memory

```fact
id: nes/cartridge-memory
at: nes Cartridge memory
see: nes/saved-memory, idea/ram, nes/cartridge
```

Memory that the cartridge brings along, usually 8 KB. That is four times as much as the console has.

Large games needed it, for maps that change or for unpacking things. It made the cartridge dearer,
so many games got by without.

This one has no battery, so it is empty again each time the console is switched on.

## Saved memory

```fact
id: nes/saved-memory
at: nes Saved memory
see: nes/cartridge-memory, idea/ram
```

Memory in the cartridge that a battery keeps going while the console is off.

It is where saved games are. The battery is a small round one, like that in a watch, and it lasts
for decades, as keeping memory alive takes next to nothing. Many are empty by now, and the saved
games are gone.

As power goes on and off, the processor can store nonsense here. So games also keep a sum of all the
bytes. If it doesn't fit later, they know that something went wrong.

On this page, your browser stands in for the battery.

## Cartridge memory that is off

```fact
id: nes/memory-off
at: nes Cartridge memory switched off
see: nes/saved-memory, nes/cartridge-memory, mmc3/memory, idea/nothing
```

The cartridge has memory here, but the program has switched it off.

Reading gives whatever was on the wires before, and a store is lost. What is in the memory stays as
it was.

Games do this to protect what they saved. As power goes off, the processor can store nonsense
anywhere, and memory that is off doesn't hear it. Only some boards can switch it, such as the MMC1
and the MMC3.

## The cartridge's program

```fact
id: nes/cartridge-program
at: nes Cartridge program
see: nes/bank, nes/window, idea/rom, memory/vectors
guide: cartridges.md#bank-switching
```

The program, from 8000 to FFFF. It is in a ROM in the cartridge, and there is room for 32 KB of it.

A larger program is cut into banks, and the cartridge shows some of them at a time. So what is here
can change while a program runs.

Storing something here can't change the ROM. But if there is a chip that switches banks, it listens,
and takes the byte as an order.

## Cartridge

```fact
id: nes/cartridge
see: nes/board, nes/bank, nes/cartridge-program
guide: cartridges.md#what-the-console-leaves-to-the-cartridge
```

The other half of the computer. Without one, an NES has no program to run and no shapes to draw.

Its chips are wired straight to the console's processor and video chip when you push it in. They
answer for some of the addresses, just like the chips in the console.

So its makers could put anything they liked in it: more memory, a battery, a counter, even more
voices. That is how the last games for the NES could do so much more than the first, on the same
console.

## Board

```fact
id: nes/board
see: nes/cartridge, nes/bank, board/nrom, board/mmc3
guide: cartridges.md#the-boards
```

The circuit board in a cartridge, with its ROMs and the chip that switches between their banks.

Many games shared the same few kinds of board. An emulator has to know which one a game has, as each
takes its orders in its own way.

A `.nes` file says so with a number, which people call its "mapper". Someone made up those numbers
long after the games were sold, as the ROMs alone don't tell.

## Bank

```fact
id: nes/bank
see: nes/window, nes/fixed-bank, board/mmc1, sta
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

## Window

```fact
id: nes/window
see: nes/bank, nes/fixed-bank, idea/memory-map
guide: cartridges.md#bank-switching
```

A stretch of addresses that shows one bank at a time, such as 8000 to BFFF.

Think of a long strip of paper behind a hole in a wall. The hole stays where it is, and the strip
moves. The processor always looks through the same hole.

How large the windows are is up to the board. Small ones let a program swap a part and keep the
rest, and large ones took fewer parts to make.

The video chip has windows of its own, for the shapes.

## A bank that always stays

```fact
id: nes/fixed-bank
see: nes/bank, nes/window, memory/vectors
guide: cartridges.md#bank-switching
```

A window that the program can't switch. It shows the same bank all the time, usually the last.

The code that switches the other banks is in here. If it switched away the bank that it is in
itself, the next instruction would come from the new one.

It is mostly at the end, as the processor looks in the last six bytes for where to start and where
to go for an interrupt. Those have to be there whatever else is showing.

Some boards have none. Then every bank needs its own copy of those bytes, and of the code that
switches.

## Shapes

```fact
id: nes/shapes
see: nes/picture-rom, nes/picture-ram, nes/colors, nes/video-chip, idea/bit
guide: cartridges.md#shapes-in-rom-or-in-memory
```

Pictures of 8 by 8 dots, which everything on the screen is made of. Each is 16 bytes.

Each dot is a number from 0 to 3, which takes two bits. The first 8 bytes have one bit of every dot,
and the other 8 have the other. Which colors 0 to 3 stand for is kept elsewhere, so the same shape
can be used in several colors.

The video chip sees 512 of them at once, in two halves of 256. A larger picture, such as a hero, is
several shapes side by side.

People also call them "tiles", and the places they are in "pattern tables".

## Picture ROM

```fact
id: nes/picture-rom
see: nes/picture-ram, nes/shapes, nes/bank
guide: cartridges.md#shapes-in-rom-or-in-memory
```

A ROM in the cartridge with shapes, which is wired to the video chip and not to the processor.

The shapes are there from the start, and the program doesn't have to copy anything. If there are
banks, one store can change hundreds of shapes at once. That is a good way to turn wheels or make
water flow.

But the program can't change a single dot in them.

Its other name is "CHR ROM", for "character".

## Picture RAM

```fact
id: nes/picture-ram
see: nes/picture-rom, nes/shapes, idea/ram
guide: cartridges.md#shapes-in-rom-or-in-memory
```

Memory in the cartridge for shapes. It is empty at first, and the program fills it in.

It has to copy the shapes from its own ROM, a byte at a time and between two pictures. That is slow,
so many games go dark for a moment when they show a new place.

In return, a program can keep the shapes in fewer bytes and unpack them, or draw new ones as it
runs.

## How the screens are arranged

```fact
id: nes/screens
see: nes/background, nes/2005, idea/mirror, nes/board
```

The console has memory for two screens of background, but there is room for four. This says which
goes where.

The video chip shows one screen's worth out of four, which lie two by two, and it can scroll across
all of them. Each of the two that there are shows up twice.

Side by side suits a game that scrolls left and right, as there is always a new part ready beyond
the edge. One above the other suits one that goes up and down.

A wire in the cartridge decides. On simple boards it is always the same, and others can change it at
any time. A few bring memory for the missing two.

People call this "mirroring".

## A counter for lines

```fact
id: nes/line-counter
see: board/mmc3, mmc5/line, idea/irq, nes/video-chip
guide: cartridges.md#a-chip-that-counts-lines
```

Some cartridges count the lines of the picture as they are drawn, and then interrupt the processor.

The picture is drawn from the top, line by line. If a program changes something when it is half
done, only the lower half shows it. That is how a score can stay in its place above a world that
moves.

The hard part is to do it at the right line. The console itself doesn't help much, but a counter in
the cartridge can tell a program the moment.
