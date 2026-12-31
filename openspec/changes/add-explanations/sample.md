# Sample entries

Fifteen entries, to judge the writing by. The sample on the page reads this file, so what you
see there is what is here. The page adds what it works out for itself: bytes, cycles and flags, and
what the machine holds right now. None of that is written in an entry.

Each has a heading, then a block for programs to read, then its text. The first paragraph is what
shows when you point at something. The rest comes when you ask for more. `check` lines are run on the
emulator by a test: one says how things are, then a line of code, and what comes after "gives" has to be so.

## LDA: load A

```fact
id: lda
see: sta, flag/z, beq
guide: debugging.md#go-one-step-at-a-time
check: LDA #$00 gives a = 00, z = 1, n = 0
check: LDA #$80 gives a = 80, z = 0, n = 1
check: with 0200 = 22: LDA $0200 gives a = 22, 0200 = 22
```

Copies a byte into A, the register where most of the work is done.

A register is a place for one byte inside the processor. There are only three for everyday use: A, X
and Y. Whatever a program wants to add, compare or move has to go through one of them.

With a `#`, the byte is in the program itself: `LDA #$05` puts 5 in A. Without one, the number is
an address, and the byte is whatever is there. It stays there too, as loading only copies.

Loading also sets Z if the byte is 0. So a program can load the number of lives and ask at once
whether there are any left.

## STA: store A

```fact
id: sta
see: lda, c64/d011, nes/bank
check: with a = 22: STA $0200 gives 0200 = 22, a = 22
check: with a = 00, z = 0: STA $0200 gives z = 0
check: with a = 01: STA $D011 gives c64 screen = off
```

Copies A into memory.

A keeps its value, so a program can store the same byte in several places in a row. No flag changes
either.

What is at an address isn't always memory. On a C64, storing at D011 can switch the screen off, as the
video chip is listening there. In an NES cartridge, storing in what looks like ROM can switch
to another bank.

## BEQ: branch if equal

```fact
id: beq
see: flag/z, lda
guide: debugging.md#go-one-step-at-a-time
check: with z = 1: BEQ $0310 gives pc = 0310
check: with z = 0: BEQ $0310 gives pc = 0302
```

Jumps if Z is 1. If it is 0, the program carries on with the next line.

This is how a program decides anything. One instruction sets the flags, and a branch looks at one of
them.

It says "equal" because Z is 1 after comparing two bytes that are the same. After a load, read it as
"if that was zero".

A branch can't go far: at most 127 bytes on from the next line, or 128 back. To get further, programs use
the opposite branch to skip over a `JMP`, which can go anywhere.

## JSR: call a routine

```fact
id: jsr
see: memory/stack, register/sp
guide: debugging.md#who-called-it
check: with sp = FF: JSR $1234 gives pc = 1234, sp = FD, 01FF = 03, 01FE = 02
```

Goes to a routine, and leaves a note on the stack of where to come back to.

A routine is a piece of program with a job of its own, which can be called from many places. It ends
with `RTS`, which takes the note off the stack and carries on after the call.

The note is an address, in two bytes. It is that of the last byte of the `JSR`, and `RTS` adds one. So
the number you find on the stack is one less than where the program goes back to.

## Z: the zero flag

```fact
id: flag/z
see: beq, flag/c, lda
check: with a = 05: CMP #$05 gives z = 1
check: with a = 05: CMP #$04 gives z = 0
check: with x = 01: DEX gives x = 00, z = 1
check: with a = 00, z = 0: STA $0200 gives z = 0
```

Answers one question about the last result: was it zero? 1 is yes, and 0 is no.

It reads backwards at first, as a result of 0 makes Z 1. Think of it as an answer, not as a copy.

Loading, counting, adding and comparing all give a new answer. Storing doesn't. Comparing is subtracting and
throwing the result away, so two bytes that are the same leave Z at 1.

`BEQ` jumps if it is 1, and `BNE` if it is 0.

## C: the carry flag

```fact
id: flag/c
see: flag/z
check: with a = C8, c = 0: ADC #$64 gives a = 2C, c = 1
check: with a = C8, c = 1: ADC #$01 gives a = CA, c = 0
check: with a = 05: CMP #$05 gives c = 1
check: with a = 04: CMP #$05 gives c = 0
check: with a = 81: ASL A gives a = 02, c = 1
```

Holds what didn't fit in a byte after adding, and says which was larger after comparing.

A byte goes up to 255. Add 200 and 100, and the byte that is left is 44. C is then 1, for the 256
that got lost. The next `ADC` adds C in, and that is how programs work with numbers too large for
one byte. It is also why they clear C first, with `CLC`, if they don't want that.

After comparing, C is 1 if the register was at least as large, and 0 if it was smaller. `BCS`
jumps if C is 1, and `BCC` if it is 0.

Shifting moves every bit of a byte along by one, and the one that falls off the end lands here.

## SP: the stack pointer

```fact
id: register/sp
see: memory/stack, jsr
check: with sp = FF, a = 22: PHA gives sp = FE, 01FF = 22
check: with sp = 00, a = 22: PHA gives sp = FF, 0100 = 22
check: with x = FF, sp = 10: TXS gives sp = FF
```

Says where on the stack the next byte will go.

It holds only the second half of the address, as the stack is always between 0100 and 01FF. When it
says F6, the next byte goes to 01F6.

It counts down as things are put on the stack, and up as they come off. So the lower it is, the
fuller the stack.

Nothing stops it at the bottom. After 00 it goes around to FF, and new bytes land on top of the
oldest ones. A program that calls without ever returning ends that way.

## Zero page: a one-byte address

```fact
id: mode/zero-page
see: memory/zero-page, mode/absolute-x
check: with 0010 = 22: LDA $10 gives a = 22
quicker: LDA $10 than LDA $1000
```

Names a place in the first 256 bytes of memory, with one byte instead of two.

`LDA $10` reads 0010. The first half of the address is always 00, so the program doesn't have to
say it. That makes the instruction a byte shorter and a cycle quicker than one with a whole
address.

The `$` means that a number is hexadecimal: it counts in sixteens, with A to F after 9. So `$10`
is 16.

## Address plus X

```fact
id: mode/absolute-x
see: mode/zero-page, lda
check: with x = 05, 0405 = 22: LDA $0400,X gives a = 22
check: with x = 01, 0500 = 22: LDA $04FF,X gives a = 22
quicker: LDA $0400,X than LDA $04FF,X
```

Adds X to an address, to get at one item of a list.

`LDA $0400,X` reads 0400 if X is 0, 0401 if X is 1, and so on. A loop that counts X can go through
256 bytes with the same instruction.

X stays as it was. So does the address in the program: the sum is made anew each time.

Memory is in pages of 256 bytes, whose addresses begin with the same two digits. If adding X leads
into the next page, reading takes one more cycle, as the processor has to correct the first half of
the address.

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
an NES, a game has all of it. On a C64, the first two bytes are switches in the processor itself. BASIC
and the C64's own software use most of the rest, unless a game takes over the machine.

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

It fills from the end, 01FF, downwards. Taking something off doesn't wipe it, so below the stack pointer
you see what used to be there.

The bytes don't say what they are for. The debugger knows only because it watched each call being
made.

## Screen control

```fact
id: c64/d011
at: c64 D011, again every 40 to D3FF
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
at: c64 region KERNAL ROM
see: memory/zero-page, jsr
```

The C64's own software, from E000 to FFFF: it reads the keys, prints, and loads files.

A program can call its routines instead of writing its own. `JSR $FFD2` prints a character, for
one. Those addresses are the same on every C64, and "KERNAL" is how Commodore spelled it.

There is memory behind it, with the same addresses. Reading gives the ROM, and storing goes to the memory
behind. A program that wants to use that memory can switch the ROM off at address 0001. Then it
has to handle interrupts by itself, as the last bytes of the ROM say where those go.

The one on this page is a free replacement, as Commodore's still belongs to its owners.

## Bank

```fact
id: nes/bank
see: board/mmc1, sta
guide: cartridges.md#bank-switching
```

One piece of a cartridge's memory that is too large to be seen all at once.

The processor has room for 32 KB of program, from 8000 to FFFF. A larger one is cut into equal
pieces, called banks, and the cartridge shows a few of them at a time. The program asks for
another by storing a number at an address in the cartridge.

So one address can lead to different code at different times. That's why we write the bank first: `3:8123`
is address 8123 while bank 3 is there.

On many boards one bank always stays. The code that switches the others is in it, as code that
switched itself away would carry on in the middle of something else.

## MMC1

```fact
id: board/mmc1
see: nes/bank
guide: cartridges.md#the-boards
```

A chip in the cartridge that switches banks, and takes its orders one bit at a time.

Nintendo made it, and *The Legend of Zelda* and *Metroid* have one. It switches the program and
the shapes, and says how the console's screens are arranged.

It has few wires, so it hears only one bit of each number that is stored. A program stores five times,
lowest bit first. The address of the fifth says what the order is about: the arrangement (8000), the
shapes (A000 and C000), or the program (E000).

If the top bit of the number is 1, the chip forgets what it has heard and waits for five new ones.
