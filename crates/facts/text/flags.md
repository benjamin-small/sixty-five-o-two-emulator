# Flags

Single bits inside the processor that remember something about what it just did, or change how it
works.

Sources: MOS Technology's *MCS6500 Programming Manual*, the reference at pagetable.com, and the
NESdev wiki on the processor in the NES. Everything is in our own words.

## N: the negative flag

```fact
id: flag/n
see: bmi, bpl, idea/negative, flag/z
check: LDA #$80 gives n = 1
check: LDA #$7F gives n = 0
check: with 0200 = 80, a = 00: BIT $0200 gives n = 1
```

A copy of the leftmost bit of the last result, which is 1 for the numbers that can mean less than
zero.

If a program doesn't use negative numbers, it just says that a byte was 128 or more. Many programs
use it to ask about that one bit, as nothing else is needed to test it.

Loading, counting, adding and comparing all set it. After comparing, `C` is the one to ask about
which was larger. N only answers that for numbers that are close together.

`BMI` jumps if it is 1, and `BPL` if it is 0.

## V: the overflow flag

```fact
id: flag/v
see: bvs, bvc, clv, idea/negative
check: with a = 7F, c = 0: ADC #$01 gives a = 80, v = 1
check: with a = 05, c = 0: ADC #$FF gives a = 04, v = 0
check: with 0200 = 40, a = 00: BIT $0200 gives v = 1
```

Says that a sum came out wrong, if its numbers can be less than zero.

With those, a byte goes from -128 to 127. Add 1 to 127, and the byte says -128, which is a mistake.
V is 1 then. For ordinary numbers from 0 to 255, C is the one to look at.

Adding and subtracting set it, and so does `BIT`, which puts bit 6 of a byte here. Most programs
never need it.

`BVS` jumps if it is 1, and `BVC` if it is 0.

## 1: the bit that is always 1

```fact
id: flag/1
see: register/p, flag/b
check: with n = 0, v = 0, d = 0, i = 0, z = 0, c = 0, sp = FF: PHP gives 01FF = 30
```

Not a flag. The byte with the flags has eight bits, and this one isn't used.

Whenever the flags go on the stack, it is 1. Taking them back ignores it.

## B: the break bit

```fact
id: flag/b
see: brk, php, idea/irq, register/p
check: with sp = FF, n = 0, v = 0, d = 0, i = 0, z = 0, c = 0, FFFE = 00, FFFF = 04: BRK gives 01FD = 30, pc = 0400
```

Exists only on the stack. It is 1 if an instruction put the flags there, and 0 if an interrupt did.

`BRK` and an IRQ go to the same address. The routine there can look at this bit in the byte on the
stack to find out which of them it was.

There is no such flag in the processor, so no instruction sets or tests it.

## D: the decimal flag

```fact
id: flag/d
see: idea/decimal, sed, cld, adc
check: with a = 09, d = 1, c = 0: ADC #$01 gives a = 10
check: with a = 09, d = 0, c = 0: ADC #$01 gives a = 0A
```

While it is 1, `ADC` and `SBC` work with decimal digits. On an NES it does nothing.

A byte holds two digits then, and `09` plus `01` is `10`. That is handy for a score.

It stays as it is until something changes it. A program that forgets to clear it gets very odd sums.
So many begin with `CLD`, as nobody promises what D is when the processor starts.

The processor in the NES is almost the same as the one in a C64, but was made without this. D can
still be set and cleared there.

## I: the interrupt flag

```fact
id: flag/i
see: idea/irq, sei, cli, idea/nmi
check: with i = 0: SEI gives i = 1
check: with sp = FF, i = 0, FFFE = 00, FFFF = 04: BRK gives i = 1, pc = 0400
```

While it is 1, the processor ignores IRQs. Think of a sign on the door that says "do not disturb".

Programs set it while they change something that an interrupt would trip over, such as the address
where interrupts go.

It becomes 1 by itself when an interrupt begins, so that a second one doesn't come in the middle of
it. `RTI` brings back what it was.

An NMI comes anyway, and so does a reset.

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

Loading, counting, adding and comparing all give a new answer. Storing doesn't. Comparing is
subtracting and throwing the result away, so two bytes that are the same leave Z at 1.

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

After comparing, C is 1 if the register was at least as large, and 0 if it was smaller. `BCS` jumps
if C is 1, and `BCC` if it is 0.

Shifting moves every bit of a byte along by one, and the one that falls off the end lands here.
