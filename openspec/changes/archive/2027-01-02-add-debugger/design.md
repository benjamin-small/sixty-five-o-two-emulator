# Design

## Context

The page already has breakpoints and watches, but only the console can set them. The
code list disassembles a few lines around the processor. Stepping is by cycle,
instruction or frame.

A throwaway program tested the ideas below on the real emulator, running each of our
programs for ten seconds. Our assembler's debug output gave the right answers to
compare with.

| Question | Pellet Eater | Turnip Patrol | BASIC |
|---|---|---|---|
| **Finding code:** reading straight down, as now. Data mistaken for code | 68% | 70% | 59% |
| Following it from what ran and the start. Code found | 99.8% | 100% | 71% |
| The same, knowing which names are code. Code found | 99.8% | 100% | 100% |
| Data mistaken for code that way | 0% | 0.1% | 0.5% |
| **Step over,** comparing the stack pointer: right, of 1,500 | 1,500 | 1,500 | 1,486 |
| Step over, with a record of calls: right, of 3,000 | 3,000 | 3,000 | 3,000 |
| Step out, with a record of calls: right, of 3,000 | 3,000 | 3,000 | 2,977 |

| Cost | |
|---|---|
| Checking every read, write and instruction for a reason to pause | Too small to measure |
| Keeping the record of calls | Up to 5% |
| One saved copy of the C64, without its activity counts | 187 KB, 0.003 to 0.012 ms |
| Running one second again, in WebAssembly | 46 ms |
| Forty lines of code for the page | 0.01 ms |
| A list with a row for every address | Scrolls to its end in all three browsers |

Sketches, with real values from Turnip Patrol paused as an alien pulls up a turnip. The
list of breakpoints is made up:

- [Inside](sketch-inside.png)
- [Split](sketch-split.png)
- [Data between two routines](sketch-data.png), where today's list shows made-up
  instructions

## Goals / Non-Goals

**Goals:**

- Someone reading about the 6502 can click a line, and it pauses there.
- Someone who knows debuggers finds what they expect.
- The page has no ability that another app using the library lacks.

**Non-Goals:**

- An assembler, or changing code other than byte by byte.
- Names for programs people load themselves.
- Remembering breakpoints after the page closes.

## Decisions

**A `Debugger` in `crates/machine`, which runs a machine for you.** It holds the
breakpoints, the record of calls and the map of code, all public, and works with any
`Machine`. The C64 itself doesn't change. The page and `emu6502 debug` both use it, so
there is one set of rules for stopping.

**One kind of breakpoint, with a reason.** Each has a first and last address, what must
happen there (run, read, written or changed), an optional condition, whether it is on, and
how often it has paused the machine. A table with one byte per address says whether to
look closer, so having many costs nothing.

- *Run* pauses before the instruction. The others pause after the instruction that did it
  and name it.
- *Read* leaves out fetching instructions. *Read* and *written* only count the
  processor. *Changed* also notices when a chip changes the byte.

**A condition is one comparison:** a register, flag or byte, then `=`, `<>`, `<` or `>`,
then a number, as in `x = 5` or `lives < 2`. A whole expression language would be a lot
to learn and maintain. Two breakpoints cover "or".

**A record of calls, kept as it runs.** The stack holds bytes with no note of who put
them there. Today's panel guesses. The debugger instead notes each `JSR` and interrupt as
it happens, with the stack pointer, and drops the note when the stack rises past it.

- *Step over* runs until the call's note is gone and the processor is back after it. The
  usual shortcut, comparing the stack pointer, fails in BASIC, which leaves things on the
  stack for its caller.
- *Step out* stops when the routine returns. A few of BASIC's routines throw away their
  return address and go elsewhere, so there is nowhere to stop. It then stops in the
  caller's caller.
- Either may never finish. The page says what it is waiting for, and Pause works.
- An interrupt during a step over runs as usual, and is not shown.

**Find code by following it.** Start from the names known to be code, where the program
starts, where interrupts go, and every instruction that has run. From each, follow jumps,
calls and branches. Everything else is shown as data, eight bytes to a row with
characters beside them. The map grows as the program runs, so someone's own file
starts mostly as data and fills in.

- It is worked out again when code memory changes, at most four times a second.
- The current instruction always gets its own row, even if it starts inside another.
  BASIC does that on purpose, to skip instructions.
- `build-games.sh` already runs the assembler that knows which names are code. It will
  write that into the `.labels` files, and the tests check them.

**The list is as long as memory but only draws what is in view.** It stays where you put
it. A **Follow** button, on at first, keeps the processor in view; scrolling turns it
off, and pausing turns it on again.

**Clicking the space beside a line adds a breakpoint.** That space is too small for a
finger, and doesn't exist for a keyboard, so lines can also be chosen, with a button above
for "Pause here" and "Run to here". With the code list focused, the arrow keys move, B
adds a breakpoint and Enter follows a jump.

**The keys work in the middle of a game.** Ctrl with `\`, `'` and `;` pauses, steps over
and steps in, and with Shift and `;` steps out. The C64 ignores Ctrl, so they take nothing
from the game, and they are the ones Chrome's own debugger has besides its F keys. Single
letters work only with the code list focused, so that they never take a key from the game
or a screen reader. Those that `emu6502 debug` has too mean the same there.

**No F5, F10 or F11.** Browsers and macOS use them, and F1 to F8 are C64 keys.

**The controls are at the top of every view**, so they stay put when the view changes. On
a phone they stay under the screen, or the buttons for playing would be out of reach.

**Inside becomes three columns.** Code is the widest and full height. The middle is where
the processor is: registers, how it got here, and breakpoints. The right has a small
screen, variables, and tabs for memory, bus, history, chips and time. Split keeps its
large screen and gains the code list, the steps, and tabs for breakpoints, variables and
time. A card in `views.ts` can now have tabs; nothing else about views changes.

**Variables show as many bytes as they have,** up to the next name, and four at most.
Clicking one selects it in memory. A button beside each pauses when it changes.

**Going back runs forward again.** Every second the page keeps a copy of the C64, without
its counts, up to 120 of them. The emulator always does the same thing from the same
start, which the tests already check. So to step back, it takes the last copy before that
moment and runs to one instruction earlier, which takes about 50 ms at most.

- Keys and edits come from outside, so it keeps a copy after each one too. The oldest go
  first, so a burst of typing shortens how far back you can go.
- Going back and then running on starts a new future. Keys pressed after that moment are
  forgotten.
- 120 copies use about 23 MB. The command line keeps them too, with a setting to turn it off.

**Three pull requests:** pausing and stepping, with the library and the command line; then
the whole of memory as code, the new Inside, variables, history and chips; then going
back.

## Risks / Trade-offs

- **Too much for a beginner.** Play is untouched, the plain steps stay first, and each
  button says what it does. The third view is where the detail goes.
- **Slow computers.** The record of calls and the copies run all the time. The test on a
  browser slowed four times has to pass with both.
- **Code that changes itself** or is copied elsewhere can look like data until it runs.
- **The code list moves** as more is found. The line at the top stays where it is.
- **`watch` in the console now pauses for a write by the same instruction as before,** so
  what the guide shows must stay true. Its tests stay as they are.
