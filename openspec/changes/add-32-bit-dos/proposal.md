# Proposal

## Why

From about 1993 on, most large DOS games are 32-bit programs, *Warcraft II* among them. Each brings a small system along, a
**DOS extender** such as DOS/4GW, which switches the processor to **protected mode**. There a program has all of a PC's
memory as one piece, instead of parts of 64 KB. Our processor stops at that switch.

This is the third of five parts on the way to loading a game as large as *Warcraft II* and taking it apart. When it is
done, someone can open **a 32-bit game on the page, run it, and stop it to see how it works**. The goal to measure that by is
the free first episode of *DOOM*.

## What Changes

- The processor gets **protected mode**: tables that describe segments, rings that keep programs apart, interrupts through gates,
  errors with codes, and memory in pages. It also runs code that is 32-bit by default.
- The PC gets **16 MB of memory**, twice as much as now, and the two things a program needs to reach it: the switch for address line 20, and the
  BIOS's answer about memory above 1 MB.
- It **answers what extenders look for** before they start, such as an interrupt that nothing uses.
- The **extender that a program brings** runs as it does on a real PC. We don't write one, and don't copy one.
- The **debugger works across the switch**: 32-bit offsets, breakpoints and steps in both modes, and going back over the change.
  It can stop where the game itself begins, after its extender has finished.
- A new panel shows **what each selector means**: where its segment is, how large, and who may use it.
- `emu6502` and the page take 32-bit programs instead of refusing them.
- **A small program of our own**, *Crossing*, that goes to protected mode and back and says what it does at each step. It is written to be read.

### In three pull requests

Each works by itself, and is reviewed and merged before the next.

| | Result |
|---|---|
| 1. The processor | Protected mode in `crates/x86`, checked against three other sources |
| 2. The PC | Memory, real extenders, the debugger in the library, `emu6502`, and Crossing |
| 3. The page | 32-bit programs on the page, and its panels |

Real programs were tried **first**, on a throwaway copy. *DOOM* plays there, with the DOS/4GW that it brings and with DOS/32A. What they needed is in the
design, and this plan has it.

### Out of scope

- **Running Warcraft II itself.** It also wants Super VGA, a mouse, sound and a CD. That is part 4. Here it should get as far
  as asking for one of those, and the PC should name what it asked for.
- **DPMI, VCPI and XMS**, three ways for an extender to get help from another program. On a PC that has none, they do the
  work themselves, and ours has none.
- **Several tasks at once** and **virtual 8086 mode**, which Windows and memory managers use. A program that tries one stops, and is told apart by name.
- The 387, and instructions that came with the 486.
- Finding and naming a game's routines. Part 5.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `x86-cpu`: protected mode, in place of stopping there.
- `x86-disassembler`: code that is 32-bit by default.
- `dos-pc`: memory above 1 MB, and programs that bring an extender.
- `dos-debugging`: both modes, and where the program itself begins.
- `cli`: 32-bit programs.
- `javascript-api`: selectors, and addresses in both modes.
- `web-pc`: 32-bit programs on the page, and the panel for selectors.
- `bundled-roms`: Crossing.

## Impact

- `crates/x86`: three new files, and changes to the processor, its instructions and its table. `Fault` gets codes, `Segment` gets rights, and
  `Stop::ProtectedMode` goes.
- `crates/pc`: `Address` gets a 32-bit offset and the base of its segment. About 180 lines in `crates/pc`, `crates/cli`, `crates/wasm-pc` and their tests name it. **This breaks code that uses
  the library**, so it needs a version of its own, after 0.5.
- `crates/wasm-pc` and `web/ui`: wider addresses, one new panel, and no more refusing.
- `crates/cpu`, `crates/machine`, `crates/c64`, `crates/nes` and their pages don't change.
- To download while building, and never committed: see the list in the design. All four were approved.
