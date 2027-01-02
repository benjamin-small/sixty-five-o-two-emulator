# Proposal

## Why

Inside has a debugger's abilities but doesn't feel like one. About a third of it is empty,
the stack is behind a tab, and a line of code doesn't say what it reads, who calls it or
where its jumps go. People who know OllyDbg, Ghidra or IDA expect to see those at a glance,
and someone learning the 6502 needs them even more.

## What Changes

**One dense window instead of cards,** in Inside and Split. Panes meet edge to edge, with the
controls in a slim bar at the top and a line at the bottom that says where the machine is.

**From OllyDbg**

- Code, registers, stack and memory are always in view in Inside.
- Arrows beside the code show where jumps go.
- One line says what the next instruction will do before it does it: "reads 0049, finds 04,
  so Y goes from 00 to 04".

**From Ghidra**

- Routines are listed at the left, under the file they come from.
- Pointing at a name or a line lights it up everywhere.
- Where Ghidra shows its guess at the source, we show the real thing: our programs' own
  source with its comments, in step with the machine code.

**From IDA and Hex-Rays**

- A strip across the top shows what all of memory holds, and where the processor is.
- Every routine and variable says what uses it.
- A graph shows a routine's branches.
- People can name things and write comments, in their own programs too.

**In the library, the command line and the console too,** except for what is only a way of
drawing. Anyone's app can ask what the next instruction will do, what uses an address, and
how a routine branches.

It comes as four pull requests, each useful by itself:

1. The new window, denser code, and what happens next
2. Source, and what uses what
3. The graph
4. Names and comments of your own

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `web-debugger`: the new window, and everything it shows
- `debugging`: looking ahead, what uses an address, and how a routine branches, for any app
- `javascript-api`: the same, for JavaScript
- `cli`: `debug` gains the same, and reads files of names
- `web-console`: commands for them
- `bundled-roms`: says which line of source each instruction came from

## Impact

- **Inside and Split look different.** Every panel they have now is still there. Play
  is unchanged.
- **Escape in the code first goes back to where you were,** and then to the processor. Today
  it goes straight to the processor. The rest of today's keys stay the same.
- **Source is an extra download,** about 160 KB for all six programs, fetched one program at a
  time and only when someone opens a view that shows it.
- **Names and comments are kept in the browser,** and never sent anywhere.
- The build of our own programs also writes down which line each instruction came from.
- **Not included:** dragging panes to other sizes or places, turning machine code back into a
  higher language, source for people's own programs or for the C64's ROMs, and an assembler.
