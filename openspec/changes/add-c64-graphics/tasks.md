# Tasks

Each group is a pull request. Each step starts with a failing test, and updates the
documents it makes out of date.

## 1. Bitmaps, rows and borders

- [ ] 1.1 Download VICE's test programs at a pinned version, with a runner that checks
      results and picture checksums. It lists every program that doesn't pass, and why
- [ ] 1.2 Fix the four mistakes in the design, each shown first by a test that fails
- [ ] 1.3 Both bitmap modes, against new pictures from VICE
- [ ] 1.4 Rows forced on any line and opened borders, against new pictures from VICE
- [ ] 1.5 Stop reporting bitmaps as missing. Correct that scenario in `add-c64-core`, and the
      words on the page and in `docs/cli.md`. The bitmap tests report nothing missing
- [ ] 1.6 Try it: a `.prg` of a bitmap picture shows on the page and with
      `emu6502 screen --png`

## 2. Sprites

- [ ] 2.1 Sprites' counters, and the cycles they take, against the cycle-taking test and
      stripes of our own
- [ ] 2.2 Drawing: sizes, colors, order and reuse, against new pictures from VICE
- [ ] 2.3 Touches and their interrupts, against the ten touch programs. Looking doesn't
      clear them, and the debugger knows that reading does
- [ ] 2.4 Changes partway along a line, against VICE's programs. At least 121 of the 157 match
- [ ] 2.5 Every new field in JavaScript, read and changed by the API tests
- [ ] 2.6 Stop reporting sprites as missing, use the new words about sound, and correct the
      scenarios in `add-c64-core` and `add-web-page`. A page test covers a program with
      sprites and one with sound
- [ ] 2.7 Measure speed as in the design, and add the worst case to the page's speed tests
- [ ] 2.8 Try it: a person loads C64 games of their own and notes which work

## 3. Seeing it

- [ ] 3.1 The record of each cycle in a line, checked against our stripes and VICE's
      test of what the chip reads when
- [ ] 3.2 The list of sprites shown, checked with a program that reuses them
- [ ] 3.3 The Sprites panel, with outlines on the screen
- [ ] 3.4 The Line panel, and what the processor waits for in Bus
- [ ] 3.5 Bitmaps and sprites in words in Chips
- [ ] 3.6 Browser tests for both panels: by keyboard, by touch, on a phone, and at real speed
      when slowed four times. Screenshots at every size
- [ ] 3.7 Try it: a guide that steps through one line and watches sprites take their cycles

## 4. Koi Pond, if approved

- [ ] 4.1 The program, built from source like the others, with its names and a guide
- [ ] 4.2 Tests that it reuses sprites, passes behind the reeds, answers the joystick and
      finishes each turn within a picture, and that its picture matches VICE's
- [ ] 4.3 List it, and use it in the guide from 3.7
- [ ] 4.4 Try it: a person has steered the duckling and used both panels on it

## 5. Check it

- [ ] 5.1 README, roadmap, release notes, architecture and testing agree with the result
- [ ] 5.2 The validation commands in `AGENTS.md`, with the full suites and the page
