# Proposal

## Why

`emu6502` runs DOS programs that print text. Nearly every game does more: it draws, reads the
keyboard as keys go down and up, and keeps time by a timer. And the PC isn't on the web page, which is
the app that matters most.

This is the second of five parts on the way to loading a game as large as *Warcraft II* and taking it
apart. When it is done, someone can open **a small DOS game on the page, play it, and stop it to see how it
works**.

## What Changes

- The PC gets a **screen**: text, and the graphics of CGA, EGA and VGA cards up to 640 by 480 in 16 colors
  and 320 by 200 in 256, with the tricks that games play on them.
- It gets a **keyboard and a timer**, which interrupt the program as they do on a real PC.
- The **BIOS** does what programs ask of it for the screen, keyboard and clock. As now, a request
  that we don't know stops the program and is named.
- `emu6502 screen` shows a DOS program's screen as text or saves it as a picture, and can press keys first.
- The **page runs DOS programs**: its own, and files that people choose, with the other files a program needs.
  They stay in the browser. Files that a program changes can be downloaded.
- **Inside and Split become a PC debugger** when a PC runs: 32-bit registers, addresses as
  `segment:offset`, code, memory, stack, calls, breakpoints, what happens next, and stepping back. Two new panels show
  what the program asked of DOS and the BIOS, and its files.
- **A small game of our own**, *Keeper's Light*, written to be read, and built with Microsoft's assembler in
  our emulator. You keep a lighthouse, and turn its beam to bring boats home.
- JavaScript gets a `Pc` class with the same names as `C64` and `Nes` have.

### In four pull requests

Each works by itself, and is reviewed and merged before the next.

| | Result |
|---|---|
| 1. The hardware | Screen, keyboard, timer and BIOS, in the library and `emu6502 screen` |
| 2. The game | Keeper's Light, playable in DOSBox and tested in our PC |
| 3. The page plays | DOS programs on the page, with keys, touch and files |
| 4. The page debugs | The PC's panels in Split and Inside, and the console |

### Out of scope

- **Sound**, even the PC's own speaker. A game that looks for a sound card finds none. Part 4.
- The mouse and joystick, and Super VGA. Part 4.
- 32-bit programs, such as those that bring DOS/4GW. Part 3.
- Finding and naming a program's routines and variables by itself, a graph of a routine, and source beside
  the code. Part 5. You can still name an address yourself.
- Explaining 386 instructions when someone points at them. It needs a few hundred new entries, so a
  change of its own.
- Folders inside folders, zip files, and programs that start other programs.
- Exact speed. A PC has no one speed, and ours counts instructions, not cycles.

## Capabilities

### New Capabilities

- `pc-video`: what a program can show, and how.
- `pc-hardware`: the keyboard, the timer and interrupts.
- `web-pc`: DOS programs on the page, and debugging them there.

### Modified Capabilities

- `dos-pc`: the BIOS's requests for screen, keyboard and clock.
- `cli`: `screen` takes DOS programs.
- `javascript-api`: a PC in JavaScript.
- `bundled-roms`: a DOS game of our own.

## Impact

- `crates/pc` grows a video card, a keyboard, a timer and an interrupt controller. `Pc` gets new public
  fields, and programs that waited forever now go on, so version 0.4.
- `crates/wasm` gets `Pc`. It is built as a second file, about 90 KB to download, that the page fetches only when
  someone picks a DOS program.
- `web/ui`: the class that runs a machine is split in two, one half shared. The C64 and the NES must look
  and work as they do now, and their tests don't change.
- `crates/cpu`, `crates/machine`, `crates/c64`, `crates/nes` and `crates/facts` don't change.
- New in the repository: a font, from [Unscii](http://viznut.fi/unscii/), which is in the public domain.
- To download while building: that font (208 KB), and two small games to test with, which are never committed. The
  design lists them.
