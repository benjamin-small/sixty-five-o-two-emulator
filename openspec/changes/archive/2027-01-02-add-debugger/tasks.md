# Tasks

Each step starts with a failing test.

## 1. First pull request: pausing and stepping

- [x] 1.1 A `Debugger` in `crates/machine` with breakpoints for run, read, written and changed, over ranges, that can be switched off and count
- [x] 1.2 Conditions, and reading them from text
- [x] 1.3 The record of calls, checked against thousands of calls in both games and BASIC
- [x] 1.4 Step over, step out and run to, including routines that call themselves, interrupts, and BASIC's tricks
- [x] 1.5 The same in `emu6502 debug`, with help and `docs/cli.md`
- [x] 1.6 The same in the JavaScript API, replacing the watching the page does itself
- [x] 1.7 Tabs in a card of `views.ts`
- [x] 1.8 Breakpoints beside the code, by mouse, touch and keyboard
- [x] 1.9 The list of breakpoints, with a form to add one
- [x] 1.10 Step over, step out and run to here, on the page and in the console
- [x] 1.11 The slowed-down speed test passes with many breakpoints

## 2. Second pull request: reading everything

- [x] 2.1 Record which names are code when building our programs
- [x] 2.2 The map of code, scored against the assembler's own answers: at least 99% of code found and at most 1% of data mistaken
- [x] 2.3 The code list through all of memory: scrolling, Follow, go to, following a jump, and back
- [x] 2.4 Data as bytes and characters
- [x] 2.5 Variables
- [x] 2.6 Calls, history and the raw stack
- [x] 2.7 The chips in words
- [x] 2.8 The new layouts, on wide screens and phones, light and dark
- [x] 2.9 A guide to debugging on the page, following one bug from start to finish

## 3. Third pull request: going back

- [x] 3.1 Copies in the library: every second, after every key and edit, with a limit
- [x] 3.2 Step back, compared with the whole state of a machine that was never moved
- [x] 3.3 The same in the command line, the JavaScript API, the console and the page
- [x] 3.4 The slowed-down speed test passes while copies are kept, and memory stays within the limit

## 4. A pull request of its own: keys, and the controls at the top

- [x] 4.1 Keys that work anywhere, letters that work in the code, and a list of them
- [x] 4.2 The controls at the top of every view, but under the screen on a phone

## 5. Check each one

- [x] 5.1 Run the validation commands in `AGENTS.md`
- [ ] 5.2 Look at both views in every browser, at phone size, and with a screen reader's names
- [ ] 5.3 A person has found something out with it
