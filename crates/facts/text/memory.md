# Memory

What can be at an address, on any computer with this processor.

Sources: MOS Technology's *MCS6500 Hardware Manual*, Commodore's *Programmer's Reference Guide*, and
the NESdev wiki. Everything is in our own words.

## Memory map

```fact
id: idea/memory-map
see: idea/address, idea/chip-register, idea/rom, idea/ram
```

The plan of a computer: which addresses lead to memory, which to a chip, and which to nothing.

The processor doesn't know this plan. It puts an address on its wires, and a few other chips work
out who has to answer. So two computers with the same processor can look very different to a
program.

It can even change while a program runs. A C64 can put memory where a ROM was, and a cartridge for
the NES can show another part of itself.

## ROM: read-only memory

```fact
id: idea/rom
see: idea/ram, nes/bank, c64/behind-rom
```

Memory that was filled in a factory. It keeps its contents without power, and a program can't change
it.

So it is where a computer's own software is, and the game in a cartridge. It is there the moment
that the power comes on.

Storing something there does no harm, and the ROM stays as it is. But other chips can hear it. On a
C64 the byte goes to the memory behind the ROM, and many cartridges take it as an order.

Here, you can change a ROM's bytes in **Memory**, just to see what happens.

## RAM: memory that can change

```fact
id: idea/ram
see: idea/rom, idea/variable, idea/reset
check: with a = 22: STA $0200 gives 0200 = 22
```

Memory that a program can store things in, and read back later. It forgets everything without power.

What is in it when the power comes on is anyone's guess, so a program sets up all that it needs
first. Those that forget to may work on one computer and not on another.

A C64 has 64 KB of it, and an NES has only 2 KB for the program, with another 2 KB for the screens.
Some cartridges bring more.

The name is short for "random access memory", which only means that any byte can be reached at once.

## Chip register

```fact
id: idea/chip-register
see: idea/memory-map, idea/mirror, sta, idea/bit
```

An address that leads into a chip instead of memory. Storing a byte there makes the chip do
something.

There is no special instruction for making a sound or changing a color. A program does it with
`STA`, as if it were storing in memory, and a chip hears it.

It isn't memory, though. Some registers can only be written, and reading them gives something else.
With others, reading alone changes something, such as calling off an interrupt. So the panels here
look without touching.

## Mirror: the same thing at another address

```fact
id: idea/mirror
see: idea/memory-map, nes/memory-again, c64/video-chip
```

Something that answers at several addresses, because a chip doesn't look at every wire.

An address has 16 wires. A chip with 64 registers needs six of them to tell its registers apart. If
nobody connected the others, the same registers come round again every 64 addresses.

It saved parts, and it was harmless, as programs could just use the first ones. There is still only
one of each, so a store at one address shows up at all of them.

## An address where nothing answers

```fact
id: idea/nothing
see: idea/memory-map, nes/nothing
```

No chip is there. Storing does nothing, and reading gives whatever was on the wires before.

The wires between the chips hold a byte for a moment after it was put there. For `LDA $5000` on an
NES that is `50`, the last byte of the instruction itself.

A program that reads there usually has a mistake in it. A few games came to rely on what they got.

People call this "open bus".

## Variable

```fact
id: idea/variable
see: idea/ram, memory/zero-page, idea/pointer
check: with 0010 = 03: DEC $10 gives 0010 = 02
```

A place in memory that a program keeps something in, such as how many lives are left.

To the processor it is only an address. The name is for people, and it is in the source. When a
program is assembled, each name turns into its address.

For the programs that come with this page we have the source, so you see the names. For any other,
you can work out what an address is for by watching when it changes.

Those used most are often in the zero page, where they are quickest to reach.

## Code and data

```fact
id: idea/code
see: idea/byte, idea/undocumented, register/pc
check: LDA $0300 gives a = AD
```

Bytes that run are code, and bytes that a program reads are data. In memory, they look the same.

`A9` can be the start of `LDA #$00`, a shade in a picture, or the number 169. It only becomes an
instruction when PC gets there. If a program goes wrong and runs into data, the processor takes that
for instructions, and does something strange.

So a list of instructions made from memory is a guess. The one here follows every jump and branch
from where the program starts, and takes note of what has run. What it never reaches, it shows as
data.

## The zero page

```fact
id: memory/zero-page
at: c64 Zero page
at: nes Zero page
at: flat Zero page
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
at: c64 Stack
at: nes Stack
at: flat Stack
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

## The last six bytes

```fact
id: memory/vectors
at: flat Vectors
see: idea/reset, idea/irq, idea/nmi, idea/low-byte-first
```

Three addresses, from FFFA to FFFF, that say where to go for an NMI, a reset and an IRQ.

The processor has these places built in. When it starts, it can't know where the program is, so it
looks in FFFC and FFFD. For an NMI it looks in FFFA and FFFB, and for an IRQ or `BRK` in FFFE and
FFFF.

Each is two bytes, low byte first. People call them "vectors", as they point somewhere.

There has to be something at the end of memory the moment that the power comes on. That is why a C64
has a ROM there, and why the end of an NES cartridge always shows the same bank, on most boards.

## Plain memory

```fact
id: memory/plain
at: flat Memory
see: idea/ram, memory/zero-page, memory/vectors
```

Memory with no other purpose. A program can use it for whatever it likes.

This is a processor with 64 KB of memory and nothing else: no screen, no sound and no keys. It is
good for trying out a piece of code, or for testing the processor.

Only three parts are special to the processor: the first 256 bytes, the stack after that, and the
last six bytes.
