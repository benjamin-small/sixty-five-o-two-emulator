# Proposal

## Why

The goal is to load a DOS game as large as *Warcraft II*, watch how it works, and take it apart
with our debugger. That needs a PC: another processor, much more memory, and DOS.

This is the first of five parts. It runs and debugs **DOS programs that print text**, from the
command line. That is enough to prove the processor against a real chip, and to run real `.EXE`
files that other people wrote.

| Part | Result |
|---|---|
| **1. DOS programs** (this change) | `.COM` and `.EXE` files that read and print text, with the debugger, in `emu6502` |
| 2. A PC with a screen | Keyboard, timer, text and simple VGA graphics, and the PC on the web page. Small games |
| 3. 32-bit programs | Protected mode, and programs that bring DOS/4GW along |
| 4. Warcraft II's hardware | Super VGA, mouse, Sound Blaster, and a CD that is read as it is needed |
| 5. Debugging a large game | Finding its routines, naming them, and keeping those names |

Each later part gets a proposal of its own.

## What Changes

- Add an **x86 processor**: a 386 in the 16-bit mode that every PC starts in, with its 32-bit
  registers and instructions, and a disassembler.
- Add a **PC**: 8 MB of memory, and just enough of a BIOS and of DOS to run programs that use text
  and files.
- **DOS is our own**, in Rust. No copy of DOS or of a BIOS is needed, and each request that a program
  makes of DOS can be watched by name.
- `emu6502 run`, `trace`, `disasm` and `debug` accept `.COM` and `.EXE` files.
- The debugger does for a PC what it does for the others: breakpoints, steps over and out of
  routines, the calls that led here, looking ahead, and going back. It can also stop when a
  program asks DOS for something.
- Programs get a **copy** of a folder to work in. Nothing they do reaches the real files unless
  someone asks for the changed ones to be saved.
- Bundle a few of **Microsoft's own DOS tools**, which are under the MIT license, and a small program
  of ours that is built by running Microsoft's assembler in our emulator.

### A rule that has to change

`docs/architecture.md` says that one tick is one clock cycle. A 386 can't sensibly keep that: it works
on several instructions at once, and even the author of the best tests for it calls copying its exact
timing "somewhat questionable". So on a PC, **one tick is one instruction**, or one round of an
instruction that repeats. The C64 and the NES keep their rule.

### Out of scope

- Graphics, sound, the mouse, a live keyboard, and the web page. Those are parts 2 to 4.
- Protected mode. A program that asks for it stops with a message that says so.
- Programs that start other programs, a DOS prompt, and drivers.
- The 387, which does fractions. Programs are told that there is none.
- Any commercial game or program.

## Capabilities

### New Capabilities

- `x86-cpu`: the processor.
- `x86-disassembler`: its instructions as text.
- `dos-pc`: memory, files, and what DOS and the BIOS do for a program.
- `dos-debugging`: pausing, stepping, looking ahead and going back on a PC.

### Modified Capabilities

- `cli`: the commands that take a program take DOS programs too.
- `bundled-roms`: Microsoft's tools, and a DOS program of our own.

## Impact

- New: `crates/x86`, `crates/pc`, `roms/dos`. Both crates are `no_std`, without dependencies.
- `crates/cli` can run a PC. What it does with 6502 programs stays as it is.
- `crates/cpu`, `crates/machine`, `crates/c64`, `crates/nes`, `crates/wasm` and the page don't change.
- `scripts/fetch-test-suites.sh` downloads 576 MB more, and CI gets a job for the full set.
- The project's name fits less well. This change leaves names alone; see the design.
