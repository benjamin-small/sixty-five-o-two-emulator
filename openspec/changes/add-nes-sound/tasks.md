# Tasks

Each step starts with a failing test. Each part can land by itself, with its own docs.

## 1. A chip that plays, and a file to hear

- [x] 1.1 Download `apu_mixer` and `volume_tests`, with tests that measure them and fail for now
- [x] 1.2 `Sound` in `crates/machine`, tested with made-up waves: rates, false notes, limit, muting, filters
- [x] 1.3 Pulses, then the triangle, noise and recorded sound, each tested against published descriptions
- [x] 1.4 Mixing, until 1.1's tests pass and all the older ones still do
- [x] 1.5 The chip's latest writes, and pokes that are heard
- [x] 1.6 Going back and copying leave the listener alone, tested with both games
- [ ] 1.7 `emu6502 sound`, tested by reading the WAV file it writes
- [ ] 1.8 Measure speed, natively and on the page slowed four times, and record it here
- [ ] 1.9 Docs: architecture, testing and the command line

**Try it:** save what a cartridge of your own plays, and listen.

## 2. Our own cartridges make sound

- [ ] 2.1 The shared sound routine, tested for its time and for giving a voice back
- [ ] 2.2 Night Train's engine, brakes, doors and chime, tested by what they write and when
- [ ] 2.3 Deep Roots' effects, then a tune in each region's bank, tested the same way
- [ ] 2.4 Both demos still end on their known pictures, and never disturb the one being drawn
- [ ] 2.5 Docs: each game's guide says how its sound works
- [ ] 2.6 A person has listened to all of it

**Try it:** save Night Train's demo, and listen.

## 3. Sound on the page

- [ ] 3.1 JavaScript: samples, rate, muting and voices, tested in Node.js
- [ ] 3.2 Keeping two clocks together, tested without a browser over 20 simulated minutes
- [ ] 3.3 The worklet and the button, tested in three browsers: nothing downloaded or heard before a click
- [ ] 3.4 Speeds, pausing, breakpoints, steps and a hidden page, tested against the design's table
- [ ] 3.5 Ten seconds with no gaps, slowed four times, in all three views
- [ ] 3.6 Docs: JavaScript, README, roadmap, and what the page says is missing
- [ ] 3.7 A person has played both games with sound, on a computer and on a phone

**Try it:** open Night Train, turn sound on, and drag the speed down.

## 4. Seeing it

- [ ] 4.1 Voices and writes in words, tested without a browser
- [ ] 4.2 The Sound panel, tested by keyboard, for screen readers, with less motion and at every size
- [ ] 4.3 `voices` in `emu6502 debug` and the console, tested by the session they share
- [ ] 4.4 The page keeps real speed with the panel open, slowed four times
- [ ] 4.5 Docs: a guide to the sound chip, like the one to cartridges, whose steps a test follows
- [ ] 4.6 The validation commands in `AGENTS.md`, and the full suites
- [ ] 4.7 A person has used the panel to find which routine plays a sound

**Try it:** hear only the triangle in Deep Roots, then walk into another region.
