# Tasks

Groups 1 to 6 are the first pull request. Groups 7 to 9 are the second.

## 1. Memory and start-up

- [x] 1.1 `crates/roms` with the Open ROMs system, BASIC and character ROMs, their license, source commit and a checksum test
- [x] 1.2 `crates/c64` with RAM, banking, color memory, side-effect-free `peek` and `poke`, and named memory areas that follow the banking
- [x] 1.3 Fixed tick order joining the chips to the processor's IRQ, NMI and RDY lines

## 2. Timers and input

- [x] 2.1 Timer chip: both timers, reload and one-shot, chaining, interrupts, and the time-of-day clock
- [x] 2.2 Keyboard, both joysticks and RESTORE
- [x] 2.3 Download the Lorenz timer programs at a pinned version and run them in CI, listing any exclusions

## 3. Video

- [x] 3.1 Line and cycle counting, line interrupt, and the paused cycles on lines that fetch characters
- [x] 3.2 Standard, multicolor and extended color text, borders and scrolling, 8 pixels per cycle
- [x] 3.3 Small video test programs, reference pictures from VICE, and a comparison test

## 4. Whole machine

- [x] 4.1 Boot the bundled ROMs to a prompt and type on it
- [x] 4.2 `.prg` loading, including programs that start with a BASIC line
- [x] 4.3 Record of unsupported hardware used
- [x] 4.4 `screen` and `run_frame` on the `Machine` interface

## 5. Command line tool

- [x] 5.1 `--machine c64` and ROM options for `run`, `trace` and `debug`
- [x] 5.2 `screen` command with text and PNG output
- [x] 5.3 Update `docs/cli.md`

## 6. Check the hardware

- [x] 6.1 Speed with recording on, native and in WebAssembly: at least 10 times a real C64 in WebAssembly
- [x] 6.2 Library crates build for wasm32 and tests pass on Linux, macOS and Windows
- [x] 6.3 Update architecture, testing and roadmap docs, including what we learned about BASIC

## 7. Pellet Eater: the game

- [x] 7.1 Build script using `ca65`, and a CI check that the bundled file matches its source
- [x] 7.2 Maze, custom characters and smooth movement
- [x] 7.3 Pellets, cheeks, nest and scoring
- [x] 7.4 Owls, lives, levels and game over
- [x] 7.5 Demo mode

## 8. Pellet Eater: in the project

- [x] 8.1 List it in `crates/roms` with its description and labels
- [x] 8.2 Tests that play scripted games and check each rule in the spec
- [x] 8.3 A guide to the source for people learning assembly

## 9. Check the game

- [x] 9.1 Runs the same in VICE as here
- [ ] 9.2 Screenshots for review, and a person has played it
- [x] 9.3 Compare its look with well-known maze games to confirm it is clearly its own
