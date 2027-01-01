# Tasks

Each step starts with a failing test, and brings its own docs. Each group from 1 to 4 ends with the checks in
`AGENTS.md` and a pull request.

## 1. The hardware

- [x] 1.1 `scripts/make-font.sh` takes 256 characters in both sizes from Unscii 2.0, pinned by checksum. A test
  finds a shape for each, and `docs/dos.md` names the source and license
- [x] 1.2 Test programs for the card and the BIOS, and what DOSBox does with them, as `scripts/dosbox` does now
- [x] 1.3 The interrupt controller and the timer. Tests for 18.2 and 100 Hz, for interrupts switched off or
  masked, and that two runs are the same
- [x] 1.4 Halting and waiting jump to the next interrupt. Tests that time passes, and that `Stop::Halted` is
  left for when nothing can wake it
- [x] 1.5 The card's memory: four planes, each way to read and write, and mode X. The same as DOSBox's results
- [x] 1.6 The picture: every mode in the spec, colors, start, row width, cursor and blinking. Compared with kept pictures. Ten are kept, as modes 0, 2 and 5
  look like 1, 3 and 4 here. They are this emulator's own, looked at by Claude and not compared with DOSBox's screen
- [x] 1.7 Keys: down, up, port 60h, characters, shift keys, and the room for 15. Tests with a routine of the
  program's own and without
- [x] 1.8 The BIOS requests in the design, and its notes at segment 40h. The same as DOSBox's results, and a test that
  `docs/dos.md` lists each. Part 1's test that a mouse request stops moves to `INT 67h`
- [x] 1.9 DOS prints to the screen and reads from the keyboard. Everything part 1 tests still passes unchanged, but for names
  and setup: `press(b"…")` is now `type_text` and its queue `typed`, as `press` is for keys, and tests that ask DOS one thing mask the timer
- [x] 1.10 Going back over a change of mode, a key and a timer interrupt. Matching tests as in part 1
- [x] 1.11 `emu6502 screen` with `--seconds`, `--keys`, `--png` and `--folder`, and the note from `run`. Tests on
  a program for each, and `docs/cli.md`
- [x] 1.12 The two free games start and play for ten seconds with keys pressed, in the full suites that CI downloads
- [x] 1.13 Measure the speed again in three browsers, and record it here. In millions of instructions a second, with a
  breakpoint and going back, on a busy Mac on 2026-12-31: Chromium 60, Firefox 45, WebKit 36, native 76 to 81

## 2. Keeper's Light

- [x] 2.1 The busiest night first: sea, beam, boats and rocks, at 35 pictures a second or more on a PC of 5 million
  instructions a second. Measured before any rules are written: 350 pictures in ten seconds. A test keeps it so
- [x] 2.2 The rules, with tests that press keys and look at the game's memory: light, drift, oil, harbor, rocks and dawn
- [x] 2.3 A title, a score, levels, and a demo until a key is pressed
- [x] 2.4 Escape puts everything back. Tested by looking at the timer, both entries and the mode
- [x] 2.5 `scripts/build-dos.sh` builds it, and a test builds it again and compares the bytes
- [x] 2.6 It runs the same in DOSBox. `roms/keepers-light/README.md` is a guide to reading it, with a picture. The rules and
  pictures are compared by a program made from its files, `LAMP`. The game itself was run there once by hand, up to a night and
  back to DOS. DOSBox had no keyboard, so its keyboard routine was only tested in our PC

## 3. The page plays

- [x] 3.1 Split `Machine`, with no other change. Every existing unit and browser test passes without being edited
- [x] 3.2 `crates/wasm-pc` with `Pc`: run, step, go back, breakpoints, registers, memory, picture, keys, files and requests.
  Tests in Node, among them one loop that runs all three machines
- [x] 3.3 The page fetches it when a DOS program is picked. A browser test finds no request for it before that
- [x] 3.4 The screen in every size a mode has, with dots as wide as they were on a real screen
- [x] 3.5 Keys, releasing them when the focus goes, touch controls for Keeper's Light, and touch typing. Browser tests for each
- [x] 3.6 Speeds with names, remembered for each program
- [x] 3.7 Choosing files, a folder and dropping, which program to start, and what was left out. Browser tests for each
- [x] 3.8 What the page says at the end of a program, at a request that isn't there, and for Windows and 32-bit programs
- [x] 3.9 The list of files with downloads
- [x] 3.10 A speed test in three browsers, for the spec's real time. By hand on a phone, if there is one (there wasn't: 4.13 has a person try it)
- [x] 3.11 CI builds both WebAssembly files, and so does the page's workflow. `README.md` and the roadmap

## 4. The page debugs

- [ ] 4.1 `addresses` for each machine, and panels that ask it. The C64's and NES's tests pass without being edited
- [ ] 4.2 Registers, flags and segments, which can be changed while paused
- [ ] 4.3 The code panel's moving window, breakpoints beside it, and going to an address
- [ ] 4.4 Memory, stack, calls, breakpoints with conditions, and stepping by routine and back
- [ ] 4.5 What happens next, and what just ran
- [ ] 4.6 Map, and chips in words
- [ ] 4.7 Requests, and stopping at one
- [ ] 4.8 Layouts for a PC in Split and Inside. Someone's own arrangement for the other computers survives a visit to a PC
- [ ] 4.9 The console's commands, and what those say that a PC has no use for
- [ ] 4.10 The page's heading names the processor that runs
- [ ] 4.11 The speed test again with Inside showing. Screenshots reviewed at three sizes
- [ ] 4.12 `docs/dos.md` has a guide: stop Keeper's Light at the moment a boat turns, and find out why
- [ ] 4.13 A person plays Keeper's Light and a game of their own, on a phone too, and debugs one
