# Crossing

DOS programs had 16 bits and 1 MB, long after processors could do more. This one shows how games got out: it crosses from
*real mode* to *protected mode*, does something there that DOS can't, and comes back.

```
$ emu6502 run crates/roms/crossing/CROSSING.COM
1. Real mode. There are 15360 KB above 1 MB, out of reach.
2. Protected mode. Something was written at 200000, and is still here
3. The timer ticked 3 times, and a 32-bit routine counted.
4. Real mode again, where DOS is at home.
```

It is an ordinary DOS program of 930 bytes for a 386, and it prints the same in DOSBox.

## The two modes

| | Real mode | Protected mode |
|---|---|---|
| Since | 1978 | 1985, as 32-bit code |
| Memory in reach | 1 MB | 4 GB |
| Largest segment | 64 KB | 4 GB |
| A segment register holds | where the segment starts, divided by 16 | the place of an entry in a table, which says where it starts |
| Interrupts go through | 256 addresses at 0 | another table, wherever the program has it |
| DOS and the BIOS | work | don't |

The last row is the hard part. A game wants the left column for DOS and the right one for everything else. So it has a helper that
goes back to real mode for each request, and returns with the answer. That is a **DOS extender**. Many games brought DOS/4GW, and some
printed its name when they started. Crossing has a tiny one of its own, in about 30 lines.

## Reading the source

It is all in [`crossing.s`](crossing.s), about 250 lines from top to bottom. This order works well:

| Routine | What to look for |
|---|---|
| `start` | The four steps that it prints |
| `table` | Each segment in eight bytes. Three of them are the same memory, for different uses |
| `to_protected` | One bit of CR0 is the switch. The jump after it is what makes the code 32-bit |
| `to_real` | The same backwards, with a stop in a 16-bit segment |
| `ask_dos` | What `INT 21h` leads to in protected mode: the extender |
| `do_in_real_mode` | There, do it, and back. Its callers write the number of the interrupt into the code |
| `timer` | An interrupt can come at any time, so this needs a routine in each mode |

The same bytes are different instructions in the two modes. `B8 10 00` is a whole `MOV AX,0010` in 16-bit code. In 32-bit
code it lacks two bytes, and `66` in front makes it a 16-bit one. So a debugger has to know which mode each address belongs to.

## Crossing with the debugger

```sh
emu6502 debug crates/roms/crossing/CROSSING.COM
```

Go to where the switch is, and ask what it will do:

```
> until 0193
| 1. Real mode. There are 15360 KB above 1 MB, out of reach.
AX=0001 BX=000A CX=00FF DX=03B4 SP=FFF8 BP=091C SI=0100 DI=03CC
DS=0742 ES=0742 SS=0742 CS=0742 IP=0193 ---------
0742:0193  0F 22 C0             MOV CR0,EAX
> next
MOV CR0,EAX runs.
CR0        00000000 to 00000001
```

That is protected mode already, but still in 16-bit code. The next jump changes that. It reads the eight bytes of a
table entry, and marks it as used:

```
> next
JMP FAR 0008:019B runs.
0742:0260  read FF
0742:0261  read FF
0742:0262  read 20
0742:0263  read 74
0742:0264  read 00
0742:0265  read 9A
0742:0266  read 40
0742:0267  read 00
0742:0265  written 9B
CS         0742 to 0008
EIP        to 0000019B
```

`20 74 00` in there is `007420`, where the program is in memory: 16 times `0742`. From here on, `0008:` means the same
place. Further on, the program asks DOS for something. Stepping over that passes through both modes and back:

```
> over
| 2. Protected mode. Something was written at 200000, and is still here
EAX=65720924 BX=000A CX=00FF DX=03F1 SP=FFFC BP=091C SI=0100 DI=03CC
DS=0010 ES=0010 SS=0010 CS=0008 FS=0018 EIP=00000153 -----Z-P- protected
0008:00000153  FB                   STI
```

Or stop where DOS gets the next request. That is in real mode, and the debugger also shows which instruction in 32-bit
code it is for:

```
> continue
Breakpoint: the program asks for DOS 09. This is for 32-bit code:
0008:00000172  CD 21                INT 21
EAX=65720933 BX=000A CX=00FF DX=0439 SP=FFEC BP=091C SI=0100 DI=03CC
DS=0742 ES=0742 SS=0742 CS=0742 FS=0028 IP=020A -----Z-P-
0742:020A  CD 21                INT 21  ; DOS 09, print text: "3. The timer ticked 3 times, and a 32-bi"...
> calls
0008:000001E9  E8 14 00 00 00       CALL 00000202
0008:00000172  CD 21                INT 21
```

`back` crosses too, in the other direction. The [whole session](../../crates/cli/tests/debug-session-crossing.txt) has more.

## Changing it

`./scripts/build-dos.sh` builds it. Microsoft's assembler, which builds our other DOS programs, is from before the 386's
instructions. So this needs [Clang](https://clang.llvm.org), which Macs have with Apple's developer tools. No linker is needed: a `.COM` file is the
program and nothing else.
