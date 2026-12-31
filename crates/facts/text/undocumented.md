# Undocumented instructions

What the other 105 opcodes do. They have no official names, and these are the ones that most people
use now. The rest are more kinds of `NOP`, and a second `SBC`.

Sources: *No More Secrets*, the NESdev wiki, and the public set of cases that the processor is
tested with. Everything is in our own words.

## LAX: load A and X

```fact
id: lax
see: lda, ldx, sax, idea/undocumented
check: with 0200 = 22: LAX $0200 gives a = 22, x = 22
```

Copies a byte into A and X at the same time. Nobody documented it, but it always works.

It is as quick as `LDA`, and saves the `TAX` after it. That makes it one of the most used of its
kind.

## SAX: store A and X

```fact
id: sax
see: sta, and, lax, idea/undocumented
check: with a = 0F, x = 3C, z = 1: SAX $0200 gives 0200 = 0C, a = 0F, x = 3C, z = 1
```

Stores the bits that are 1 in both A and X. Nobody documented it, but it always works.

A and X keep their values, and no flag changes, although a real `AND` would change some.

With X as a stencil, it stores a part of A without any other step.

## DCP: subtract one, then compare

```fact
id: dcp
see: dec, cmp, idea/undocumented
check: with 0200 = 06, a = 05: DCP $0200 gives 0200 = 05, z = 1, c = 1, a = 05
```

Does `DEC` on a byte in memory, and then `CMP` with it. Nobody documented it, but it always works.

A loop can count down and find out whether it is done, all in one step.

## ISC: add one, then subtract

```fact
id: isc
see: inc, sbc, idea/undocumented
check: with 0200 = 02, a = 05, c = 1: ISC $0200 gives 0200 = 03, a = 02
```

Does `INC` on a byte in memory, and then `SBC` with it. Nobody documented it, but it always works.

Some lists call it ISB or INS.

## SLO: shift left, then OR

```fact
id: slo
see: asl, ora, idea/undocumented
check: with 0200 = 81, a = 10: SLO $0200 gives 0200 = 02, a = 12, c = 1
```

Does `ASL` on a byte in memory, and then `ORA` with it. Nobody documented it, but it always works.

C is the bit that fell out of the shift.

## RLA: rotate left, then AND

```fact
id: rla
see: rol, and, idea/undocumented
check: with 0200 = 81, a = 0F, c = 1: RLA $0200 gives 0200 = 03, a = 03, c = 1
```

Does `ROL` on a byte in memory, and then `AND` with it. Nobody documented it, but it always works.

It can scroll a picture by a dot and cut a piece out of it in one step.

## SRE: shift right, then flip

```fact
id: sre
see: lsr, eor, idea/undocumented
check: with 0200 = 03, a = 01: SRE $0200 gives 0200 = 01, a = 00, c = 1, z = 1
```

Does `LSR` on a byte in memory, and then `EOR` with it. Nobody documented it, but it always works.

C is the bit that fell out of the shift.

## RRA: rotate right, then add

```fact
id: rra
see: ror, adc, idea/undocumented
check: with 0200 = 02, a = 05, c = 0: RRA $0200 gives 0200 = 01, a = 06
check: with 0200 = 03, a = 05, c = 0: RRA $0200 gives 0200 = 01, a = 07
```

Does `ROR` on a byte in memory, and then `ADC` with it. Nobody documented it, but it always works.

The bit that falls out of the first goes into C, and the second adds that too.

## ALR: AND, then shift right

```fact
id: alr
see: and, lsr, idea/undocumented
check: with a = FF: ALR #$03 gives a = 01, c = 1
```

Does `AND` with a byte in the program, and then `LSR A`. Nobody documented it, but it always works.

It takes two bytes where the usual way takes three.

## ANC: AND, with a copy in carry

```fact
id: anc
see: and, flag/c, idea/undocumented
check: with a = FF: ANC #$80 gives a = 80, n = 1, c = 1
check: with a = FF, c = 1: ANC #$7F gives a = 7F, n = 0, c = 0
```

Does `AND` with a byte in the program, and makes C the same as N. Nobody documented it, but it
always works.

So C becomes the leftmost bit of the result.

## ARR: AND, then rotate right

```fact
id: arr
see: and, ror, flag/v, idea/undocumented
check: with a = 80, c = 0, d = 0: ARR #$80 gives a = 40, c = 1, v = 1
```

Does `AND` with a byte in the program, and then `ROR A`, but with odd flags. It always works, though
nobody documented it.

C becomes bit 6 of the result, and not the bit that fell out. V says whether bits 5 and 6 are
different.

With D at 1 it does something stranger still, as a part of the chip that adds is involved.

## SBX: subtract from A and X

```fact
id: sbx
see: cmp, and, dex, idea/undocumented
check: with a = 0F, x = 3C, c = 0: SBX #$02 gives x = 0A, c = 1
```

Keeps the bits that are 1 in both A and X, subtracts a byte, and puts the result in X. It always
works.

Unlike `SBC`, it pays no attention to C or D beforehand. It sets C as `CMP` does.

If A is FF, it takes any number away from X at once, where `DEX` only takes one.

## LAS: AND with the stack pointer

```fact
id: las
see: register/sp, tsx, idea/undocumented
check: with sp = F0, y = 00, 0200 = 3C: LAS $0200,Y gives a = 30, x = 30, sp = 30
```

Keeps the bits that are 1 in both a byte and SP, and puts them in A, X and SP.

Hardly any program has a use for that, as it moves the stack to somewhere else.

## TAS: put A and X in the stack pointer

```fact
id: tas
see: txs, sha, idea/undocumented
check: with a = FF, x = F3, y = 00: TAS $0200,Y gives sp = F3, 0200 = 03
```

Puts the bits that are 1 in both A and X in SP, and stores something odd as well. Nobody can rely on
it.

What it stores are the bits of SP that are also 1 in the first half of the address, plus one.

If Y leads into the next page, that byte can end up in the wrong one.

## SHA: store A, X and part of the address

```fact
id: sha
see: sax, shx, idea/undocumented
check: with a = FF, x = FF, y = 00: SHA $0200,Y gives 0200 = 03
```

Stores the bits that are 1 in A, in X, and in the first half of the address plus one. Nobody can
rely on it.

The last part is an accident. The processor is still working out the address at that moment, and the
two get mixed up on the same wires.

If Y leads into the next page, the byte can end up in the wrong one.

## SHX: store X and part of the address

```fact
id: shx
see: stx, sha, idea/undocumented
check: with x = FF, y = 00: SHX $0200,Y gives 0200 = 03
```

Stores the bits that are 1 in both X and the first half of the address plus one. Nobody can rely on
it.

It would have been an `STX` that adds Y to a whole address, but the address gets in the way.

If Y leads into the next page, the byte can end up in the wrong one.

## SHY: store Y and part of the address

```fact
id: shy
see: sty, sha, idea/undocumented
check: with y = FF, x = 00: SHY $0200,X gives 0200 = 03
```

Stores the bits that are 1 in both Y and the first half of the address plus one. Nobody can rely on
it.

It would have been an `STY` that adds X to a whole address, but the address gets in the way.

If X leads into the next page, the byte can end up in the wrong one.

## ANE: AND with X, more or less

```fact
id: ane
see: txa, and, idea/undocumented
check: with a = FF, x = 0F: ANE #$3C gives a = 0C
```

Puts the bits that are 1 in both X and a byte in A, but some bits of A get mixed in. Nobody can rely
on it.

Which ones depends on the chip, and even on how warm it is. If A is FF first, or the byte is 00, the
result is always the same.

This emulator does what one real chip did.

## LXA: load A and X, more or less

```fact
id: lxa
see: lax, ane, idea/undocumented
check: with a = FF: LXA #$22 gives a = 22, x = 22
```

Puts a byte in A and X, but only the bits that A lets through. Nobody can rely on it.

Which ones those are depends on the chip, and even on how warm it is. If A is FF first, or the byte
is 00, the result is always the same.

This emulator does what one real chip did.

## JAM: lock up

```fact
id: jam
see: idea/reset, idea/undocumented
```

Stops the processor for good. Only a reset gets it going again.

It isn't on purpose. The processor waits for something inside that never happens, and doesn't even
hear interrupts.

A program that ends up here has almost surely lost its way, and is reading a picture or a table as
if it were code. In the debugger you can also give PC another address, and carry on from there.
