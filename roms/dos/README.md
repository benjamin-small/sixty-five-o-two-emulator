# COUNT

A DOS program that says how many lines, words and bytes a file has.

```
$ emu6502 run crates/roms/dos/COUNT.EXE --folder roms/dos -- count.asm
195 lines, 892 words, 5981 bytes
```

It is an ordinary DOS program, [`COUNT.EXE`](../../crates/roms/dos/COUNT.EXE), so it also runs in
DOSBox. It is here to be read: [`count.asm`](count.asm) is about 200 lines of assembly, and does what
nearly every DOS program does.

## What to look for

| Where | What it shows |
|---|---|
| `start` | Two segments at once: DOS's notes in one, and the program's own data in the other |
| `copy_name` | Where a program finds what was typed after its name |
| `next` | Asking DOS to open a file and read it, a piece at a time |
| `count_buffer` | Counting past 65,535 with 16-bit registers |
| `print_number` | Turning a number into digits |

**Segments.** A 16-bit register can only count to 65,535, but a PC has more memory than that.
So an address has two parts, as in `0752:0010`. The first is a segment, which says where to
count from, in steps of 16 bytes. `DS` holds one for data, and `ES` another. When the program
starts, `DS` leads to DOS's notes and not to the program's own data. Setting it is the first
thing that most DOS programs do.

**Asking DOS.** `INT 21h` is like calling a routine, but one that belongs to DOS. `AH` says what
to do: `3Dh` opens a file, and `3Fh` reads from it. If DOS can't, it sets the carry flag, so
`JC` comes right after.

**Carrying.** `ADD` sets the carry flag when a sum doesn't fit in 16 bits. `ADC` adds that to the
next 16. `INC` would be shorter, but it leaves the carry flag alone, so the program couldn't tell.

**Digits.** Dividing by ten leaves the last digit first. So `print_number` puts each on the
stack, and then takes them off in the other order.

## Watch it

```
$ emu6502 trace crates/roms/dos/COUNT.EXE --requests --folder roms/dos -- count.asm
```

That lists what it asks of DOS. In `emu6502 debug`, `break dos 3d` stops just before it opens the
file. [Programs for DOS](../../docs/dos.md) has more.

## Build it

```sh
./scripts/build-dos.sh
```

Microsoft's assembler and linker do the work. They are DOS programs from 1988, and run in our
own emulator.
