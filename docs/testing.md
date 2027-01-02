# Testing

## Current coverage

Measured on 2026-12-27: **92.10% line coverage** across the workspace.
Reproduce it with [cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov):

```sh
cargo llvm-cov --workspace --summary-only
```

## What is tested

`cargo test --workspace` runs offline and covers:

- **Every opcode, cycle by cycle.** Ten cases for each of the 256 opcodes,
  sampled from [SingleStepTests](https://github.com/SingleStepTests/65x02)
  (MIT). Each checks the registers, memory, and the address, value and
  direction of every bus cycle.
- **Reset, NMI, IRQ, BRK and RDY.** The public suites leave these out, so the
  tests are written by hand from published descriptions of the chip.
- **Open state.** Registers, flags, memory and the instruction in progress are
  changed between cycles, and the program carries on from the change.
- **The explanations.** Every instruction, addressing mode, flag, register, region of memory and board
  has one, each example in them is run, and each link leads somewhere. For each board, a store with each
  bit the other way shows that the bits said to do something do, and that no others do. The bytes, cycles and flags they are shown with are
  compared with the same sampled cases.
- **Lessons.** Reading one, and a mistake in each kind of line. Every check, on small programs, including one that makes
  the same change as a person would. The table in [Writing a lesson](lessons.md) must have every check there is.
- **The machine library.** Limits, activity counts, and replaying from a saved
  machine.
- **The debugger.** Every reason to pause, conditions, and steps by routine, with
  small programs that try to confuse it: routines that call themselves, drop
  their return address, or are interrupted. It also steps over and out of
  hundreds of calls each in both games and BASIC, and must not change what they do.
- **Going back.** Both games and BASIC run on for 40,000 instructions with keys going
  down and up, then go back past all of it. At every place compared, the whole
  machine and the calls must be exactly as they were. Small programs cover changes
  from outside, limits, lock-ups and stopping partway through an instruction.
- **Telling code from data.** Both games and BASIC are compared, byte by byte, with
  what the assembler knows. At least 99% of the code must be found, and at most 1%
  of the data mistaken for code.
- **The C64's memory, timers, keyboard, joysticks and start-up**, with small
  machine code programs and the bundled ROMs.
- **The C64's picture, pixel by pixel.** Eighteen small programs in
  [`crates/c64/tests/video`](../crates/c64/tests/video) must match the pictures
  the [VICE](https://vice-emu.sourceforge.io/) emulator draws for them. They
  cover every text and bitmap mode, scrolling, borders and how programs open them,
  rows of characters forced on any line, changes made partway across a line, and
  sprites of every size, order and place, used several times down the screen.
  Three of them change colors as fast as they can, which shows to the cycle when the
  processor is paused.
- **The C64's sprites**, also without VICE: how many cycles each group of them takes
  from the processor, what they cover, what they touch and the interrupts that gives,
  and that looking at what has touched doesn't clear it, while a program's read does.
  Changing any of it by hand, at awkward moments, must leave the chip working as before.
- **What the video chip says it did**: each cycle of a line against the wait it caused, and
  each time a sprite was shown, reused ones included.
- **The NES**, with small programs: memory, controllers, copying sprites, and its state
  changed to anything at all without breaking it.
- **The NES's sound chip**, against published descriptions: the pitch and shape of each
  voice, notes that fade, slide or end, and how voices are mixed. Listening for a minute with
  a voice muted must change nothing else. What it says each voice plays must be so, and changing it
  by hand at any moment must leave it working. Whether it sounds right needs a person.
- **The C64's sound chip**, the same way: pitch, the four waves, how notes rise and fade, voices that
  disturb each other, the filter, speech played through the volume, and what programs read back. Muting, going back,
  changing it by hand and what it says each voice plays are tested as for the NES's.
- **The C64's sound chip against VICE.** 25 notes of our own, in
  [`notes.txt`](../crates/c64/tests/notes/notes.txt), are compared with how loud VICE plays each
  of them in every octave. See [Notes from VICE](#notes-from-vice).
- **Collecting sound**, with made-up waves: any rate, limits, muting and filters. A high note must
  add nothing people could hear that wasn't played: all of that is at least 60 dB quieter.
- **Every kind of cartridge**: which bank each write puts where, on all seventeen boards,
  files that can't work, and a breakpoint that waits for one bank.
- **The MMC5**, by listening in on it: banks of every size, each use of its memory, its screens, every line it can
  interrupt at, each way that a picture can end, and all products. Its colors and shapes for each tile, and every side and column of
  its split, are compared dot by dot with what they should be. Its pulses are compared with the console's. Much of that has no public test. So we wrote
  these from [descriptions of the chip](https://www.nesdev.org/wiki/MMC5), and can't be surer than those are. They
  don't say all that the reset button does, so some of that is our decision.
- **The bundled ROMs** are unmodified, by checksum.
- **Pellet Eater's rules**, by playing it with a joystick: moving, scoring,
  each owl's habits, levels, and that it keeps up with the screen. A minute of
  its demo must also end on exactly the picture VICE shows. CI checks that the
  bundled file matches its source. Whether it is fun needs a person.
- **Turnip Patrol's rules**, the same way. It is also checked for finishing every
  turn within one frame, over ten minutes of play and with as much on the screen
  as there can be, and for never drawing where the beam could show it half done.
- **Koi Pond**, the same way. No sprite may change while the beam is on it, nothing in the
  sky may ever flicker, and the reflection may only be shifted between lines. Koi must move a
  pixel at a time unless they are startled, and only the one that was touched may be. The
  busiest turn may take 5,900 cycles, and takes up to 5,634. A minute of it left alone
  must end on VICE's picture. When it was made, so did 12 other moments, from the
  second turn to the 14,000th. Whether it is nice to look at needs a person.
- **Deep Roots' and Night Train's rules**, by playing them with a controller. In
  Deep Roots every seed must be within reach, and what the battery keeps must survive
  being switched off or damaged. In Night Train the timetable must be possible to
  keep, and every part of the picture must begin on its line. Both must finish every
  turn within a picture, and their demos must end on known pictures. Those come from this
  emulator. Another, FCEUX 2.6.5, drew the same ones when they were made. Nobody has tried
  the games on a real NES.
- **Stained Glass**, dot by dot. With the chip's help every tile must have its own glass, and without it each square of
  four the first one's. Its banks must change after one line has been drawn and before the next is read. The story must
  go all the way round, and the organ must play what its source says, in harmony. Whether it is nice to look at and to
  hear needs a person.
- **What those two play**, by what they write to the sound chip and when. Each region's tune must be in
  one key, with voices that stay together, and must play exactly the notes in its source. An effect
  must give its voice back in time, and a tune must never be read from another region's
  bank. The routine they share may take 1,500 cycles of a picture's 29,780, with every
  voice and effect starting at once. It takes up to 1,422. Whether it sounds good needs a person.
- **What our C64 programs play**, the same way. Every effect must be heard at once wherever the
  chip's timers are, play its notes, never slide past the end of the range, and leave its voice silent. The more important of two must get the voice.
  Turnip Patrol's beat must quicken as aliens go. Koi Pond's three voices must stay together, drips
  or not, and its filter must move too little at a time to hear steps. The routine they share may take 400
  cycles of a turn's 19,656, and takes up to 397. Sound may change nothing else: the demos end on the
  same pictures from VICE as before. Whether it sounds good needs a person.
- **BASIC**, by typing at it and reading its answers off the screen: every
  statement, function and kind of mistake, running out of memory, and each program
  in [its guide](basic.md). Typing one long session must end on the picture VICE
  shows. When the source was converted, it was also checked to build to the same
  bytes as Microsoft's original.
- **The 386**, with a sample of every instruction in the suite [below](#the-full-suites), and its
  disassembler over every opcode in it.
- **The 386's protected mode**, with a small program for each rule in Intel's manual: 63 that break one, and must be
  interrupted with the right number and code, and others for what is allowed.
- **The PC and its DOS**, with small programs: loading, typing, files, memory, the date, and stopping for
  what isn't there. Its debugger must pause for the same reasons as the 6502's, on ten pairs of
  matching programs.
- **The PC's hardware.** Programs count timer interrupts at 18.2 and 100 a second, hold two keys at once, halt, and switch
  interrupts off. The same keys at the same ticks must give the same memory and picture.
- **The PC's video card and BIOS, against DOSBox.** [`CARD`](../crates/pc/tests/tools/files/CARD.ASM) prints the registers and colors
  of 13 modes, then writes and reads the card's memory with settings that look random. [`BIOS`](../crates/pc/tests/tools/files/BIOS.ASM)
  asks about 180 things, and after each about the screen adds up the whole picture. Twelve kinds of line may differ, as
  DOSBox doesn't have there what IBM's card does. They are [listed in the test](../crates/pc/tests/tools.rs).
- **What a PC's screen shows**, in ten modes, compared with [pictures](../crates/pc/tests/pictures) that this emulator made itself. So they show
  when something changes, not that it was right to begin with. Claude checked them by eye, and nothing has compared them with a real
  PC or with DOSBox, which only confirms the card's memory, registers and colors.
- **The PC in protected mode.** [Crossing](../roms/crossing), our 32-bit program, must print the same in DOSBox, and so must a program that
  switches address line 20 off and on. Tests step over, into and out of each change of mode, and take every step of it back.
- **Microsoft's DOS tools, against DOSBox.** 18 runs of `SORT`, `FIND`, `MASM`, `LINK` and our own `COUNT` must
  print the same, end with the same code and make the same files. See [DOS programs in DOSBox](#dos-programs-in-dosbox).
- **Keeper's Light**, our DOS game. Tests press its keys, read its variables by name, and check its rules, that it is as fast
  on a slow PC, and that Escape puts everything back. [`LAMP`](../crates/pc/tests/tools/files/LAMP.ASM) is made from the game's
  own files. It plays 4,000 turns and writes down how they go, with checksums of 40 pictures, and must write the same in DOSBox. That
  leaves out words, whose letters each PC has its own shapes for.
- **The command line tool**, by running the real program. That includes writing, assembling, linking and
  running a DOS program, and recorded sessions of debugging [one](../crates/cli/tests/debug-session-dos.txt) and
  [another that changes the mode](../crates/cli/tests/debug-session-crossing.txt).

The JavaScript API and the web page have tests of their own, which need the
tools in [`web/ui`](../web/ui/README.md):

- **The JavaScript API**, in Node.js: every chip's state read and written, bad
  names and values refused, and the C64, NES and PC surviving any number put into them. One loop runs all three.
- **The page's logic**, without a browser: keeping time at any refresh rate,
  keys and touch, speeds, running programs, reading memory back into
  instructions and data with names, variables, calls, the chips in words,
  breakpoints and steps, and changing registers and memory. Typing is tested
  against the real C64 prompt, including fast typing and a page that stalls. For the NES:
  names that depend on the bank, looking at a hidden bank without the game knowing, and
  keeping saved memory, even where the browser won't. For the PC: its keys, its speeds, what the files that someone chose
  are, how a program ended, and changing between it and the other computers.
- **Sound on the page**, without a browser: what made-up speakers are given at every speed, when it
  pauses, steps, goes back, restarts or changes game, and when the browser refuses sound or takes it
  away. A held note must fade within 5 ms with no click, and nothing old may be
  heard late. The page's clock and the sound card's are kept together for twenty made-up minutes.
- **The Sound panel's words and waves**, without a browser: what each voice and each write is said to
  do, and that a steady note stands still.
- **The console's commands**, without a browser. Three sessions, `debug-session.txt`,
  `debug-session-nes.txt` and `debug-session-c64-sound.txt` in `crates/cli/tests`, are run through both `emu6502 debug` and
  the console, and both must give the answers in them.
- **Every lesson, taken without a browser**, with the page's own machine and console. Names, instructions, commands and links
  must exist. No step may be done before someone does it, or by only pressing Resume for 30 seconds, and each must be after its
  commands. A lesson that starts running is taken from ten moments. Setting up a step twice must give the same
  machine. The first lesson is also broken in each of those ways, to see that it is noticed.
- **What the explanations say about the chips of both computers**: each bit in a register's table is changed, and the
  machine has to do something else or read differently. A bit that isn't in the table must change nothing.
  What can't be tried here, such as a tape recorder, is listed in the test. Much of what the text says is
  tried too: where a C64's sprite is at 24 and 50, how long it keeps the processor waiting, which note a number
  on an NES gives, and what clears an interrupt.
- **The explanations on the page**, in the browsers below: by mouse, keyboard and touch, with large
  text and high contrast, after a pane has moved, and without the entries. The list of all of them is
  searched and gone through by keyboard.
- **The first lesson on the page**, in the browsers below: by mouse, by keyboard alone and by touch. Everything a lesson can point to must be there, in the
  page's own words, and not covered. Reloading, the browser's Back, another program in the middle, and hints are tried too.
  Nobody has yet watched a person take it.
- **The page itself**, in Chromium, Firefox and Safari's engine, WebKit, and on
  simulated Android and iPhone screens. It opens on a moving game, starts one
  with Space or a touch, steps, takes your own files, and asks no other site
  for anything. Every view is checked for what it shows, changes made while
  paused, breakpoints and steps, reading and scrolling through all of memory,
  the cartridge's banks as they switch, playing with two fingers at once, use by keyboard alone, names for screen readers, reduced motion, and large
  areas flashing more than three times a second. The guides to
  [debugging](debugging.md), to [sprites](sprites.md) and to sound on [the NES](sound.md) and [the C64](sound-c64.md) are followed step by step. Each view must also keep, for either computer, within
  2% of real speed for ten seconds with the browser slowed down four times, and
  so must watching a byte from the console, having a hundred breakpoints, and a lesson. Both
  must do so with sound on, without a gap, and with the Sound panel open too. The C64's has all three voices
  in the filter. The Sprites and Line panels must too, with as many
  sprites as there can be, in all three browsers. Only Chromium can be slowed down from
  outside, so in the others the test keeps the page busy for longer. A recorder in front of
  the speakers hears what each browser is really given. The console, and the part that plays
  sound, are checked for being downloaded only when asked for, too. So is the PC. DOS programs are opened as single files,
  several, a folder and by dropping them, typed at, ended, and asked for the files they saved. Keeper's Light is played with
  a keyboard and by touch, and has to keep within 2% of the PC's usual speed in all three browsers, on a computer that isn't slowed down. CI skips the slowing down, as its
  computers are slow enough, and runs the PC at a 386's speed, in the JavaScript tests too. It also skips listening in Firefox, which plays nothing without a sound card, and the
  speed of the Sprites and Line panels and of the PC in WebKit. Without a graphics card, that can't always keep up
  even with both closed. So run those on a computer of your own if you change them.

How it sounds, a real phone, and whether the page is pleasant to use, need a person.

To add or change a video test program, edit its source and run
`./scripts/vice/make-references.sh`. Add names to retake only some, as in
`make-references.sh basic`. It needs Docker, and runs VICE and an
assembler in a container. Do the same after changing how a game plays.
Now and then VICE runs one of the timing programs a cycle out, so if a picture
you didn't mean to change does change, run it again.

`./scripts/vice/make-checksums.sh` does the same for VICE's own test programs, below. It
only fills in the ones marked `picture` in `programs.txt`. Never retake a picture or
a checksum to make a test pass.

### Notes from VICE

`./scripts/vice/measure-notes.sh` plays our notes in VICE and writes how loud each is to
[`vice.txt`](../crates/c64/tests/notes/vice.txt). It takes about 15 seconds, and also needs Docker. Give it a folder to keep the
recordings and listen to them. Run it after adding or changing a note, never to make a test pass. We only run
VICE. Its code is under the GPL, and we don't read or copy it.

### DOS programs in DOSBox

`./scripts/dosbox/make-references.sh` runs the cases in
[`cases.txt`](../crates/pc/tests/tools/cases.txt) in DOSBox 0.74-3 and keeps what came out. It takes a few
seconds, and needs Docker. Run it after adding a case or changing `roms/dos`, `roms/keepers-light` or `roms/crossing`, never to
make a test pass. We only run DOSBox. Its code is under the GPL, and we don't read or copy it.

One thing is left out of the comparison: how much memory MASM says is free, as that depends on what
else is loaded. `DEBUG` isn't compared at all. In this version of DOSBox it prints only zeros and never ends.
Its session was checked by hand against what each command should do.

## The full suites

These run in CI on every pull request. To run them yourself, download about
2.6 GB of test data once:

```sh
./scripts/fetch-test-suites.sh
cargo test --release -p emu6502-cpu --test full_suites -- --ignored
cargo test --release -p emu6502-facts --test measured -- --ignored
cargo test --release -p emu6502-c64 --test lorenz -- --ignored
cargo test --release -p emu6502-c64 --test vice -- --ignored
cargo test --release -p emu6502-c64 --test vice_sound -- --ignored
cargo test --release -p emu6502-nes --test suites -- --ignored
cargo test --release -p emu6502-x86 --test suite every_case -- --ignored
cargo test --release -p emu6502-x86 --test test386 -- --ignored
```

- **SingleStepTests, NMOS 6502:** all 2,560,000 cases pass. There are no
  exclusions. A few undocumented opcodes (ANE and LXA) vary between real
  chips; we use the same constant the suite does.
  The NES's processor has a set of its own, as it can't add in decimal, and passes all
  2,560,000 of those too.
- **The same cases, for the explanations:** what each instruction is said to take and to
  change is exactly what happens in its 10,000 cases, no more and no less.
- **[Klaus Dormann's functional test](https://github.com/Klaus2m5/6502_65C02_functional_tests):**
  passes. It is GPL licensed, so it is downloaded and never committed.
- **Wolfgang Lorenz's C64 suite:** all 24 programs we use pass. They cover the
  timers, their interrupts, memory banking and the processor's timing. The
  suite was written for Commodore's ROMs, which we can't include. Four programs
  (`mmu`, `mmufetch`, `cia2ta` and `cia2tb`) depend on a few bytes in them, so
  the test puts stand-ins at those addresses in its own copy of the Open ROMs.
  We leave out the programs for newer chips and other machines, and the ones
  that test single instructions, which SingleStepTests already covers.
- **VICE's test programs for the C64's video chip:** 144 of the 157 that can run here
  match what VICE does with them. They have no license, so they are downloaded and never
  committed. Some report a result. For the rest we compare the picture with a checksum
  of the one VICE draws, in
  [`programs.txt`](../crates/c64/tests/vice/programs.txt). VICE takes a slightly
  different time to start a program each time, and a few then draw something else, so
  those have several checksums. VICE also shows a line only once it is finished, so
  if a program ends partway along one, we compare that line with the picture before. The
  other 13 are listed in
  [the test](../crates/c64/tests/vice.rs), which also fails if one of them starts to
  match:
  - 8 use the light pen, which we don't have. Four test it, and four use it to find out
    where the beam is, so what they draw is in the wrong place: by 146 pixels in the one
    about sprites, and 19,000 or more in the others. With a rough light pen, tried once and
    not kept, six of the eight matched.
  - 4 change mode partway through a character, and differ by 4 pixels, or 174 in the one
    that does it all over the screen.
  - 1 changes where characters come from partway through one, and differs by 531 pixels.
- **VICE's test programs for the C64's sound chip:** 100 of 102 pass. They check themselves, by reading
  the third voice back: its waves, noise, how notes rise and fade, and what is left on the chip's wires. We emulate the
  older chip, the 6581, and the two that don't pass, `scan` and `simple` in `noiselfsrinit`, are about how the newer one starts.
  They have no license either, so they are downloaded and never committed.
- **Two waves at once, against recordings.** Two of those programs come with recordings of real chips, a
  number for each of a wave's 4,096 steps. All four plain waves match exactly. When a program asks for two or
  three at once, they pull on each other inside the chip, which no short rule gives exactly. Ours is the same in
  at least 96.6% of the steps, and off by up to 1 of 256 on average.
- **Test programs for the NES**, by Shay Green and others, from the
  [nes-test-roms](https://github.com/christopherpow/nes-test-roms) collection. They cover
  the timing of the processor, the video chip and the sound chip, interrupts, and the MMC3's line
  counter. They have no license, so they are downloaded and never committed. We use 117 of
  the collection's programs for this, and all but three must pass. Those three are left
  out: one expects the colors its author's own console started with, one tests an
  instruction that differs between chips, and one is for a later MMC3 that counts
  differently.
- **Two more from that collection, for how sound is mixed.** Shay Green's `apu_mixer` plays a voice
  against its exact opposite, which leaves silence if both are mixed as in a real NES. For
  three of its programs, what is left must be under 3% of a beep. It is 1.3 to 1.7%. The fourth is for
  listening to. Damian Yerrick's `volume_tests` plays twelve tones, whose loudness is
  compared with a recording of a real NES that comes with it. Once the average difference is
  taken away, each must be within 2 dB, and the furthest is 1.6. That program has the zlib license, but the recording may not, so only
  measurements of it are here.
- **[Holy Mapperel](https://github.com/pinobatch/holy-mapperel)** (zlib license), which was
  written to check newly made cartridges, on 33 combinations of board and size. It has none for
  NINA-001, Camerica, DxROM, TQROM or the MMC5. Those are only tested against descriptions of them, but for the last.
- **Three programs for the MMC5** from nes-test-roms: `exram`, `mmc5test` and `mmc5test_v2`. They say nothing about
  whether they passed, and only draw. So a person compared what they draw with what their source says they should, and
  the tests have a checksum of each picture. None of them uses the split or the sound, which have no public test that we
  know of.

- **[SingleStepTests, 386](https://github.com/SingleStepTests/80386):** 1,758,671 cases recorded from a real chip in the mode that
  every PC starts in. Each checks the registers, flags and memory after one instruction. Flags that Intel leaves undefined aren't
  compared. All pass but 29 that we leave out, which are listed in [the test](../crates/x86/tests/suite.rs):
  - 6 read ports where the board that held the chip had devices of its own.
  - 4 are repeated instructions that overwrite themselves. The chip goes on with the copy it had fetched.
  - 9 are divisions with `IDIV` where the answer doesn't fit in a byte, and the chip misses that.
  - 10 divide by zero with `AAM`, which leaves flags in memory that Intel doesn't define.

  The suite has nothing about protected mode.
- **[test386.asm](https://github.com/barotto/test386.asm)** (GPL), a program that takes the place of a PC's BIOS and tests protected
  mode: segments, rings, gates, pages and their errors. The script downloads its source, and builds it with NASM if you have that, or else in
  a container with Docker. All of its tests pass but the one of virtual 8086 mode, which isn't emulated, so our test skips it.
  The 44,926 lines that it prints at the end are the same as in the reference that comes with it.
- **Two free games for DOS**, [stetris](https://github.com/dalf/stetris) and [nasm-tetris](https://github.com/Arkowski24/nasm-tetris) (both
  MIT). One is in text and one in graphics. Each runs for ten seconds of its own time with keys pressed, and must keep moving.
- **The free first episode of *DOOM* 1.9**, a 32-bit game from 1995 with the extender DOS/4GW in it. It comes as a DOS program that unpacks
  itself, and our PC runs that first. Its title must be the picture in the game's own data, dot for dot, and its demo must play for ten
  seconds. The debugger must pause where the game begins, name the game's own instruction for each read of its data, and go back
  to the start through all of it. The title must also show with **[DOS/32A](https://dos32a.narechk.net)** in the place of DOS/4GW.
- **A tool that comes with DOS/32A**, which must print what it does in DOSBox. Only its first line differs, as our PC has no mouse.

On Windows, run the script from Git Bash.

### What protected mode was not checked against

**No real chip.** Nobody has published recordings of one in protected mode, as far as we know, and test386.asm was made
for emulators and, by its own words, never tried on real hardware. So what we have is Intel's manual, read by us and by its
author. Where both got something wrong, no test here would notice. *DOOM* and two extenders run, which would show a large
mistake. But they use only a part: no pages, no outer rings and no tasks.

## Speed

A real C64 runs about 985,000 cycles per second. Measured on 2026-12-27 on an
Apple silicon Mac:

| Build | Recording activity | Not recording |
|---|---|---|
| Native | 184 times a real C64 | 208 times |
| WebAssembly, in Node.js | 106 times | 158 times |

That is the flat machine. The whole C64, which also runs its chips and draws, on
2026-12-29 while the computer was busy with other work:

| Build | Recording activity | Not recording |
|---|---|---|
| Native, at the BASIC prompt | 18 times a real C64 | 18 times |
| WebAssembly, in Node.js, Pellet Eater | 12 times | 12.5 times |
| The same with sound on | 11 times | not measured |
| The same with three voices through the filter | 8.5 times | not measured |
| Koi Pond, with sound off | 11 times | 11 times |
| A bitmap and 8 sprites on almost every line, the most it can be asked to draw | 8 times | 8 times |

The sound chip's voices run whether anyone listens or not, as programs can read one of them. That
takes about a third of the time. The page's speed tests include the slowest two, on a processor
slowed four times.

A real NES runs about 1,790,000 cycles a second. Measured on 2026-12-29:

| Build | Sound off | Four voices | The worst a program could ask for |
|---|---|---|---|
| Native | 11 times a real NES | 10 times | 8.5 times |
| WebAssembly, in Node.js | 8.7 times | 7.4 times | 6.1 times |

A PC has no fixed speed. Measured on 2026-12-31 on the same Mac, busy with other work, in millions of
instructions a second. The program draws a map and moves units, as a game would:

| Where | With the debugger, a breakpoint and going back | Without |
|---|---|---|
| Native | 92 | not measured |
| Chromium | 73 | 61 to 86 |
| Safari's engine, WebKit | 61 to 64 | 88 to 91 |
| Firefox | 37 to 43 | 54 to 60 |

The goal was 60 in every browser, and Firefox falls short of it. The largest DOS games seem to need about 20.

With the video card, the timer and the keyboard, the first column was 76 to 81 natively, 60 in Chromium, 45 in Firefox and 36 in
WebKit, measured later on 2026-12-31 on the same busy Mac. So WebKit now falls short of 60 as well.

The WebAssembly figures come from a throwaway harness. For the native ones:

```sh
cargo run --release -p emu6502-machine --example speed
cargo run --release -p emu6502-c64 --example speed
cargo test --release -p emu6502-nes --test speed -- --ignored --nocapture
```
