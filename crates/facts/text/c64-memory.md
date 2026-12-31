# The C64's memory

What the C64's processor finds at each address.

Sources: Commodore's *Programmer's Reference Guide*, the memory map at pagetable.com, and Christian
Bauer's article on the video chip. Everything is in our own words.

## The processor port

```fact
id: c64/processor-port
at: c64 Processor port
see: c64/0001, c64/0000, c64/behind-rom, c64/kernal-rom
```

Two bytes that are inside the processor itself. They say what is at A000, D000 and E000.

A C64 has 64 KB of memory, and also ROMs and chips. That is more than the processor can name, so
some addresses are shared, and address 0001 says who gets them. `37` shows both ROMs and the chips.
`35` is common in games: no ROMs, but still the chips. With `34`, all of it is memory.

0000 says which of the port's wires the program sets, and which it reads. It is rarely changed.

Some of the other wires go to the tape recorder. The C64's processor is a 6510, which is a 6502 with
these wires added.

## Port: which wires the program sets

```fact
id: c64/0000
at: c64 Processor port, 0000
see: c64/0001, c64/processor-port
```

Says for each wire of the port at 0001 whether the program sets it or reads it.

| Bits | Name | What it does |
|---|---|---|
| 0-5 | Direction | 1 for a wire that the program sets, 0 for one that it reads |

`2F` is what the KERNAL stores here, and hardly any program changes it. That sets every wire but the one
for the tape recorder's buttons.

Until something is stored, all are 0. The wires that pick the ROMs are then pulled to 1, so a C64 always
starts with its ROMs in view.

## Port: what is in view

```fact
id: c64/0001
at: c64 Processor port, 0001
see: c64/processor-port, c64/behind-rom, c64/character-rom, c64/0000
```

Switches the ROMs and the chips in and out of the processor's view, and runs the tape recorder.

| Bits | Name | What it does |
|---|---|---|
| 5 | Tape motor | 0 runs it |
| 4 | Tape button | Reads 0 while one is held down |
| 3 | Tape data | What to write on the tape |
| 2 | Chips | 1 has the chips at D000, and 0 the character ROM |
| 1 | KERNAL | 1 has its ROM at E000, and 0 memory |
| 0 | BASIC | 1 has its ROM at A000, if bit 1 is 1 too, and 0 memory |

`37` is what a C64 starts with. `36` takes only BASIC away, `35` both ROMs, and `34` the chips as well.

With 0 in both of the lowest bits, everything is memory, whatever bit 2 says.

## System variables

```fact
id: c64/system-variables
at: c64 System variables
see: c64/kernal-rom, idea/variable, idea/pointer
```

Where the C64's own software keeps its notes, from 0200 to 03FF.

The line that someone types goes to 0200, and the keys that wait their turn to 0277. The color of
the next character is at 0286.

At 0314 is a pointer that programs like to change. On each interrupt the KERNAL goes wherever it
leads, so a program can put the address of its own routine there. That is how music goes on playing
while you type.

From 033C to 03FB is a buffer for the tape recorder. Without one it is free, and short programs used
to go there.

## Screen memory

```fact
id: c64/screen-memory
at: c64 Screen memory
see: c64/color-memory, c64/character-rom, c64/video-chip
```

One byte for each character on the screen, 40 to a row and 25 rows, starting at the top left.

The byte says which of 256 shapes to draw. 1 is A and 2 is B, so it isn't the same as the codes that
a program prints with. Storing `01` in 0400 puts an A in the corner at once, without asking anyone.

40 times 25 is 1000, and that leaves 24 bytes of this area. The last eight say where the shapes of
the eight sprites are.

This is where it is when a C64 starts. A program can have the video chip look elsewhere, and many
games do. Then this is memory like any other.

## Program memory

```fact
id: c64/program-memory
at: c64 Program memory
see: idea/code, c64/behind-rom, c64/ram
```

The largest piece of memory that nothing else needs: 38 KB, from 0800 to 9FFF.

BASIC keeps its programs here, from 0801 on. Even games in machine code often begin with one line of
BASIC, such as `10 SYS 2064`, so that people can start them with `RUN`. `SYS` goes to the address
after it.

What the video chip draws from is often here too: shapes, sprites and whole pictures. It can only
see 16 KB at a time, so games plan carefully what goes where.

## The BASIC ROM

```fact
id: c64/basic-rom
at: c64 BASIC ROM
see: c64/kernal-rom, c64/behind-rom, c64/processor-port
```

Where the C64's BASIC is, from A000 to BFFF. It reads what people type, and runs it.

A game in machine code has no use for it. Switching it off gives 8 KB more memory, in one piece with
the 38 KB before it and the 4 KB after.

The one here is a free replacement, and it isn't finished: it can't do much yet. The **BASIC** in
this page's list is another one. It was made by Microsoft, whose BASIC the C64's grew out of, and it
is in memory below A000.

## Free memory

```fact
id: c64/ram
at: c64 RAM
see: c64/behind-rom, c64/program-memory, idea/ram
```

Memory with no other purpose. Nothing is in front of it right now.

From C000 to CFFF it is always like this. It is only 4 KB, but BASIC doesn't know about it, so it
was the favorite place for a routine that worked beside a BASIC program.

Anywhere else, there would be a ROM or chips in front of it. The program has switched those off, to
use the memory behind them.

## The character ROM

```fact
id: c64/character-rom
at: c64 Character ROM
see: c64/screen-memory, c64/processor-port, c64/video-chip
```

The shapes of the letters, 8 bytes for each: a row of 8 dots in every byte.

There are 512 of them, in two sets. One has capital letters and symbols for drawing, and the other
has small letters too. The second half of each set is the first half again, with light and dark
swapped, which is what the cursor blinks with.

The video chip reads it all the time. The processor usually doesn't see it, as the chips' registers
are in front of it. A program that wants to change a few letters shows it for a moment, copies it to
memory, and has the video chip use the copy.

## VIC-II: the C64's video chip

```fact
id: c64/video-chip
at: c64 Video chip
see: c64/line, c64/sprite, c64/bitmap, c64/d011, idea/mirror
guide: sprites.md#go-through-one-line
```

Draws the picture, a dot at a time and 50 times a second. Its registers are at D000.

It has 47 registers, for the colors, the eight sprites, scrolling, and which kind of picture it is.
They come round again every 64 addresses, up to D3FF.

It reads the same memory as the processor, and normally takes turns with it. When it needs more, it
holds the processor up. That happens on every eighth line, for a row of characters, and wherever
there are sprites.

It doesn't keep the picture anywhere. It makes each line just as the screen needs it. So a program
that changes a register at the right moment can have another color, or more sprites, further down.

## SID: the C64's sound chip

```fact
id: c64/sound-chip
at: c64 Sound chip
see: c64/voice, c64/filter, c64/d418, idea/mirror
guide: sound-c64.md#play-a-note-yourself
```

Plays three voices at once. Its registers are at D400.

Each voice has a pitch, one of four kinds of wave, and a way to fade in and out. A filter can make
them duller or thinner. Nothing else in a home computer sounded like it, and people still write
music for it.

It has 29 registers, which come round again every 32 addresses. Nearly all of them can only be
written. A program can't ask it what it is playing, so games keep a copy of what they stored.

## Color memory

```fact
id: c64/color-memory
at: c64 Color memory
see: c64/screen-memory, c64/video-chip, idea/chip-register
```

The color of each character on the screen, in the same order as screen memory.

There are 16 colors, so each needs only half a byte. This memory has just the lower half. The upper
half of whatever you read here means nothing, and programs throw it away.

It is a chip of its own, with its own wires to the video chip. That is how the chip gets a character
and its color in a single cycle. It also means that color memory can't be moved, even when a program
has moved the screen.

## CIA 1: the timers, the keyboard and the joysticks

```fact
id: c64/timer-1
at: c64 Timer chip 1
see: c64/timer, c64/keyboard, c64/joystick, c64/clock, c64/timer-2
```

Counts time, and tells which keys and joysticks are held. Its registers are at DC00.

It has two timers, which count clock cycles down to 0 and can then interrupt the processor. The
KERNAL sets one to do that 60 times a second. Each time, it looks at the keys and blinks the cursor.

The keys are wired up as 8 rows and 8 columns. A program picks a row, and reads which columns are
connected. The joysticks share those wires, so moving one can look like typing.

There is a clock for hours, minutes and seconds too. It has 16 registers, which come round again
every 16 addresses.

## CIA 2: more timers, and the way to the disk drive

```fact
id: c64/timer-2
at: c64 Timer chip 2
see: c64/dd00, c64/dd01, idea/nmi, c64/timer-1
```

The same chip again, wired to other things. Its registers are at DD00.

Its interrupts go to the processor's NMI wire, so the I flag can't stop them.

Two bits of DD00 say which 16 KB of memory the video chip sees. The others go to the plug for the
disk drive and the printer.

The drive has a processor and memory of its own. It is another small computer, and the two talk over
one wire for the data, a bit at a time. That is why it is so slow.

## The expansion area

```fact
id: c64/expansion
at: c64 Expansion
see: idea/nothing, idea/chip-register, nes/cartridge
```

Left free for whatever is plugged into the back: DE00 to DFFF.

A cartridge can have registers here. Those that loaded disks faster, or froze a game to copy it,
used them to switch their ROMs in and out. So did larger games.

Nothing is plugged in here, so nothing listens.

## Memory behind a ROM

```fact
id: c64/behind-rom
see: c64/processor-port, idea/rom, c64/kernal-rom
```

A C64 has memory at every address, even where the processor sees a ROM or a chip.

Reading gives what is in front. Storing where there is a ROM goes to the memory behind it, so a
program can fill that without switching anything. Where there are chips, they get the byte instead.

To read it, a program changes address 0001. It has to take care with interrupts first, as the last
bytes of the KERNAL say where they go. With the ROM off, what counts is whatever is in the memory
there.

The video chip always sees the memory, and never these ROMs. That makes this a good place for
pictures.

## The KERNAL ROM

```fact
id: c64/kernal-rom
at: c64 KERNAL ROM
see: c64/behind-rom, jsr, memory/vectors
```

The C64's own software, from E000 to FFFF: it reads the keys, prints, and loads files.

A program can call its routines instead of writing its own. `JSR $FFD2` prints a character, for one.
Those addresses are the same on every C64, and "KERNAL" is how Commodore spelled it.

There is memory behind it, with the same addresses. Reading gives the ROM, and storing goes to the
memory behind. A program that wants to use that memory can switch the ROM off at address 0001. Then
it has to handle interrupts by itself, as the last bytes of the ROM say where those go.

The one on this page is a free replacement, as Commodore's still belongs to its owners.
