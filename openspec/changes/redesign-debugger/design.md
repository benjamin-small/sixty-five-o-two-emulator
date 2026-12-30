# Design

## Context

The library already pauses for reasons, steps by routine and backwards, and tells code from
data. This change is mostly about showing what it knows, and adds the little it doesn't.

Throwaway programs tried the uncertain parts on the real emulator, with all six of our programs.

| Question | Answer |
|---|---|
| **Source:** does every instruction have a line in our source? | All 13,040 do |
| Does that line say the same instruction? | 11,604 do. 1,410 come from a macro, so the line that uses it is shown. The other 26 are 18 short macros and repeats in BASIC, and 8 pieces of data |
| Size of the source and the map of lines, compressed | 150 KB and 10 KB |
| **What happens next:** running one instruction on a copy of the machine | 0.02 to 0.04 ms |
| **What uses this:** finding every instruction that names an address | 0.7 to 1.9 ms for all of memory |
| Of 29,772 times a program wrote to one of its variables, how often was that instruction in the list? | Every time |
| **Graphs:** drawing each of 1,132 routines automatically | 0.8 ms at most |
| Graphs that fit in the pane, at full size or down to 60% | 94% |
| Graphs where no lines cross | 98% |

The times are from Node on a fast computer. The variables were tried on every program but
BASIC, for 400,000 cycles each. The graphs leave out routines in NES banks that switch.

Sketches, with real values from Turnip Patrol paused as an alien pulls up a turnip. The line
about the next instruction was written by hand, and the graph was drawn by the test program:

- [Inside](sketch-inside.png)
- [Inside, with the graph](sketch-graph.png)
- [Split](sketch-split.png)

## Goals / Non-Goals

**Goals:**

- Someone who knows a debugger finds what they expect, where they expect it.
- Someone learning can point at any line and find out what it does, and why it is there.
- Nothing the page can find out is out of reach for another app.

**Non-Goals:**

- Dragging panes to other sizes or places. The layout stays a list in `views.ts`, so this can
  come later.
- Turning machine code into a higher language. The source is better, where there is one.
- Source for people's own programs, or for the C64's ROMs.

## Decisions

### The window

**Panes meet edge to edge, inside one rounded frame.** The page's cards have wide gaps and
rounded corners, which take the room that a debugger needs. Buttons, colors and type stay as
they are, and Play keeps its look. Rows go from 24 pixels high to 20.

**A view becomes a tree.** `views.ts` lists columns of cards today. Inside needs a row inside
a column, for code beside source, so a view will be made of rows and columns that hold
each other. It stays data, and phones still get one column from it.

**Everything is still there.** Where each panel of Inside goes:

| Place | Panels |
|---|---|
| Top | Controls, then the strip of memory |
| Left | Routines, Variables |
| Middle | Code or Graph, beside Source; the next instruction under them |
| Under those | Memory, Sprites, Line, Sound, Chips, Bus, Map, Cartridge, Tiles; Used here, Breakpoints |
| Right | Screen, registers, Stack or Calls, and what just ran |
| Bottom | Why it paused, the beam, cycles, and a few keys |

"Busiest" becomes a bar behind each name in Routines, with a choice to sort by it. In Split,
Source is a tab beside Code and Graph, and so it is in Inside on windows under 80rem wide.

**Every button stays, with the name it has.** Restart is one of them. On windows too narrow for one
row, the controls take two.

**There is room for a lesson.** The guided lessons being planned need
a place for their text that covers nothing. It is a pane at the left: a tab in front of Routines and
Variables in Inside, and a column of its own in Split. On a phone it follows the screen. It isn't
there without a lesson, and this change only makes sure that a view can have it.

**Nothing jumps.** Every pane keeps its size whatever is in it. The line about the next
instruction keeps its place while a program runs, and says that it is running.

### What a line of code says

**A name gets a line of its own,** with what uses it. That frees the wide column of names,
which was mostly empty, for the arrows.

**Arrows for jumps and branches that are in view.** Shorter ones are nearer the code. The one
that starts at the chosen or current line stands out. They are hidden from screen readers, as each
instruction already names where it goes.

**Notes at the end are only what is certain.** A number in decimal, a variable's value, and which
flag a branch looks at. "If less" appears only straight after a comparison, because the same
instruction means something else after an addition.

### What happens next

**Run it on a copy.** The library copies the machine, runs one instruction, and says what
changed: registers, flags, bytes read and written, cycles, and whether a branch was taken or
an interrupt came first. Working it out from the instruction alone would be a second set of rules, and wrong
about anything a chip does in the meantime. The same start always gives the same result, so
the copy can't be wrong. The apps put it into words.

It is only shown while paused. The copy has no activity counts and makes no sound.

**Partway through an instruction, the same line says what the last clock cycle did,** as the page
does now: "wrote FF to DC00", and why. Then it says how many cycles are left. That also
works while running slowly enough to read.

### What uses this

**A list made from the map of code.** For each instruction found, note the address it names,
and whether it calls, jumps, branches, reads or writes there. It is made again when the map
changes, at most four times a second.

**It says what it can't know.** An instruction that goes through a pointer doesn't name where it
ends up, so it isn't in the list. The panel says so, and offers a breakpoint for reads or
writes instead, which finds them all.

**Used here** lists the variables that the current routine names, with the byte that X or Y points at
marked if the routine uses one to reach it.

### Source

**The map goes from a place in the program's file to a line.** A cartridge can show one bank in
several places, but each byte has one place in the file, so this works for both computers.
`build-games.sh` writes it from what the assembler already records, and CI checks that it is
up to date, as for the names.

**Not in the WebAssembly file,** which would grow by half for something most visitors never open.
The library's `crates/roms` has the source for any app that wants it. The page fetches one program's when a pane
needs it, from its own site.

**It says when it no longer matches.** If the bytes in memory aren't those in the file, because the
program changed itself or someone poked it, the line is marked as changed.

Without source, the code gets that room too. In a program that has source, the pane stays while the
processor is in a ROM, and says so.

### The graph

**The library finds the blocks and the page draws them.** A routine starts at a name, or at an address
something calls. A block ends at a jump, a branch, or where another arrives. Going to a different
named routine leaves the graph, and is drawn as a small box with that name.

**Rows of blocks from the top down,** with loops drawn up the side. It starts at a size that
fits, but no smaller than 60%, and scrolls beyond that. Green is "yes" and red is "no", and
each also has its word, for people who can't tell the colors apart. The Tab and arrow keys go from
block to block, and choosing a block chooses its first line in the code.

No drawing library is needed. The test program's short layout was enough for every routine.

### Names and comments

**Kept in the browser, for each file,** by a number worked out from its bytes, as a cartridge's saves
are. They win over the program's own names, and removing one brings the old name back.

**One text file to save and open,** with the same lines as our `.labels` files and comments
after them. `emu6502 debug --names` reads it, and so can anyone with a text editor.

### Keys

These work only with the code or graph focused, like today's letters: `X` for what uses this, `N`
to name, `;` to comment, and Space to change between code and graph. They are IDA's own. Escape
goes back to where you were, as in IDA, and when there is nowhere left to go back to, to the
processor. `emu6502 debug` and the console get words instead: `next`, `uses`, `blocks`, `source`,
`name` and `note`.

## Risks / Trade-offs

- **Too much for a beginner.** The page still opens on Play, and Split keeps the large screen. The
  line about the next instruction is the best help a beginner has had in any view.
- **Slower computers.** Inside shows more at once. Panes for reading still change at most four
  times a second, and long lists only draw what is in view. The test on a browser slowed
  four times must pass for every view and tab.
- **Smaller rows are harder to touch.** On touch screens they keep today's height.
- **Rows move when a name's line appears** above one, as more code is found. The line at the top of
  the list stays where it is, as now.
- **Guided lessons** will point at panels. They name them, never where they are, so each panel keeps
  one name that both use.
- **The guide and its picture show today's Inside.** Each pull request updates them.
