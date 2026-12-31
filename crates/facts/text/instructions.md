# Instructions

The 56 that MOS Technology documented, by what they are for.

Sources: MOS Technology's *MCS6500 Programming Manual*, the reference at pagetable.com, masswerk's
instruction set, and the public set of cases that the processor is tested with. Everything is in our
own words.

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

With a `#`, the byte is in the program itself: `LDA #$05` puts 5 in A. Without one, the number is an
address, and the byte is whatever is there. It stays there too, as loading only copies.

Loading also sets Z if the byte is 0. So a program can load the number of lives and ask at once
whether there are any left.

## LDX: load X

```fact
id: ldx
see: stx, register/x, lda, inx
check: LDX #$00 gives x = 00, z = 1
check: with y = 02, 0012 = 22: LDX $10,Y gives x = 22
```

Copies a byte into X, which is mostly used for counting and for lists.

It works like `LDA`. A loop often begins with it: `LDX #$08` for something that has to happen eight
times.

It can add Y to an address, but not X itself.

## LDY: load Y

```fact
id: ldy
see: sty, register/y, lda, iny
check: LDY #$80 gives y = 80, n = 1
check: with x = 02, 0012 = 22: LDY $10,X gives y = 22
```

Copies a byte into Y, which counts like X and goes with pointers.

It works like `LDA`. `LDY #$00` often stands before a loop that reads through a pointer, to begin
with the first byte.

It can add X to an address, but not Y itself.

## STA: store A

```fact
id: sta
see: lda, c64/d011, nes/bank
check: with a = 22: STA $0200 gives 0200 = 22, a = 22
check: with a = 00, z = 0: STA $0200 gives z = 0
```

Copies A into memory.

A keeps its value, so a program can store the same byte in several places in a row. No flag changes
either.

What is at an address isn't always memory. On a C64, storing at D011 can switch the screen off, as
the video chip is listening there. In an NES cartridge, storing in what looks like ROM can switch to
another bank.

## STX: store X

```fact
id: stx
see: ldx, sta
check: with x = 22, z = 1: STX $0200 gives 0200 = 22, x = 22, z = 1
```

Copies X into memory.

X keeps its value, and no flag changes. That makes it a way to put X somewhere safe while a routine
uses it for something else.

There are fewer ways to say where than with `STA`. None of them can add anything to a two-byte
address.

## STY: store Y

```fact
id: sty
see: ldy, sta
check: with y = 22, z = 1: STY $0200 gives 0200 = 22, y = 22, z = 1
```

Copies Y into memory.

Y keeps its value, and no flag changes.

There are fewer ways to say where than with `STA`. None of them can add anything to a two-byte
address.

## TAX: copy A to X

```fact
id: tax
see: txa, tay, register/x
check: with a = 80: TAX gives x = 80, a = 80, n = 1
```

Copies A into X. The T is for "transfer".

A keeps its value. Programs use this when they have worked out which item of a list they want, as
only X or Y can be added to an address.

It sets N and Z, just as a load does.

## TAY: copy A to Y

```fact
id: tay
see: tya, tax, register/y
check: with a = 00: TAY gives y = 00, z = 1
```

Copies A into Y. The T is for "transfer".

A keeps its value. It sets N and Z, just as a load does.

## TXA: copy X to A

```fact
id: txa
see: tax, pha, register/a
check: with x = 05, a = 00: TXA gives a = 05, x = 05
```

Copies X into A, to do sums with it or to put it on the stack.

The stack takes only A and the flags. So a routine that wants to keep X does `TXA` and then `PHA`.

It sets N and Z, just as a load does.

## TYA: copy Y to A

```fact
id: tya
see: tay, pha, register/a
check: with y = 05, a = 00: TYA gives a = 05, y = 05
```

Copies Y into A, to do sums with it or to put it on the stack.

There is no way from X to Y directly. Programs go through A, or through memory if A is in use.

It sets N and Z, just as a load does.

## TSX: copy SP to X

```fact
id: tsx
see: txs, register/sp, memory/stack
check: with sp = F6: TSX gives x = F6, n = 1
```

Copies the stack pointer into X, which is the only way to read it.

With that, a program can look at what is on the stack without taking it off. After `TSX`, `LDA
$0101,X` reads the last byte that was put there.

It sets N and Z, just as a load does.

## TXS: copy X to SP

```fact
id: txs
see: tsx, register/sp, memory/stack
check: with x = FF, z = 1, n = 0: TXS gives sp = FF, z = 1, n = 0
```

Copies X into the stack pointer, which is the only way to set it.

Nearly every program does this once at its start: `LDX #$FF` and `TXS` make the stack empty.

It is the one copy between registers that changes no flags.

## INX: add one to X

```fact
id: inx
see: dex, iny, register/x
check: with x = FF, c = 0: INX gives x = 00, z = 1, c = 0
```

Counts X up by one.

After 255 it starts again at 0, and Z says so. A loop can count up from 0 until that happens, and
has then run 256 times.

C stays as it was. A program can count in the middle of a longer sum without breaking it.

## INY: add one to Y

```fact
id: iny
see: dey, inx, register/y
check: with y = 07, c = 1: INY gives y = 08, z = 0, c = 1
```

Counts Y up by one.

After 255 it starts again at 0, and Z says so. C stays as it was.

It often stands in a loop that reads through a pointer, to go on to the next byte.

## INC: add one to a byte in memory

```fact
id: inc
see: dec, inx, adc
check: with 0200 = FF, c = 0: INC $0200 gives 0200 = 00, z = 1, c = 0
check: with 0200 = 09, d = 1: INC $0200 gives 0200 = 0A
```

Counts a byte in memory up by one, without A, X or Y.

After 255 it starts again at 0. For a number in two bytes, a program counts the first up, and the
second only if the first is now 0.

It reads the byte and stores it twice: once as it was, and once with one more. In memory you never
notice, but a chip that listens at that address hears both.

There is none for A itself. Programs use `CLC` and `ADC #$01`.

## DEX: subtract one from X

```fact
id: dex
see: inx, dey, register/x, bne
check: with x = 01: DEX gives x = 00, z = 1
check: with x = 00: DEX gives x = FF, n = 1
```

Counts X down by one.

Counting down is often better than counting up, as Z says when X gets to 0. `DEX` and `BNE` are all
that a loop needs at its end, and nothing has to be compared.

Below 0 comes 255. C stays as it was.

## DEY: subtract one from Y

```fact
id: dey
see: iny, dex, register/y, bpl
check: with y = 01: DEY gives y = 00, z = 1
check: with y = 00: DEY gives y = FF, n = 1
```

Counts Y down by one.

With `BPL` after it, a loop also handles the item at 0, and stops once Y goes to 255. That doesn't
work for long lists, as N is also 1 for everything from 128 on.

C stays as it was.

## DEC: subtract one from a byte in memory

```fact
id: dec
see: inc, dex, sbc
check: with 0200 = 01: DEC $0200 gives 0200 = 00, z = 1
check: with 0200 = 00: DEC $0200 gives 0200 = FF, n = 1
```

Counts a byte in memory down by one, without A, X or Y.

It suits counters that outlive a single loop, such as lives, or the time until something happens.

Below 0 comes 255. It reads the byte and stores it twice, first as it was, just like `INC`.

## ADC: add with carry

```fact
id: adc
see: sbc, clc, flag/c, flag/v
check: with a = 05, c = 0: ADC #$03 gives a = 08, c = 0
check: with a = 05, c = 1: ADC #$03 gives a = 09
check: with a = FF, c = 0: ADC #$01 gives a = 00, c = 1, z = 1
```

Adds a byte to A, and one more if C is 1.

There is no way to add without C, so a program that doesn't want it does `CLC` first.

The reason is that a byte is small. To add numbers of two bytes, a program adds the first ones, and
if the sum doesn't fit, C is 1. Adding the second ones then takes that along, just as you carry a
one when adding on paper.

While D is 1, it adds decimal digits. The NES doesn't have that.

## SBC: subtract with carry

```fact
id: sbc
see: adc, sec, flag/c, cmp
check: with a = 05, c = 1: SBC #$03 gives a = 02, c = 1
check: with a = 05, c = 0: SBC #$03 gives a = 01
check: with a = 03, c = 1: SBC #$05 gives a = FE, c = 0
```

Subtracts a byte from A, and one more if C is 0.

C works backwards here: 0 means that something had to be borrowed. So a program does `SEC` first,
and not `CLC`.

If the byte was larger than A, the result starts again from 255 downwards, and C is 0. The next
`SBC` then takes one more away, for numbers of several bytes.

While D is 1, it subtracts decimal digits. The NES doesn't have that.

## CMP: compare with A

```fact
id: cmp
see: beq, bcs, bcc, flag/c
check: with a = 05: CMP #$05 gives z = 1, c = 1, a = 05
check: with a = 04: CMP #$05 gives z = 0, c = 0
check: with a = 06: CMP #$05 gives z = 0, c = 1
```

Compares A with a byte. It only sets the flags, for a branch to look at.

It subtracts, and throws the result away. If both are the same, Z is 1. If A is at least as large, C
is 1.

So `BEQ` after it means "if they are the same", `BCC` means "if A is smaller", and `BCS` means "if A
is as large or larger".

It pays no attention to C beforehand, and none to D.

## CPX: compare with X

```fact
id: cpx
see: cmp, inx, register/x
check: with x = 08: CPX #$08 gives z = 1, c = 1
check: with x = 07: CPX #$08 gives z = 0, c = 0
```

Compares X with a byte. It only sets the flags, for a branch to look at.

It works like `CMP`. A loop that counts up often ends with `INX`, `CPX #$08` and `BNE`: carry on
until X is 8.

## CPY: compare with Y

```fact
id: cpy
see: cmp, iny, register/y
check: with y = 08: CPY #$08 gives z = 1, c = 1
check: with y = 09: CPY #$08 gives z = 0, c = 1
```

Compares Y with a byte. It only sets the flags, for a branch to look at.

It works like `CMP`. A loop that counts up often ends with `INY`, `CPY #$08` and `BNE`: carry on
until Y is 8.

## AND: keep some bits

```fact
id: and
see: ora, eor, bit, idea/bit
check: with a = 2C: AND #$0F gives a = 0C
check: with a = 2C: AND #$80 gives a = 00, z = 1
```

Keeps the bits of A that are also 1 in another byte, and makes the rest 0.

`AND #$0F` leaves only the right half of A. The other byte works like a stencil: where it has a
hole, A shows through.

It is how a program looks at one bit out of eight. If that bit is 0, nothing is left, and Z says so.

## ORA: switch some bits on

```fact
id: ora
see: and, eor, idea/bit
check: with a = 20: ORA #$0C gives a = 2C
check: with a = 01: ORA #$01 gives a = 01
```

Makes the bits of A 1 where another byte has a 1, and leaves the rest.

It is how a program switches one thing on without touching the other seven, in a byte where each bit
is a switch.

Its name is "or A": a bit of the result is 1 if it was in one, or the other, or both.

## EOR: flip some bits

```fact
id: eor
see: and, ora, idea/bit
check: with a = FF: EOR #$0F gives a = F0
check: with a = F0: EOR #$0F gives a = FF
check: with a = 2C: EOR #$2C gives a = 00, z = 1
```

Flips the bits of A where another byte has a 1, and leaves the rest.

Doing it twice brings back what was there. Games have used that to draw something and wipe it off
again.

`EOR #$FF` flips all eight. With one added, that turns a number into its negative.

The name is "exclusive or": a bit of the result is 1 if it was in one or the other, but not both.

## BIT: look at some bits

```fact
id: bit
see: and, flag/v, flag/n, bmi
check: with a = 01, 0200 = C0: BIT $0200 gives n = 1, v = 1, z = 1, a = 01
check: with a = 40, 0200 = 40: BIT $0200 gives n = 0, v = 1, z = 0, a = 40
```

Looks at a byte in memory and sets the flags. A stays as it is.

N becomes a copy of bit 7 and V of bit 6, whatever is in A. Chips tend to put their most important
news in those two bits, so `BIT` and a branch can wait for something without needing a register.

Z says whether A and the byte have any 1 in the same place, as `AND` would.

## ASL: shift left

```fact
id: asl
see: lsr, rol, flag/c
check: with a = 05: ASL A gives a = 0A, c = 0
check: with a = 81: ASL A gives a = 02, c = 1
```

Moves every bit one place to the left, which doubles the number.

A 0 comes in on the right, and the bit that falls out on the left goes into C.

This processor can't multiply, so programs do it from doublings. For ten times something, they add
twice it and eight times it.

It works on A, or straight on a byte in memory.

## LSR: shift right

```fact
id: lsr
see: asl, ror, flag/c
check: with a = 0A: LSR A gives a = 05, c = 0
check: with a = 05: LSR A gives a = 02, c = 1
```

Moves every bit one place to the right, which halves the number.

A 0 comes in on the left, and the bit that falls out on the right goes into C. That is what was left
over from halving.

Four of them move the left half of a byte to the right, which is how a program takes a byte apart
into two hexadecimal digits.

## ROL: rotate left

```fact
id: rol
see: asl, ror, flag/c
check: with a = 80, c = 1: ROL A gives a = 01, c = 1
check: with a = 01, c = 0: ROL A gives a = 02, c = 0
```

Moves every bit one place to the left, with C coming in on the right.

The bit that falls out on the left becomes the new C. So the bits go around in a circle of nine.

To double a number of two bytes, a program uses `ASL` on the first and `ROL` on the second. The bit
that falls out of one comes into the other. It also turns bits that arrive one at a time in C, as
from an NES controller, into a byte.

## ROR: rotate right

```fact
id: ror
see: lsr, rol, flag/c
check: with a = 01, c = 1: ROR A gives a = 80, c = 1, n = 1
check: with a = 02, c = 0: ROR A gives a = 01, c = 0
```

Moves every bit one place to the right, with C coming in on the left.

The bit that falls out on the right becomes the new C.

To halve a number of two bytes, a program uses `LSR` on the second and `ROR` on the first. The bit
that falls out of one comes into the other.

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

A branch can't go far: at most 127 bytes on from the next line, or 128 back. To get further,
programs use the opposite branch to skip over a `JMP`, which can go anywhere.

## BNE: branch if not equal

```fact
id: bne
see: beq, flag/z, dex
check: with z = 0: BNE $0310 gives pc = 0310
check: with z = 1: BNE $0310 gives pc = 0302
```

Jumps if Z is 0. If it is 1, the program carries on with the next line.

It is at the end of most loops. After `DEX`, it means "again, unless X is 0 now".

After comparing, it means "if they aren't the same".

Like every branch, it can't go far: at most 127 bytes on from the next line, or 128 back.

## BCS: branch if carry is set

```fact
id: bcs
see: bcc, flag/c, cmp
check: with c = 1: BCS $0310 gives pc = 0310
check: with c = 0: BCS $0310 gives pc = 0302
```

Jumps if C is 1. If it is 0, the program carries on with the next line.

After comparing, that means "if it was at least as large". After adding, it means "if the sum didn't
fit in a byte".

After a shift, C is the bit that fell out, so a program can go through a byte one bit at a time.

## BCC: branch if carry is clear

```fact
id: bcc
see: bcs, flag/c, cmp
check: with c = 0: BCC $0310 gives pc = 0310
check: with c = 1: BCC $0310 gives pc = 0302
```

Jumps if C is 0. If it is 1, the program carries on with the next line.

After comparing, that means "if it was smaller". After adding, it means "if the sum fit in a byte",
and programs use it to skip counting up the next byte.

## BMI: branch if minus

```fact
id: bmi
see: bpl, flag/n, bit
check: with n = 1: BMI $0310 gives pc = 0310
check: with n = 0: BMI $0310 gives pc = 0302
```

Jumps if N is 1. If it is 0, the program carries on with the next line.

N is the leftmost bit of the last result, so this also means "if it was 128 or more". Programs often
use it to test just that bit.

## BPL: branch if plus

```fact
id: bpl
see: bmi, flag/n, bit
check: with n = 0: BPL $0310 gives pc = 0310
check: with n = 1: BPL $0310 gives pc = 0302
```

Jumps if N is 0. If it is 1, the program carries on with the next line.

That counts 0 as well, so after `DEX` it means "again, until X goes below 0".

On an NES, `BIT $2002` and `BPL` back to it wait until a picture is finished, as the video chip
shows that in the leftmost bit.

## BVS: branch if overflow is set

```fact
id: bvs
see: bvc, flag/v, bit
check: with v = 1: BVS $0310 gives pc = 0310
check: with v = 0: BVS $0310 gives pc = 0302
```

Jumps if V is 1. If it is 0, the program carries on with the next line.

Few programs do sums where that matters. It is more often used after `BIT`, which puts bit 6 of a
byte in V.

## BVC: branch if overflow is clear

```fact
id: bvc
see: bvs, flag/v, clv
check: with v = 0: BVC $0310 gives pc = 0310
check: with v = 1: BVC $0310 gives pc = 0302
```

Jumps if V is 0. If it is 1, the program carries on with the next line.

As few things change V, a program that knows it is 0 can use this as a jump that is a byte shorter
than `JMP`.

## JMP: jump

```fact
id: jmp
see: jsr, mode/indirect, register/pc
check: JMP $1234 gives pc = 1234
check: with 10FF = 34, 1100 = 12, 1000 = 56: JMP ($10FF) gives pc = 5634
```

Carries on somewhere else, whatever the flags say.

Unlike a branch, it can go anywhere. Unlike `JSR`, it leaves no note of where it came from.

With brackets, as in `JMP ($0314)`, it goes to the address that is kept at 0314. A program can
change that, and so decide later where it leads.

That form has a mistake in the chip. If the first of the two bytes is the last in its page, the
second is read from the start of the same page, and not from the next one.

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

The note is an address, in two bytes. It is that of the last byte of the `JSR`, and `RTS` adds one.
So the number you find on the stack is one less than where the program goes back to.

## RTS: return from a routine

```fact
id: rts
see: jsr, memory/stack, idea/routine
guide: debugging.md#who-called-it
check: with sp = FD, 01FE = 02, 01FF = 03: RTS gives pc = 0303, sp = FF
```

Ends a routine, and goes back to just after the `JSR` that called it.

It takes two bytes off the stack and adds one, as `JSR` left the address of its own last byte.

It takes whatever is on top. A routine that puts something on the stack and forgets to take it off
ends up in some odd place. Some programs do it on purpose: they put an address there, and "return"
to a place that they never came from.

## PHA: put A on the stack

```fact
id: pha
see: pla, memory/stack, register/sp
check: with sp = FF, a = 22: PHA gives 01FF = 22, sp = FE, a = 22
```

Puts a copy of A on the stack, to have it back later. The name is for "push A".

`PLA` takes it off again. What was put there last comes off first, so a routine that puts three
things there takes them back in the opposite order.

A keeps its value, and no flag changes.

## PLA: take A off the stack

```fact
id: pla
see: pha, memory/stack, register/sp
check: with sp = FE, 01FF = 00: PLA gives a = 00, sp = FF, z = 1
```

Takes the last byte off the stack, and puts it in A. The name is for "pull A".

It sets N and Z, just as a load does.

Two of them in a routine throw away the note that `JSR` left. The next `RTS` then goes back one call
further.

## PHP: put the flags on the stack

```fact
id: php
see: plp, register/p, memory/stack
check: with sp = FF, n = 0, v = 0, d = 0, i = 0, z = 0, c = 1: PHP gives 01FF = 31, sp = FE
```

Puts all the flags on the stack in one byte, to have them back later. The name is for "push P".

Routines use it with `SEI`: they save the flags, turn interrupts off, do something that mustn't be
disturbed, and bring back whatever it was before with `PLP`.

## PLP: take the flags off the stack

```fact
id: plp
see: php, register/p, memory/stack
check: with sp = FE, 01FF = 03, n = 1: PLP gives z = 1, c = 1, n = 0, sp = FF
```

Takes a byte off the stack, and sets all the flags from it. The name is for "pull P".

It is the only instruction, apart from `RTI`, that can change every one of them at once.

## CLC: clear carry

```fact
id: clc
see: sec, adc, flag/c
check: with c = 1: CLC gives c = 0
```

Makes C 0. Programs do this before adding.

`ADC` always adds C in. Without this, a sum is sometimes one too large, depending on whatever
happened before.

## SEC: set carry

```fact
id: sec
see: clc, sbc, flag/c
check: with c = 0: SEC gives c = 1
```

Makes C 1. Programs do this before subtracting.

`SBC` takes one more away if C is 0. Without this, a result is sometimes one too small.

## CLI: allow interrupts

```fact
id: cli
see: sei, flag/i, idea/irq
check: with i = 1: CLI gives i = 0
```

Makes I 0, so that the processor listens to IRQs again. The name is for "clear I".

If one is already waiting, it comes right after the next instruction.

## SEI: refuse interrupts

```fact
id: sei
see: cli, flag/i, idea/irq
check: with i = 0: SEI gives i = 1
```

Makes I 1, so that the processor ignores IRQs. The name is for "set I".

Most programs begin with it, so that nothing disturbs them while they set things up. An IRQ that
comes in the meantime isn't lost, if the chip keeps asking.

An NMI comes anyway.

## CLD: use ordinary numbers

```fact
id: cld
see: sed, flag/d, idea/decimal
check: with d = 1: CLD gives d = 0
```

Makes D 0, so that `ADC` and `SBC` work with ordinary numbers. The name is for "clear D".

Nobody promises what D is when the processor starts, so many programs do this first. Most NES games
do too, although it makes no difference there.

## SED: use decimal numbers

```fact
id: sed
see: cld, flag/d, idea/decimal
check: with d = 0: SED gives d = 1
```

Makes D 1, so that `ADC` and `SBC` work with decimal digits. The name is for "set D".

It is good for a score. Programs clear D again right after, as anything else that adds would go
wrong.

On an NES, sums stay as they are.

## CLV: clear overflow

```fact
id: clv
see: flag/v, bvc
check: with v = 1: CLV gives v = 0
```

Makes V 0.

There is no instruction for the opposite. `CLV` and `BVC` together make a jump that works wherever
in memory the program is, as a branch says how far to go, and not where.

## BRK: break

```fact
id: brk
see: flag/b, rti, idea/irq
check: with sp = FF, FFFE = 00, FFFF = 04: BRK gives pc = 0400, sp = FC, i = 1
check: with sp = FF, FFFE = 00, FFFF = 04: BRK gives 01FF = 03, 01FE = 02
```

Makes an interrupt by itself, and goes to the address that is kept at FFFE.

It is the byte 00. Empty memory is full of those, so a program that has lost its way often ends up
in one. Early debuggers put one wherever a program should stop.

It leaves the way back and the flags on the stack, like an IRQ. The address there is that of the
byte after next, so there is room for one byte that the routine can look at.

## RTI: return from an interrupt

```fact
id: rti
see: idea/irq, brk, rts
check: with sp = FC, 01FD = 01, 01FE = 34, 01FF = 12: RTI gives pc = 1234, c = 1, sp = FF
```

Ends an interrupt's routine: takes the flags and the way back off the stack, and goes there.

The program that was interrupted carries on as if nothing had happened. A, X and Y are the routine's
own business, so it has to save them first and bring them back.

Unlike `RTS`, it goes exactly to the address on the stack, without adding one.

## NOP: do nothing

```fact
id: nop
see: idea/cycle, idea/undocumented
check: with a = 05, z = 0, c = 1: NOP gives a = 05, z = 0, c = 1, pc = 0301
```

Takes two cycles, and changes nothing but where the program is.

That is useful to wait for a very short time, when something has to happen on exactly the right
cycle.

People who change finished programs use it to blank out instructions. A famous kind of cheat does
just that to the one which takes a life away.

There are 27 more that nobody documented. Some are longer and read a byte, which they ignore.
