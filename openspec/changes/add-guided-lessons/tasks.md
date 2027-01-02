# Tasks

Each step starts with a failing test. Parts 1 and 2 are one pull request, as nobody could try the first by
itself. Parts 3 and 4 are one each. All have their own docs.

## 1. Lessons in the library

- [x] 1.1 `crates/lessons`: read a lesson from text, all of it public. Tested with small lessons, and with mistakes that must name their line
- [x] 1.2 Every check in the design's table, tested on the flat machine with small programs, and `bank at` with a made-up machine that switches banks
- [x] 1.3 `by hand`: a test where the program makes the same change, while running and paused
- [x] 1.4 The same in the JavaScript API, tested in Node.js. `cargo build --target wasm32-unknown-unknown` passes with the new crate, in CI and `AGENTS.md` too
- [x] 1.5 `frame` in `emu6502 debug` and the console, checked by the sessions that both run. `speed` in the console
- [x] 1.6 `stop-a-game.md`, from the design, and `web/ui/tests/lessons.test.ts`, which plays every lesson as the design says. Break the lesson in each of those ways once, to see the test fail
- [x] 1.7 Docs: `docs/lessons.md` on writing one, with every line and check, plus architecture, testing, console, command line and JavaScript. A test compares its table with the checks there are
- [ ] 1.8 The validation commands in `AGENTS.md`

**Try it:** change a word in `crates/lessons/text/stop-a-game.md`, such as `read_controls`, run `pnpm run api` in `web/ui`, and then `pnpm test lessons`.

## 2. The first lesson on the page

- [x] 2.1 One list of the names lessons can point to, with a test that each is in the views it should be in, in all three browsers
- [x] 2.2 Point and Show a name: into view, marked, and not covered, tested at every size
- [x] 2.3 The lesson's text: one step at a time, what happened once it is done, names and bold words as buttons. No HTML from a lesson is ever used, which a test tries
- [x] 2.4 Set up a step, with a saved game left alone. Tested after breaking the program, opening another, and in the middle of a step over
- [x] 2.5 Hints, **Show me** and **Next**
- [x] 2.6 The lesson and step in the address: reloading, sharing, Back in the browser, and addresses from before
- [x] 2.7 **Learn**, the list, and what was finished, also in a browser that keeps nothing
- [x] 2.8 A browser test that takes lesson 1 by mouse, once by keyboard alone, and once by touch at phone size. Names for screen readers, less motion, light and dark
- [ ] 2.9 Real speed with a lesson open, slowed four times
- [x] 2.10 Docs: `web/ui/README.md`, README and roadmap
- [ ] 2.11 The validation commands in `AGENTS.md`
- [ ] 2.12 Three people who have never seen the project take lesson 1. What stopped them is fixed, or written down

**Try it:** open the page, press **Learn**, and take the first lesson. Then break something on purpose.

## 3. Memory, decisions and routines

- [ ] 3.1 `change-what-it-remembers.md`, played by the tests, with a browser test that follows it
- [ ] 3.2 `make-one-decision.md`, the same
- [ ] 3.3 `there-and-back.md`, the same
- [ ] 3.4 Each ends with what to do next, and a link to the guide that says more. A test checks every link
- [ ] 3.5 The validation commands in `AGENTS.md`
- [ ] 3.6 Someone who doesn't program takes all four in order

**Try it:** take lesson 2, and score 640 for nothing.

## 4. A cartridge

- [ ] 4.1 `swap-the-world.md`, played by the tests, with a browser test that follows it
- [ ] 4.2 The steps in `docs/cartridges.md` that it covers become a link to it. The rest of the guide still makes sense by itself
- [ ] 4.3 The other guides link to the lessons that go with them, and the roadmap says what comes next
- [ ] 4.4 The validation commands in `AGENTS.md`
- [ ] 4.5 A person has taken it on a phone

**Try it:** take lesson 5, and see where the mole ends up.
