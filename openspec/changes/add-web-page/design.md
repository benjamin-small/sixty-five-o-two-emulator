# Design

## Context

The library runs a C64 one clock cycle at a time and lets apps read and change
all of it. fs-emulator already has the same shape: a Rust library, a WebAssembly
layer built with wasm-pack, and a Svelte page on GitHub Pages. This page uses
the same tools so both can be maintained the same way.

A throwaway page, built to test the risky parts, measured this in Chromium on an
Apple silicon Mac:

| Measured | Result |
|---|---|
| Running 1/60 second of the C64, activity recording on | 0.8 ms |
| Drawing its screen | 0.1 ms |
| Redrawing a map of all 64K with fading | 0.3 ms |
| **Everything, per screen refresh** | **1.1 ms, of 16.7 ms available** |
| Starting the C64 and loading the game | 12 ms |
| Emulator, ROMs and game, compressed, as finally built | 113 KB |
| Console, compressed | about 330 KB |

## Goals / Non-Goals

**Goals:**

- Someone who has never heard of the 6502 is playing within seconds, and sees
  that something is alive around the game.
- The same page is a serious tool for watching a program run.
- Every panel uses only the public JavaScript API, so other people could build
  the same page.

**Non-Goals:**

- A general C64 emulator for commercial games.
- Remembering anything between visits.
- A high-contrast theme. All colors are named in one file, so one can be added.

## Decisions

**Run on the page's main thread.** A background worker is the usual advice for
heavy work, but this uses 1.1 ms per refresh, and a worker would put a delay and
a copy between the panels and the machine. Revisit if sound needs it.

**Real time comes from the clock, not from counting refreshes.** Each refresh
runs as many cycles as the time since the last one calls for, so a 60 Hz and a
144 Hz screen play at the same speed. After a gap, such as switching tabs, it
carries on from where it was and doesn't race to catch up.

**Panels look wherever the machine happens to be.** The obvious approach, running
one C64 frame at a time, makes the insides look half asleep: the game is at the
same few instructions whenever a frame ends. In 600 looks we saw 109 different
addresses that way and 302 when stopping wherever the time ran out. So we do
the second.

**The screen shows whole frames at real speed and the beam when slowed.** Since
the machine stops partway down the picture, drawing it as it stands would tear.
At real speed the page shows the last finished frame. Below that, it shows the
picture as it is being drawn, with a marker where the beam is.

**Fast without being a blur.** Registers and flags show their real values at each
refresh, so at full speed they flicker, which is the point. Memory glows where
it is touched and fades over about a third of a second. The code listing lights
up the lines that ran and moves at most four times a second, so it can be read.
Nothing large flashes more than three times a second. For people who ask their
system for less motion, panels update twice a second with no fading.

**The code list follows where each instruction began.** Partway through an
instruction, PC already points past its first byte. A list that starts from PC
shows nonsense, as the throwaway page did. The JavaScript API reports the start
of the current instruction as well, taken from the record of recent bus cycles.

**Views are data.** A view is a list of panels and where they go. The machine and
the panels' state live outside the views, so switching only moves things. The
address carries the view and program, as in `#view=inside&program=pellet-eater`,
so a later lesson can link straight to what it wants to show.

**The JavaScript layer is written out by hand but can't fall behind.** The rule is
that JavaScript can do what Rust can. Each chip's state crosses as a plain object
with the same field names. The conversion names every field of the Rust struct,
so adding one to the library stops the build until it is added here too.

**The game gets keys only while the screen is focused.** Otherwise the page's own
buttons and the console could not be used. The screen has focus on arrival, and
a visible outline shows when it does. Tab always moves on. Arrow keys and Space
act as joystick 2 for games, and as C64 keys at its prompt, with a switch to
choose. A quick tap is held for three frames, because a C64 program only looks
at the keyboard now and then. In the throwaway page, a tap without this was
missed.

**The first thing people see is the game.** That was Pellet Eater at first, and is
now Turnip Patrol. Pellet Eater spends its first half
second preparing its graphics, with the C64's start-up text still showing. The
page runs through that before it draws anything, which takes a few hundredths of
a second.

**The console is loaded on demand.** It is three times the size of the emulator, and
most visitors won't open it. Like fs-emulator, the page imports it the first time
it is opened, turns off its file storage and gives it our commands.

**Console commands match `emu6502 debug`.** What someone learns in one place works
in the other. In the page they also return structured values, so results can be
filtered and sorted, and they accept a routine's or variable's name wherever an
address goes. Addresses are typed `d020`, not `$D020`, because the console reads
`$` as the start of a variable. It rejects `$d020` itself, before a command could
explain, so the console says how to type addresses when it opens.

| Command | What it does | In `debug` |
|---|---|---|
| `step [count]`, `s` | Pause and run instructions | yes |
| `tick [count]`, `t` | Pause and run clock cycles, listing each | yes |
| `continue`, `c` | Carry on | yes |
| `pause` | Pause | no |
| `jump <address>`, `j` | Carry on from another address | yes |
| `reset` | Press the C64's reset button, which leads to its prompt | yes |
| `regs`, `r` | Registers, flags and the next instruction | yes |
| `mem <address> [count]`, `m` | Memory | yes |
| `dis [address] [count]`, `d` | Assembly, from the next instruction if no address is given | yes |
| `stack` | What is on the stack | yes |
| `hot` | Routines by their share of the time | no |
| `names [text]` | Routines and variables with their addresses | no |
| `set <name> <value>` | Change a register or flag | yes |
| `poke <address> <byte>...` | Change memory | yes |
| `break [address]`, `b` | Pause at an address, or list what will pause it | yes |
| `watch <address>` | Pause when a byte changes | no |
| `delete <address>` | Stop pausing for it | yes |

Tab completes commands and names. `help` is the console's own. There are no
commands for what the page has buttons for: speed, views, opening files and
starting the game again.

**Where the console differs from `debug`.** `continue` returns at once, so people
can look around and change things as the game plays. When it pauses for `break`
or `watch`, a line above the prompt says why. Changing something doesn't pause
the game, unlike a change in a panel, so `poke lives 9` works in the middle of a
chase.

**`watch` runs one instruction at a time** and compares the byte after each, using
the public API. On a fast Mac, outside a browser, that is about 11 times as fast
as a C64. The slowed-down speed test has to cover it too.

**Look.** One sans-serif typeface, with a monospaced one for numbers, from fonts
already on the computer. Warm neutrals in light mode, slate in dark mode,
following the system. Panels have rounded corners and a hairline border.

**Three pull requests,** each useful by itself:

1. The JavaScript API and a page with the Play view, online.
2. Split and Inside, the remaining panels, and editing.
3. The console.

## Risks / Trade-offs

- **Slow phones.** We measured one fast computer. The tests also run with the
  browser slowed four times, and a real phone is a manual check. If one can't
  keep up, it drops panel updates first and speed last, and says so.
- **Two known bugs in Pellet Eater will be visible to visitors:** garbled pixels
  when animals overlap, and joystick 1 acting as keys. The page never uses
  joystick 1, so only the first matters here. Fix it before publishing.
- **Most programs people load will need sprites or sound.** The page says which
  missing part a program used, as soon as it uses it.
- **License of the Open ROMs.** They are LGPL and end up inside the page's
  download. An About panel names them and links to their license and source, and
  people can swap in their own.
- **Two copies of the debugger's commands,** one in Rust and one in TypeScript. A
  shared list of commands and expected results is tested against both.
- **`browser-terminal` allows one terminal per page.** We need only one.
