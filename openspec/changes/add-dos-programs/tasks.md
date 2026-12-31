# Tasks

Each step starts with a failing test.

## 1. Find out what is needed

- [x] 1.1 Pin and download the 386 suite and Microsoft's five tools, in `scripts/fetch-test-suites.sh`.
  The tools are in the repository instead, in `crates/roms/ms-dos`
- [x] 1.2 List which DOS and BIOS requests the tools contain, and update the design if that changes the plan
- [x] 1.3 A reader for the suite's format, and a small committed sample for every file in it

## 2. The processor

- [x] 2.1 `crates/x86`: the table, `Instruction`, and all prefixes and ways to name an operand
- [x] 2.2 The disassembler, over every opcode in the suite
- [x] 2.3 Moves, sums, logic, shifts and flags
- [x] 2.4 Jumps, calls, the stack, and segments
- [x] 2.5 Repeated instructions, a round at a time
- [x] 2.6 Interrupts, and what the processor does about mistakes such as dividing by zero
- [x] 2.7 The full suite passes, with every exclusion named in `docs/testing.md`
- [x] 2.8 Measure the speed in three browsers, and record it here.
  Whole PC with a debugger, one breakpoint and going back, in millions of instructions a second on a busy
  M5 Max: Chromium 73, WebKit 61 to 64, Firefox 37 to 43. **Firefox misses the goal of 60.** Without the
  debugger it reaches 54 to 60. Warcraft II seems to need about 20

## 3. The PC and DOS

- [x] 3.1 `crates/pc`: memory in shared pages, and areas with names
- [x] 3.2 Load `.COM` and `.EXE` files, and refuse what can't work, by name
- [x] 3.3 Requests at real addresses, and stopping for one that isn't known
- [x] 3.4 Printing and typing
- [x] 3.5 `Drive`, and DOS's two ways to use files
- [x] 3.6 Memory, the date and time, and leaving
- [x] 3.7 The five tools do the same as in DOSBox.
  Four of them. DOSBox 0.74-3 can't run `DEBUG`, which prints only zeros there and never ends, so its
  session was checked by hand

## 4. The debugger

- [x] 4.1 Breakpoints, with conditions, and for a request to DOS
- [x] 4.2 The record of calls, and steps over, out and to an address
- [x] 4.3 Looking ahead, and going back through memory and files
- [x] 4.4 Matching programs on a 6502 and a PC pause for the same reasons

## 5. The command line

- [x] 5.1 `run`, `trace` and `disasm`, with `--json`
- [x] 5.2 `debug`, with a recorded session as its test
- [x] 5.3 `--folder`, `--input`, `--date` and `--save-changes`

## 6. A program of our own

- [x] 6.1 `roms/dos`: its source, its guide, and a script that builds it in the emulator
- [x] 6.2 Microsoft's tools with their license and source commit

## 7. Check it

- [x] 7.1 Docs: the rule in `docs/architecture.md`, `docs/dos.md`, `docs/cli.md`, `docs/testing.md`, the roadmap and `README.md`
- [ ] 7.2 CI: the full suite, and `emu6502` with a DOS program on Windows and Linux.
  Written, and to be ticked once it has passed on GitHub
- [x] 7.3 The validation commands in `AGENTS.md`, with the new crates added to them
- [ ] 7.4 A person has debugged a DOS program with it
