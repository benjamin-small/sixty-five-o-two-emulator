# Registers

The places for numbers inside the processor.

Sources: MOS Technology's *MCS6500 Programming Manual* and *Hardware Manual*, and the reference at
pagetable.com. Everything is in our own words.

## A: the accumulator

```fact
id: register/a
see: lda, sta, adc, register/x
check: with a = 05, c = 0: ADC #$03 gives a = 08
```

Where nearly all of the work is done. It holds one byte.

Adding, subtracting and changing single bits all take one number from A, and leave the answer there.
So a program keeps loading A, doing something to it, and storing it again.

Its old name says what it was for: a place where a sum accumulates.

## X

```fact
id: register/x
see: ldx, inx, mode/absolute-x, register/y
check: with x = 02, 0402 = 22: LDA $0400,X gives a = 22
```

Holds one byte. It is mostly for counting, and for saying which item of a list is meant.

An instruction can add it to an address. A program that counts X up in a loop can go through a list
with that, one byte at a time.

It can't do sums, other than adding or subtracting one. But it is the only way to the stack pointer,
with `TXS` and `TSX`.

## Y

```fact
id: register/y
see: ldy, iny, mode/indirect-y, register/x
check: with 0010 = 00, 0011 = 04, y = 02, 0402 = 22: LDA ($10),Y gives a = 22
```

Holds one byte. Like X, it counts and says which item of a list is meant.

What it can do that X can't is to go through a list that a pointer leads to. `LDA ($10),Y` is how
most programs read text or pictures that can be anywhere.

With both, a program can keep track of two things at once, such as where to read and where to write.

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

## PC: the program counter

```fact
id: register/pc
see: jmp, jsr, idea/address
check: LDA $1234 gives pc = 0303
check: JMP $1234 gives pc = 1234
```

The address of the next byte of the program. It is the only register with room for a whole address.

It moves on by itself as the processor reads an instruction. Jumps, calls and branches put another
address in it, and that is all that jumping is.

No instruction reads it straight out. `JSR` leaves a copy on the stack, though, and some programs
look there to find out where they are.

## P: the flags as a byte

```fact
id: register/p
see: php, plp, flag/b, memory/stack
check: with n = 1, v = 0, d = 0, i = 1, z = 0, c = 1, sp = FF: PHP gives 01FF = B5
check: with sp = FE, 01FF = 81: PLP gives n = 1, c = 1, z = 0
```

All the flags together in one byte, in the order `NV1BDIZC`, as they look on the stack.

`PHP` and interrupts put it there. `PLP` and `RTI` take it back.

Only six of the eight are real. The third from the left is always 1. The fourth, B, is only made up
for the stack, to tell where the byte came from.
