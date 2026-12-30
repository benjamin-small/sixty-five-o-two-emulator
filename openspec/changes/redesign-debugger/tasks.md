# Tasks

Each step starts with a failing test.

## 1. First pull request: the new window

- [x] 1.1 In `crates/machine`: what the next instruction will do, checked against what it then does, for every instruction and with interrupts
- [x] 1.2 The same in the JavaScript API, `emu6502 debug` and the console, as `next`
- [ ] 1.3 Views made of rows and columns, with one column on phones as now
- [ ] 1.4 Inside and Split as one window: every button there is now in one row, or two if it is narrow, panes edge to edge, and the line at the bottom
- [ ] 1.5 The strip of memory
- [ ] 1.6 Code: colors, names on their own lines, arrows, and notes at the end
- [ ] 1.7 The line about the next instruction, in words, for every kind of instruction, and about each cycle partway through one
- [ ] 1.8 Registers with what changed, the stack with its return addresses named, calls, and what just ran
- [ ] 1.9 Memory with 16 bytes to a row and their characters
- [ ] 1.10 Every panel that was there still is, on both computers
- [ ] 1.11 The slowed-down speed test passes in every view

## 2. Second pull request: source, and what uses what

- [ ] 2.1 `build-games.sh` writes the map of lines, and CI checks it. Every instruction has a line
- [ ] 2.2 Source in `crates/roms`, for one program at a time, without making the WebAssembly file larger
- [ ] 2.3 The Source pane, in step with the code both ways, and marked where memory has changed
- [ ] 2.4 `source` in `emu6502 debug` and the console
- [ ] 2.5 In `crates/machine`: what uses an address, checked against every write to a variable in our games
- [ ] 2.6 The same in the JavaScript API, `emu6502 debug` and the console, as `uses`
- [ ] 2.7 "Used by" beside names, the list for `X`, and Used here
- [ ] 2.8 Routines under their files, with how busy each is
- [ ] 2.9 Lighting up a name or line everywhere
- [ ] 2.10 Escape goes back, then to the processor

## 3. Third pull request: the graph

- [ ] 3.1 In `crates/machine`: a routine's blocks and how they join, for every routine of ours
- [ ] 3.2 The same in the JavaScript API, `emu6502 debug` and the console, as `blocks`
- [ ] 3.3 Drawing it, tested on every routine: no box over another, and every line drawn
- [ ] 3.4 The Graph tab, by mouse, touch and keyboard, with the current block marked
- [ ] 3.5 Breakpoints and the current line, the same as in the code

## 4. Fourth pull request: names and comments of your own

- [ ] 4.1 Naming and commenting in the code, the graph and the variables, kept for each file
- [ ] 4.2 Saving them to a text file and opening one
- [ ] 4.3 `name` and `note` in `emu6502 debug` and the console, and `--names` to read a file
- [ ] 4.4 Names for one bank of a cartridge

## 5. For each pull request

- [ ] 5.1 Update `docs/debugging.md` with a new picture, the list of keys, `docs/console.md`, `docs/cli.md` and `docs/architecture.md`
- [ ] 5.2 Run the validation commands in `AGENTS.md`
- [ ] 5.3 Look at Inside and Split in every browser, light and dark, at 1024, 1280 and 1600 wide, at phone size, and with a screen reader's names
- [ ] 5.4 A person has found something out with it
