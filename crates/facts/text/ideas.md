# Ideas

What the other entries take for granted.

Sources: MOS Technology's *MCS6500 Programming Manual* and *Hardware Manual*, and the reference at
pagetable.com. Everything is in our own words.

## Byte

```fact
id: idea/byte
see: idea/bit, idea/hexadecimal, idea/negative
check: with a = FF, c = 0: ADC #$01 gives a = 00, c = 1
```

A number from 0 to 255. It is all that a place in memory, or a register such as A, can hold.

What it means is up to the program. The same byte can be a number of lives, a letter, a color, a
part of a picture, or an instruction.

Counting past 255 starts again at 0, like the wheels in an old car's mileage counter. Larger numbers
take two bytes or more.

## Bit

```fact
id: idea/bit
see: idea/byte, and, ora, asl
check: with a = FF: AND #$01 gives a = 01
```

A single 0 or 1. Eight of them make a byte.

They are numbered from the right, from 0 to 7. Bit 0 is worth 1, bit 1 is worth 2, bit 2 is worth 4,
and so on up to bit 7, which is worth 128. A byte is the sum of those that are 1.

Chips often use each bit as a switch of its own. So a program that wants to flip one has to leave
the other seven as they are, which is what `AND`, `ORA` and `EOR` are good for.

## Hexadecimal: counting in sixteens

```fact
id: idea/hexadecimal
see: idea/byte, idea/address
```

A shorter way to write bytes, with sixteen digits: 0 to 9, and then A to F for 10 to 15.

The first digit of `2C` counts sixteens and the second counts ones, so it is 2 times 16 plus 12, or
44.

Two digits are always one byte, from `00` to `FF`, and four are an address. That is why everyone who
works with these computers uses it. Each digit is also exactly four bits, so with some practice you
can see the bits in it.

In assembly, a `$` in front says that a number is hexadecimal.

## Negative numbers

```fact
id: idea/negative
see: flag/n, flag/v, idea/byte
check: with a = 05, c = 0: ADC #$FF gives a = 04
check: with x = 00: DEX gives x = FF, n = 1
```

A byte has no minus sign. By agreement, 128 to 255 can stand for -128 to -1.

Counting down from 0 leads to 255, so 255 stands for -1, 254 for -2, and so on. The trick is that
adding works without any changes: 5 plus 255 is 260, which leaves 4 in the byte, and 5 minus 1 is 4
too.

All of those have a 1 in bit 7, the leftmost, and the N flag is a copy of it.

The processor doesn't know whether you mean 255 or -1. Only the program does.

## Decimal mode

```fact
id: idea/decimal
see: flag/d, adc, sbc, sed
check: with a = 09, d = 1, c = 0: ADC #$01 gives a = 10
check: with a = 99, d = 1, c = 0: ADC #$01 gives a = 00, c = 1
```

A way to keep two decimal digits in a byte, so that `09` plus `01` is `10`.

Each half of the byte holds a digit from 0 to 9. That wastes some room, but the digits are ready to
be shown. Otherwise a program has to divide by ten again and again to find them, and this processor
can't divide. So it suits a score.

`ADC` and `SBC` work this way while the D flag is 1. Nothing else does, not even `INC`.

The NES has a processor that lacks this. D can be set there, and makes no difference.

## Address

```fact
id: idea/address
see: idea/hexadecimal, idea/page, idea/low-byte-first
```

The number of a place in memory, from 0000 to FFFF. There are 65,536 of them.

The processor has 16 wires to say which place it means, and so it can't tell more than that apart.

Not every address leads to memory. The processor just calls out a number, and whatever is wired up
to answer does. That can be a chip which draws the picture or plays sounds, so storing a byte there
can change a color, or start a note.

## Low byte first

```fact
id: idea/low-byte-first
see: idea/address, idea/pointer, mode/absolute
check: with 0010 = 34, 0011 = 12: JMP ($0010) gives pc = 1234
```

An address in memory has its second half first: 1234 is kept as `34 12`.

It looks backwards, but it saves time. The processor reads the `34` first, and can already add X to
it while it fetches the `12`.

It is like that everywhere: in instructions, in pointers, and at the end of memory, where the
processor finds out where to start.

Even the stack is no exception. The first half goes on it first, but as the stack grows downwards,
the two end up in the same order.

## Page

```fact
id: idea/page
see: idea/address, idea/cycle, memory/zero-page
check: with x = 01, 0500 = 22: LDA $04FF,X gives a = 22
quicker: LDA $0200,X than LDA $02FF,X
```

256 bytes in a row whose addresses begin with the same two digits: 0200 to 02FF, for one.

The processor adds up only one byte at a time. If it adds X to an address and the sum stays in the
page, it is done with one addition. If not, it has to correct the first half as well, which takes a
cycle more.

So where a table begins can change how fast a program is. Programs that count every cycle place
their tables with care.

Two pages are special: the first is the zero page, and the second is the stack.

## Pointer

```fact
id: idea/pointer
see: mode/indirect-y, idea/low-byte-first, memory/zero-page
check: with 0010 = 00, 0011 = 04, y = 00, 0400 = 22: LDA ($10),Y gives a = 22
```

Two bytes in memory that hold an address, and so say where something else is.

A program can change them, and with that the place it works on. One routine can draw any picture, if
whoever calls it says in a pointer where the picture is.

It also gets around a limit. X and Y can only count to 255, but a pointer can walk through all of
memory.

Loads and stores can only use a pointer that is in the zero page.

## Clock cycle

```fact
id: idea/cycle
see: idea/page, mode/zero-page
quicker: LDA $10 than LDA $1000
```

One tick of the clock. In each of them the processor reads one byte or writes one.

A C64 in Europe has 985,248 in a second, and an NES in America has 1,789,773. Every instruction
takes between 2 and 7, or 8 for a few that nobody documented. Fetching its own bytes is part of
that.

It never rests. When it has nothing to read, it reads something anyway and ignores it. You can see
those reads if you go through a program one cycle at a time.

Games count them, as there are only so many until the next picture has to be ready.

## Routine

```fact
id: idea/routine
see: jsr, rts, memory/stack
guide: debugging.md#who-called-it
```

A piece of program with one job, which other pieces can call whenever they need it done.

`JSR` goes there, and `RTS` at its end comes back to wherever it was called from. So the same
routine can be called from many places, and can call others.

The processor doesn't mark where one begins. A debugger can only tell because something calls it.

People write in a comment which registers a routine needs and which it changes, as the processor
keeps none of them safe.

## IRQ: interrupt request

```fact
id: idea/irq
see: flag/i, idea/nmi, rti, memory/stack
```

A chip asks for attention, and the processor drops what it is doing to run a routine for it.

It finishes the instruction it is at. Then it puts the address of the next one on the stack, and the
flags on top, and goes to the address that is kept at FFFE and FFFF. `RTI` at the end of that
routine puts everything back, and the program never notices, as long as the routine leaves the
registers as they were.

Timers and video chips ask like this, to have something done at the right moment.

While the I flag is 1, the processor doesn't listen.

## NMI: an interrupt that can't be refused

```fact
id: idea/nmi
see: idea/irq, flag/i, rti
```

Works like an IRQ, but the I flag can't stop it.

The name is short for "non-maskable interrupt". It has an address of its own, at FFFA and FFFB.

It only counts when the wire goes from high to low. A chip that keeps it low gets one interrupt and
no more.

On an NES it says that a picture is finished, and most games prepare the next one then. On a C64 the
RESTORE key is wired to it.

## Reset

```fact
id: idea/reset
see: idea/irq, idea/low-byte-first, register/pc
```

How the processor starts: it reads an address from FFFC and FFFD, and goes there.

It happens when the computer is switched on, or someone presses its reset button. Nothing else is
cleared. Memory keeps what it had, so a program has to set up everything that it relies on.

It takes the same steps as an interrupt, but only reads where that would write. That is why the
stack pointer is 3 lower afterwards.

## Undocumented instructions

```fact
id: idea/undocumented
see: lax, slo, jam
```

Things the processor does that its makers never wrote down, and never promised.

It has 256 possible instructions, and 151 of them are in the manual. The others weren't switched
off, as that would have cost space on the chip. They do whatever its wiring happens to do, which is
often two known instructions at once.

Some are useful, and games and demos do use them. Some lock up the processor. A few give different
results on different chips, or on a warm one.

Listings in this project mark them with a star.
