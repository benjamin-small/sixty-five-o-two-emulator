# Tasks

## 1. The source

- [ ] 1.1 Convert Microsoft's source to `ca65` in `roms/basic`, with its comments, copyright and license
- [ ] 1.2 Check that the original and the converted source build to the same bytes, and record the result in `design.md`
- [ ] 1.3 Split it into files by subject, still building to the same bytes
- [ ] 1.4 Add it to `scripts/build-games.sh` and the check in CI

## 2. On the C64

Each starts with a failing test that types at BASIC and reads the screen.

- [ ] 2.1 Load below `$A000`, start up, and answer `PRINT 2+2`
- [ ] 2.2 Clock, cursor, status and random numbers
- [ ] 2.3 STOP and `CONT`
- [ ] 2.4 `SYS`
- [ ] 2.5 STOP with RESTORE, and `BRK`
- [ ] 2.6 A clear message from `LOAD`, `SAVE`, `VERIFY`, `OPEN` and `CLOSE`
- [ ] 2.7 `WAIT 6502,1` on the C64's screen
- [ ] 2.8 The opening message and the program to run

## 3. Does it work?

- [ ] 3.1 Test every statement and function, with numbers checked to nine digits against known values
- [ ] 3.2 Test errors, full memory, and reclaiming memory from text
- [ ] 3.3 Test line editing with the cursor keys
- [ ] 3.4 Check that nothing but `POKE` and `SYS` changes BASIC's own code
- [ ] 3.5 Compare a session's screen with VICE

## 4. In the project

- [ ] 4.1 Add `controls` to `Program`, and pass it through `crates/wasm`
- [ ] 4.2 List BASIC with its description, names and suggested console commands, and check that they all work
- [ ] 4.3 Start each program on the web page with its own controls
- [ ] 4.4 Typing, Run/Stop and cursor keys on a touch screen
- [ ] 4.5 Reword the C64 prompt's description, and list it after BASIC
- [ ] 4.6 Write `docs/basic.md`: programs to try, what to watch, and the limits
- [ ] 4.7 Write `roms/basic/README.md`: a tour of the source and the list of changes
- [ ] 4.8 Credit it in the README, roadmap, About and the crate's license

## 5. Check it

- [ ] 5.1 Try it in Chromium, Firefox and WebKit, and at phone size
- [ ] 5.2 Run the validation commands in `AGENTS.md`
- [ ] 5.3 A person has typed a program on a real phone
