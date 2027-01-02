# Design

## Context

Part 1 made `crates/x86` and `crates/pc`, which nothing on the page uses. `Bus` already has `input` and `output` for
ports, and the processor can take an interrupt between instructions. Video memory is plain memory, and
the PC's time is `cpu.ticks` divided by `ticks_per_second`, 20 million by default.

The page is made for a 6502. `lib/machine.svelte.ts` runs the machine, and about 30 files write addresses as four digits. The map, the
activity counts and the rows of the code panel each have one entry for each of 65,536 addresses. Its panels talk to
`C64` and `Nes` from `crates/wasm`, which share about 70 methods.

## What was tried first

A throwaway copy of `crates/pc` got a timer, an interrupt controller and a VGA card with four planes. Three programs, built with
MASM in our emulator, drew every dot of the screen again and again, with a routine of their own on the timer at 100 Hz. Each ran for four
seconds of the PC's time, with a breakpoint set and copies kept for going back. Every picture was drawn from the card's state. On an
M5 Max that was busy with other work:

| Browser | Millions of instructions a second | Time to run and draw one of 70 pictures a second |
|---|---|---|
| Chromium | 62 to 66 | 4.3 to 4.6 ms |
| Firefox | 45 to 46 | 6.2 to 6.4 ms |
| Safari's engine | 38 to 42 | 6.9 to 7.5 ms |

There are 14.3 ms for each picture, so **the default of 20 million fits, with about half the time left** in the slowest browser. Showing the picture
takes under 0.05 ms. The three ways to draw were a copy to mode 13h, mode X a plane at a time, and single dots in 16 colors through the
card's masks. They cost about the same. The timer fired 399 times in four seconds, as it should.

Checking for interrupts costs nothing that could be measured: the load from part 1 ran at 91 to 92 million with it, and 84 to 88 without.

**What that doesn't show.** The page's panels take time too, and weren't there. A phone wasn't tried. A slower laptop may
need a lower speed, which the page offers.

The source of eight small free DOS games was searched too, for what they ask for. Most use
`INT 10h`, `16h`, `1Ah` and `21h`, their own routine for the timer or keyboard, port 60h, and the ports for colors and for
the gap between pictures. One uses an AdLib sound card. That is the list below, and most of it is small.

## Goals / Non-Goals

**Goals:** small games of about 1981 to 1992 that start from one folder and don't need more than DOS. The same debugger as for the other two
computers, as far as someone can see. Nothing changes for the C64 and the NES.

**Non-Goals:** exact timing of a card or a processor. Copy protection, and effects that change the card in the middle of a line. A changed color or
start of the picture halfway down shows on the whole next picture.

## Decisions

### Chips as public fields

`Pc` gets `video`, `timer`, `interrupts` and `keyboard`, each a plain struct with public registers, like `c64.vic`. They live beside
memory, since the processor reaches them through the bus. `peek` never touches them, and `bus_read` does what a program's read does.

**The card has one memory of four planes**, 256 KB in shared pages, so going back stays cheap. Every mode is a way to read it: text
keeps characters in plane 0 and colors in plane 1, and mode 13h spreads its bytes over all four. That is how the real card works, and why
mode X needs no code of its own.

*Considered: a plain 64,000 bytes for mode 13h*, with planes only when a game asks. It isn't faster, by the numbers above, and a game that switches
halfway would find the wrong thing.

**A register that we keep but don't act on is noted**, in `video.ignored`. A wrong picture then has a clue beside it.

**The picture is drawn whole** when an app asks for it, from the card's state. Drawing as the PC runs, as the C64 does, would cost time for
effects that few small games use.

### Time

Still from ticks alone, so a run with the same keys is always the same. The timer keeps the tick of its next interrupt, and the PC
compares one number before each instruction.

A halted processor, or a program that waits in the BIOS for a key, jumps to the next interrupt in one step. So waiting is cheap
on the page, and the PC's clock still runs. `Stop::Halted` is left for a processor that nothing can wake.

`Pause::Waiting` stays for apps without a live keyboard, such as `emu6502 run`: an app says whether more keys may come. That is
`expect_input` already.

### Keys

`press(Key)` and `release(Key)` name keys by position, as on a US keyboard, and a real PC sends numbers for positions too. The keyboard interrupts the
program, the BIOS turns numbers into characters, and DOS reads those. Keys from `--input` skip that, as they do now.

On the page a key's `code` gives its position. So games work on any keyboard, but typing on a keyboard that isn't a
US one gives US characters. The touch keyboard sends characters, and finds the keys for them.

### The BIOS

In Rust, at real addresses, as DOS is. It keeps its notes at segment 40h, where programs look: the mode, the cursor, the clock, the shift keys and
the waiting keys.

| Request | What |
|---|---|
| Timer and keyboard interrupts, `1Ch` | Count the time, turn keys into characters, and call a program's own routine |
| `INT 10h` | Modes, cursor, characters, scrolling, dots, colors, pages, fonts, and which card there is |
| `INT 16h` | Read a key, look for one, and shift keys |
| `INT 1Ah` | The time since midnight, and the date |
| `INT 15h` | Wait for a while, and say no to the rest that has a way to say no |
| `INT 33h` | There is no mouse |

`docs/dos.md` lists them by number, and a test keeps that list true.

### The font

A PC's own shapes belong to whoever made its BIOS. [Unscii](http://viznut.fi/unscii/) says that its 8 by 8 and 8 by 16 fonts are in the
public domain. We take the 256 characters that a PC has from both, with a script. The variant called "full" has GPL parts, so we don't touch it.
*Considered:* Terminus, which looks better but has a license with conditions, and drawing our own, which is 512 shapes. The first task looks
for gaps, and we draw those.

### One page, two kinds of machine

`Machine` splits in two. A base class keeps what any machine needs: running, speed, steps, breakpoints, going back, sound, and why it
stopped. One subclass has what is left for a 6502, and a new one is for a PC. **This comes first, by itself, and
every existing test must pass without a change.**

Addresses stay numbers everywhere. Each machine has an `addresses` object that writes and reads them, so a panel asks it and not `hex4`. For a PC the same
byte has many names. Code is written with the segment that is running, the stack with `SS`, and other memory with the
start of its area, as in `A000:0000`. All of them can be typed, as can `ds:0080` and `$` with one number.

| Panel | On a PC |
|---|---|
| Registers, Stack, Calls, Breakpoints, What happens next, Memory | The same panel, for this machine |
| Just ran | Instructions, as a PC has no single cycles to show |
| Code | A window that moves, not a row for everything: 8 MB would be over two million rows |
| Map | The first megabyte by area, and the rest as one |
| Chips | The card, timer and keyboard in words |
| **Requests**, **Files** | New |
| Bus, Variables, Routines, Uses, Source, Look up, and those for the C64's and NES's chips | Not shown |

The code panel starts from what has run and from where the program is, as code on a 386 can't be told from data by looking. Scrolling
up from there needs a guess, which is right again after a few instructions. The panel says so if the guess was wrong.

*Considered: separate components for the PC.* They would be simple at first. But then every improvement to a panel has to be made
twice, and people asked for one debugger.

**The 386 is a second WebAssembly file**, made from its own small crate, `crates/wasm-pc`. In the test it was 336 KB, or 89 KB as downloaded.

### Files on the page

Someone chooses files, a folder, or drops them. They go into a `Drive`, with the limits that it has now. Changed files are kept
until the page is closed or another program starts, and each has a download button. The page says so when a changed one would be lost.

### Keeper's Light

A game that is small enough to read in an evening, about 2,250 lines for MASM with its comments and pictures. It is night. You turn a lighthouse's beam with
the arrow keys. Boats in the light steer for the harbor, and boats in the dark drift toward the rocks. Lamp oil runs
down faster while the beam is narrow and bright. Dawn ends the level.

It shows what its time was known for: a picture drawn in memory and copied in the gap, a sea that moves only by changing
colors, a timer routine of its own, and keys read from port 60h. It draws in mode 13h.

### Names

The project's name and its tool say 6502, which a PC isn't.

| | What changes | What breaks |
|---|---|---|
| **Keep the names** (my pick) | The page's heading says which processor is running: 6502 or 386. The README says that there are two | Nothing. `emu6502 run GAME.EXE` still reads oddly |
| Rename the tool | `emu6502` gets a second name, and the old one stays | Little, but the docs have to explain both |
| Rename everything | Repository, crates and tool | The page's address, as GitHub doesn't forward those, and code that uses the crates |

Part 1 left this for now. I would keep them until part 4, when it is clear whether this is one project or two.

### Checking it

- **The card and the BIOS against DOSBox**, as in part 1. Small programs of ours write to the planes in every way, ask the BIOS for things, and
  save what they find to a file. The files must be the same. DOSBox is GPL, so we compare output and never read its code.
- **Pictures** from our PC are kept and compared, after a person or a DOSBox screenshot has shown that the first is right.
- **Real games.** Two have licenses that allow it and come ready to run, and are downloaded by the script, never committed:
  [stetris](https://github.com/dalf/stetris) (MIT, 283 bytes) and [nasm-tetris](https://github.com/Arkowski24/nasm-tetris) (MIT, 3 KB). Two small
  ones say little about the thousands of others, so a person should try their own too.
- **Speed** in three browsers with the panels showing, by a test like the ones for the C64 and the NES.
- **The C64 and the NES**: their tests stay as they are.

## Risks / Trade-offs

- **Many games will still stop at something missing** → Each says what it was, and most of those are small. The commonest will be sound cards that a
  game insists on, more memory than 640 KB, and 32-bit code.
- **Splitting `Machine` breaks the C64 or the NES** → It is a step of its own with no other change in it.
- **A game that counts on the processor's speed runs wild at 20 million a second** → The page has a choice of speeds with names of real PCs, from
  a 1981 one up, and remembers it for each program.
- **The font lacks a character** → The first task checks, and we draw it.
- **Four pull requests are a lot** → Each works by itself. Stopping after any of them leaves something that is finished.

## Migration Plan

`Pc` is public since part 1 but in no release. The first pull request adds fields and changes when `Stop::Halted` comes. Nothing changes for
those who use the 6502 crates.
