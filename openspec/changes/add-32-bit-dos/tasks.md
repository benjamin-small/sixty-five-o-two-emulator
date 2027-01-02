# Tasks

Each step starts with a failing test, and brings its own docs. Each group from 2 to 4 ends with the checks in
`AGENTS.md` and a pull request.

## 1. Try real programs on the throwaway copy

- [x] 1.1 Ask for a yes to the downloads in the design, for these two. Fetch each once, note its checksum, and read its terms
- [x] 1.2 Run a program with DOS/32A and the free *DOOM* on the copy, up to a picture on the screen or the reason why not. Write down every request, port and
  processor feature that they used, and whether the start of the game can be recognized
- [x] 1.3 Put that list in the design. If it asks for something outside this plan, stop, and change the plan before going on

## 2. The processor

- [x] 2.1 Code and stacks that are 32-bit by default, in the processor and the disassembler. The recordings still pass
- [x] 2.2 Loading selectors from both tables, with every check in Intel's manual, and `Segment::rights`
- [x] 2.3 `Fault` with codes, and interrupts through gates of both sizes. A fault while calling a fault's routine, and one during that
- [x] 2.4 Rings: far calls, returns and interrupts to an inner ring and back, and what each ring may do with ports and the interrupt flag
- [x] 2.5 Pages: both levels, ring and write checks, accesses over the end of a page, and remembered translations
- [x] 2.6 The instructions that only protected mode has: `LLDT`, `LTR`, `SLDT`, `STR`, `LAR`, `LSL`, `VERR`, `VERW` and `ARPL`
- [x] 2.7 Switching tasks and virtual 8086 mode stop with a name
- [x] 2.8 test386.asm runs in the full suites, and `docs/testing.md` says what checks protected mode and what doesn't
- [x] 2.9 Measure the speed in three browsers again, and record it here. At least 25 million instructions a second in the slowest, with pages

## 3. The PC

- [x] 3.1 `Address` with a base and a 32-bit offset, by itself. Every existing test passes, changed only where it makes an address
- [ ] 3.2 16 MB, address line 20 at both ports, and `INT 15h` 88h. The same as DOSBox's results
- [x] 3.3 What extenders look for: unused interrupts that share an address, and "nobody is there" for DOS request FFh and `INT 67h` DEh. A request that stops is still named by its `INT`
- [ ] 3.4 Linear and physical addresses: `peek`, breakpoints on memory in a page that moves, and `physical`
- [ ] 3.5 Crossing, its source and its guide, and that it prints the same in DOSBox
- [ ] 3.6 Steps over, out of and back in protected mode, over a request to DOS and over the change of mode
- [ ] 3.7 `for_program` in requests, and pausing where the game begins. `is_32_bit` finds a program behind several others, as in `DOOM.EXE`
- [ ] 3.8 `emu6502 run`, `trace`, `debug`, `disasm` and `screen` with a 32-bit program, and `docs/cli.md`
- [ ] 3.9 *DOOM*'s free episode starts, shows its title and plays its demo for ten seconds, and a program with DOS/32A ends as it should, both in the full suites that CI downloads

## 4. The page

- [ ] 4.1 `Pc` in JavaScript: selectors, tables, `physical`, 32-bit addresses. Tests in Node
- [ ] 4.2 The page takes 32-bit programs, and Crossing is in the list. What it says when one stops
- [ ] 4.3 Registers, code, memory, stack and calls with wide addresses, at three window sizes
- [ ] 4.4 The panel for selectors, and going from one to its memory
- [ ] 4.5 A button and a console command for pausing where the game begins
- [ ] 4.6 The speed test with a 32-bit program and Inside showing, in three browsers
- [ ] 4.7 `docs/dos.md`: a guide to Crossing, and "What isn't there yet". The roadmap
- [ ] 4.8 A person plays *DOOM*'s free episode on the page, and stops it to look inside. Then tries their own *Warcraft II*, to see what it asks for
