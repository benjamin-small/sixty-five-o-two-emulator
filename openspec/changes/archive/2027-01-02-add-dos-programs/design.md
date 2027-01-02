# Design

## Context

`crates/machine` is made for a 6502. `Machine::cpu` returns our 6502, addresses are 16 bits, and the
activity counts and the map of code have one entry for each of 65,536 addresses. The debugger follows
single clock cycles. Going back keeps 120 whole copies of the machine, and looking ahead makes one more
each time.

A PC has millions of addresses and a processor that shares nothing with the 6502.

## What was tried first

A throwaway 386 ran 187 million instructions of game-like code: drawing a map and 200 sprites at 640
by 480, moving 400 units, finding paths, and unpacking data. Apple's C compiler made that code for a 386.
Every version below gave the same answer as the same C code run directly on the Mac.

Millions of instructions per second, on an M5 Max that was busy with other work:

| | Chromium | Firefox | Safari's engine |
|---|---|---|---|
| Decoding and running in one step | 187 | 137 | 182 |
| **One table, decoded each time** | 89 | 72 | 122 |
| **The same, remembering decoded instructions** | 118 | 101 | 159 |

All three check for breakpoints and note which code ran. DOSBox's wiki suggests 20,000 cycles for
Warcraft II, which is about 20 million instructions a second. So the readable way has room to spare
here, and the third row is there if part 4 needs it.

**What that doesn't show.** It had no screen, sound or protected mode, which all cost time. It was one
made-up load, on a fast computer. A slow laptop may well not keep up with Warcraft II.

Copies of 8 MB of memory were tried too:

| | One copy | 37 copies |
|---|---|---|
| All of it, as now | 121 µs | 296 MB |
| **Pages that copies share until one is written** | 11 µs | 32 MB |

No real `.EXE` has been tried yet, as that means downloading some. It is the first task.

## Decisions

### Two new crates, beside the 6502's

```
              crates/cli
       |                     |
crates/c64  crates/nes   crates/pc     memory, BIOS, DOS, files, debugger
       |                     |
crates/machine               |
       |                     |
crates/cpu               crates/x86    386 and disassembler, knows only a Bus
```

They are `emu6502-x86` and `emu6502-pc`, like their neighbors.

**The PC has a debugger of its own**, with the same words: `Breakpoint`, `When`, `Pause`, `Goal`, `Call`. Making
the existing one work for any processor was considered. It would change nearly every public type of
version 0.3, and most of its code is about things a PC doesn't have, such as single cycles, held-up
reads and banks. What must be the same is what people see. So the rules it follows are in a spec, and tests
run matching programs on both.

Part 2 needs the page to show either. It talks to JavaScript objects, where an address is just a
number, so that is the place to make them alike.

*Considered: v86*, an open source PC in WebAssembly. It would run games sooner. But it turns programs
into WebAssembly to be fast, and its insides aren't open in the way our rules ask for.

### A 386 from the start

16-bit programs run on a 386 as they are, and part 3 needs one. The processor's tests are for that chip.
So there is one processor, and no switch for older ones.

Each segment register holds its base and limit from the start, as the real chip's do. In 16-bit mode they
follow from the register's value. Part 3 then only changes where they come from.

One table says what each opcode is. Decoding makes an `Instruction`, and both the processor and the
disassembler use that. All registers and flags are public. Flags are worked out when someone looks,
which is much faster, through `flags()` and `set_flags()`.

### A tick is an instruction

An instruction with `REP` can copy a megabyte, and an interrupt may come in the middle. So each round is
a tick, and the instruction pointer stays on it until it is done, as on the real chip. A step in the
debugger runs all of it.

The PC counts ticks. Its clock comes from that count and `ticks_per_second`, which an app can change.
It never reads the real time, so the same start always gives the same result. An app says what the
date is when the PC starts, and the command line uses a fixed one unless told otherwise.

### DOS and the BIOS in Rust, at real addresses

A program asks DOS for something with `INT 21h`, which goes wherever an entry in memory says. Programs read
those entries, replace them, and call the old ones.

So each entry leads to a real address, in a small area where a BIOS would be. When the processor gets
there, the PC does what was asked in Rust, and the program goes on. To a program it looks like any
other routine, and the debugger can name it: `DOS 3D, open a file: DATA.TXT`.

**A request that we don't know stops the program** and says which it was. Carrying on with a wrong answer
would show up much later as something baffling.

*Considered: starting a real DOS.* FreeDOS is GPL. MS-DOS 4 is MIT, but would have to be built, and needs a
disk controller and a full BIOS before it prints anything. Neither would tell us what a program asked
for.

### Files are a copy

The library can't open files. An app gives the PC a `Drive`, a list of names and contents. The command
line reads one folder into it, up to 64 MB, without the folders inside. Names that DOS can't have are left out, and listed. So are
links, which could lead to files that nobody meant to share.

Contents are shared between copies of the machine, as memory is. So going back also undoes what a
program did to its files.

`--save-changes <folder>` writes the files that changed into another folder. It refuses to replace
a file that is there. Without it, `run` says which files would have been saved.

### Going back

Each instruction is one tick, so going back `n` steps is almost arithmetic. The PC keeps a copy every
few million ticks and after anything from outside, and runs the last one before the wanted tick up
to it. Steps are counted, not ticks, so that a long copy counts once.

### Addresses

Inside, an address is one number of up to 32 bits. People read and write `segment:offset`, as in
`0742:0100`, since that is what programs use. `debug` accepts that, `ds:0080` with a register's name, a
bare offset in the program's code, or `$` and one number.

### Programs to bundle and test with

[Microsoft's MS-DOS repository](https://github.com/microsoft/MS-DOS) has compiled tools, and all files in
it are under the MIT license. We take, unmodified and with the license and source commit:

- `SORT.EXE`, `FIND.EXE` and `DEBUG.COM` from version 2.0, about 19 KB together.
- `MASM.EXE` and `LINK.EXE` from version 4.0, about 176 KB together.

With those two, the emulator builds DOS programs. `roms/dos` has a small one of ours, written to be
read. A test assembles and links it again and compares the bytes.

### Checking it

- **The processor:** the [386 suite of SingleStepTests](https://github.com/SingleStepTests/80386), recorded
  from a real chip: 941 files, for each instruction, with registers and memory before and after. A
  small sample is committed; its data is in the public domain. Bits that Intel leaves undefined are listed by
  the suite, and left out of the comparison.
- **DOS:** the same tools and inputs in DOSBox, in Docker, as VICE is for the C64. What they print and
  the files they write must be the same. DOSBox is GPL, so we compare output and never read its code.
- **Speed:** a test like the one above, in WebAssembly. At least 60 million ticks a second on this Mac in
  every browser, which is three times what Warcraft II seems to need.

### Names

`emu6502 run SORT.EXE` reads oddly, and so does the repository's name. Changing them breaks links and
people's scripts, for a part that nobody can use yet. Better to decide when the PC is on the page, in part 2.

## Risks

- **What real programs ask of DOS** isn't known until they run. The first task is to list what the five
  tools use, before writing any of it. If one needs far more than expected, it is left out and that is said.
- **Protected mode has no tests from a real chip yet.** The suite plans them. Until then part 3 relies on
  `test386.asm`, which is GPL, so it is downloaded and never committed.
- **Speed in part 4.** If a browser can't keep up, the game runs slower than it should, and debugging it
  still works.
- **Two debuggers can drift apart.** The shared spec and the matching tests are there to catch that.
