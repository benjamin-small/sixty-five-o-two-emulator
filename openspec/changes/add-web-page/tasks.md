# Tasks

Each of the three parts is a pull request.

## 1. JavaScript API (first pull request)

- [x] 1.1 `crates/wasm` built with wasm-pack: load, run, step, reset, keys, joysticks, and tests that run in Node.js
- [x] 1.2 Every chip's state as plain objects, in both directions, with a build that fails if a field is missed
- [x] 1.3 Memory, activity counts, disassembly, labels, bundled programs, and where the current instruction began
- [x] 1.4 Breakpoints, reasons for stopping, whole-frame and in-progress pictures, and error messages

## 2. Playable page (first pull request)

- [x] 2.1 `web/ui` in Svelte and TypeScript, with color and type tokens for light and dark
- [x] 2.2 Clock that keeps real speed at any refresh rate, tested without a browser
- [x] 2.3 Screen, keyboard, joystick and touch controls
- [x] 2.4 Play view: register strip, memory strip, speed, pause and stepping
- [x] 2.5 Program picker, own files and ROMs, and notices about missing hardware
- [x] 2.6 About panel with credits, licenses and source links

## 3. Put it online (first pull request)

- [x] 3.1 Browser tests: opens on a moving game, starts on Space, keeps speed when slowed four times, makes no outside requests
- [x] 3.2 CI job for the API, the page and its browser tests
- [x] 3.3 Fix the overlapping animals in Pellet Eater, unless already done
- [x] 3.4 Review screenshots of the page at desktop and phone sizes, light and dark
- [x] 3.5 Publishing workflow, GitHub Pages turned on, and the link in the README's introduction
- [x] 3.6 Update architecture, testing, roadmap and contributing docs, and `AGENTS.md`
- [ ] 3.7 Check by hand in Safari, Firefox and on a real phone, and have a person play a game

## 4. Looking inside (second pull request)

- [ ] 4.1 Views as data, switching, and addresses that restore them
- [ ] 4.2 Processor, code and busiest-routines panels
- [ ] 4.3 Memory map and bytes, with reads, writes and running code told apart
- [ ] 4.4 Bus and stack panels
- [ ] 4.5 Changing registers, flags and memory
- [ ] 4.6 Reduced motion, keyboard use, screen reader names and a flashing check in every view
- [ ] 4.7 Speed check in the Inside view, screenshots for review, and docs

## 5. Console (third pull request)

- [ ] 5.1 Agree the final list of commands
- [ ] 5.2 Load the console when first opened, matching the page's colors
- [ ] 5.3 Commands, names in place of addresses, completion, and structured results
- [ ] 5.4 Shared list of commands and results, tested against both `emu6502 debug` and the console
- [ ] 5.5 Guide to the console with examples from Pellet Eater
