# Ways to name what an instruction works on

`LDA` always loads A. What comes after it says from where. These are called addressing modes.

Sources: MOS Technology's *MCS6500 Programming Manual*, the reference at pagetable.com, and the
public set of cases that the processor is tested with. Everything is in our own words.

## Nothing to name

```fact
id: mode/implied
see: mode/accumulator, idea/cycle
check: with x = 01: INX gives x = 02, pc = 0301
```

The instruction says it all by itself, so it is a single byte.

`INX` can only mean X, and `RTS` always looks on the stack.

The processor still reads the byte after it, as it does nothing without reading or writing. Then it
ignores that byte, and reads it again as the next instruction.

## A itself

```fact
id: mode/accumulator
see: register/a, asl, mode/implied
check: with a = 01: ASL A gives a = 02, pc = 0301
```

Works on A, and not on a byte in memory.

Only the four that shift and rotate have this: `ASL A`, `LSR A`, `ROL A` and `ROR A`. The same four
can also work straight on memory.

Some people leave out the `A`, and just write `ASL`.

## A byte in the program

```fact
id: mode/immediate
see: mode/zero-page, idea/hexadecimal
check: LDA #$05 gives a = 05
quicker: LDA #$05 than LDA $05
```

The byte to use is in the program itself, right after the instruction. That is what the `#` says.

`LDA #$05` puts 5 in A. `LDA $05`, without the `#`, reads whatever is at address 0005. Leaving it
out by mistake is one of the most common errors in assembly, and it can take a long time to find.

The byte is always the same, unless the program changes itself.

## Zero page: a one-byte address

```fact
id: mode/zero-page
see: memory/zero-page, mode/absolute-x
check: with 0010 = 22: LDA $10 gives a = 22
quicker: LDA $10 than LDA $1000
```

Names a place in the first 256 bytes of memory, with one byte instead of two.

`LDA $10` reads 0010. The first half of the address is always 00, so the program doesn't have to say
it. That makes the instruction a byte shorter and a cycle quicker than one with a whole address.

The `$` means that a number is hexadecimal: it counts in sixteens, with A to F after 9. So `$10` is
16.

## Zero page plus X

```fact
id: mode/zero-page-x
see: mode/zero-page, mode/absolute-x, register/x
check: with x = 02, 0012 = 22: LDA $10,X gives a = 22
check: with x = 10, 0005 = 22: LDA $F5,X gives a = 22
quicker: LDA $10 than LDA $10,X
```

Adds X to an address in the first 256 bytes, to get at one item of a short list.

`LDA $10,X` reads 0010 if X is 0, 0011 if X is 1, and so on.

It never leaves the zero page. If the sum is too large, it starts again at 0000: with 10 in X, `LDA
$F5,X` reads 0005.

## Zero page plus Y

```fact
id: mode/zero-page-y
see: mode/zero-page-x, ldx, stx
check: with y = 02, 0012 = 22: LDX $10,Y gives x = 22
check: with y = 10, 0005 = 22: LDX $F5,Y gives x = 22
```

Adds Y to an address in the first 256 bytes. Only `LDX` and `STX` have it.

They can't add X, as that is what they load or store. For anything else, there is the same with X.

It never leaves the zero page. If the sum is too large, it starts again at 0000.

## A whole address

```fact
id: mode/absolute
see: mode/zero-page, idea/address, idea/low-byte-first
check: with 1234 = 22: LDA $1234 gives a = 22
quicker: LDA $10 than LDA $1000
```

Names any place in memory, with an address of two bytes.

It reaches everything: memory, ROM, and the chips that answer at addresses of their own.

In memory, the second half of the address comes first. `LDA $1234` is the bytes `AD 34 12`.

If the address begins with 00, the shorter form does the same, and is quicker.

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

## Address plus Y

```fact
id: mode/absolute-y
see: mode/absolute-x, mode/indirect-y, register/y
check: with y = 05, 0405 = 22: LDA $0400,Y gives a = 22
quicker: LDA $0400,Y than LDA $04FF,Y
```

Adds Y to an address, to get at one item of a list.

It is the same as with X, and useful when X is busy with something else.

Fewer instructions have it. Those that change a byte in memory, such as `INC`, can only add X.

If the sum is in the next page, reading takes one more cycle.

## Through a pointer

```fact
id: mode/indirect
see: jmp, idea/pointer, mode/indirect-y
check: with 0314 = 34, 0315 = 12: JMP ($0314) gives pc = 1234
```

The address is somewhere in memory, and the brackets say where to look it up. Only `JMP` has this
form.

`JMP ($0314)` reads two bytes, at 0314 and 0315, and goes to the address that they hold. A program
can change those, to lead the same jump somewhere else.

If the first of them is the last byte of its page, the chip reads the second from the wrong place.

## Through a pointer in a list

```fact
id: mode/indirect-x
see: mode/indirect-y, idea/pointer, register/x
check: with x = 02, 0012 = 00, 0013 = 04, 0400 = 22: LDA ($10,X) gives a = 22
```

Adds X to an address in the zero page, and finds a pointer there that leads to the byte.

With 2 in X, `LDA ($10,X)` takes the pointer at 0012 and 0013. So X picks one pointer out of a list
of them.

It is rarely used, as few programs have room for such a list. Its cousin with Y outside the brackets
is everywhere.

## Through a pointer, plus Y

```fact
id: mode/indirect-y
see: idea/pointer, register/y, memory/zero-page
check: with 0010 = 00, 0011 = 04, y = 02, 0402 = 22: LDA ($10),Y gives a = 22
check: with 0010 = FF, 0011 = 04, y = 01, 0500 = 22: LDA ($10),Y gives a = 22
```

Finds a pointer in the zero page, and adds Y to the address in it.

`LDA ($10),Y` takes the address that is kept at 0010 and 0011, adds Y, and reads from there.

It is the only way to go through something of any length, anywhere in memory. Y counts through 256
bytes, and then the program adds one to the second byte of the pointer.

If Y leads into the next page, reading takes one more cycle.

## A nearby address

```fact
id: mode/relative
see: beq, bne, idea/negative
check: with z = 1: BEQ $0310 gives pc = 0310
check: with z = 1: BEQ $02F0 gives pc = 02F0
```

Says how far away to go, not where. Only branches do this, and it takes a single byte.

The byte counts from the next line. 0 to 127 goes on, and 128 to 255 stands for -128 to -1 and goes
back.

What you see here is the address that comes out, as nobody wants to work that out by hand. The
assembler does the opposite when it builds the program.

Code with only branches works wherever in memory it is put.
