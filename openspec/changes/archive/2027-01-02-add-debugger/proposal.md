# Proposal

## Why

The Split and Inside views show a lot, but only show it. To pause at a routine you
have to open the console and know its name. The code list follows the processor and
can't be scrolled, so there is no way to read the rest of a program. "Step" goes into
every routine, however dull. Inside should be a real debugger, and Split should be
good enough to find a bug without leaving the game.

## What Changes

**In both Split and Inside**

- **Click beside a line of code to pause there.** Click again to remove it.
- **Step over** a routine, **step out** of it, or **run to** a chosen line, beside the
  steps there are now.
- **Scroll through all 64K of code**, go to any name or address, and follow a jump to
  where it leads. One button returns to the processor.
- **Code is told apart from data.** Today a picture reads as nonsense instructions.
- **A list of breakpoints,** each of which can be switched off without losing it.
- **More reasons to pause:** when a byte is read, written or changed, and only if
  something is so, such as `lives < 2`.
- **Variables by name,** with live values you can change.

**Only in Inside**

- A new layout with the code full height and everything else around it.
- **How it got here:** the routines that called this one, and the last instructions run.
- **The chips in words:** which line the video chip is drawing, what the timers are
  counting, and what may interrupt.

**Stepping backwards,** one instruction at a time, up to two minutes back, or less after a
lot of key presses.

**In the library, the command line and the console too.** The new abilities are in the
library, so `emu6502 debug` and anyone's own app get them as well.

It comes as three pull requests, each useful by itself: pausing and stepping, then
reading everything, then going backwards.

## Capabilities

### New Capabilities

- `debugging`: breakpoints, stepping over and out, the record of calls, finding code, and going back, for any app using the library
- `web-debugger`: what the Split and Inside views offer someone debugging

### Modified Capabilities

- `cli`: `debug` gains the same abilities
- `javascript-api`: the same, for JavaScript

## Impact

- **Play is unchanged,** and the page still opens on it.
- **Inside looks different.** Every panel it has now is still there, some behind tabs.
- `crates/machine` gains the debugger. It stays `no_std` with no dependencies.
- The console's `watch` moves from the page into the library, and gets faster.
- The build of our own programs also records which names are code, not data.
- **Not included:** an assembler in the page, saving breakpoints between visits, and
  names for people's own programs.
