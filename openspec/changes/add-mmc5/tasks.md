# Tasks

Each step starts with a failing test.

## 1. First pull request: banks, screens and lines

- [x] 1.1 The cartridge hears each cycle, reads, writes from `$5000` up, and what programs tell the video chip, with
      every test and picture we have unchanged, and measured to be about as fast
- [x] 1.2 Banks of the program in all four sizes, memory among them, and its protection
- [x] 1.3 Files: 64 KB of memory for the older format, what the file says for the newer, and saving it
- [x] 1.4 Banks of shapes in all four sizes, in two sets, and `background_windows()`. `mmc5test_v2` with a checksum
      of each picture that a person has looked at
- [x] 1.5 The chip's memory in each of its four uses, as a screen, as data and as code, with `exram`. Fill mode
- [x] 1.6 The line counter, with `mmc5test` and our own cartridges: every line, no move between pictures, and each way a count
      ends. Break each on purpose to see its test fail
- [x] 1.7 The multiplier, all pairs
- [x] 1.8 The reset button, switching off and on, and going back in time
- [x] 1.9 JavaScript, `emu6502 cartridge` and `banks`, and the Cartridge and Tiles panels
- [x] 1.10 An explanation for each register in this part

## 2. Second pull request: what other games use

- [x] 2.1 Colors and shapes for each tile
- [x] 2.2 The split, on both sides, at every column and through a whole turn of its scrolling
- [x] 2.3 The two pulses, against the console's own, and recorded sound
- [x] 2.4 `voices()`, JavaScript, `emu6502 sound`, and the Sound panel with eight voices, on a phone too
- [x] 2.5 The Cartridge panel's list of what the chip is up to
- [x] 2.6 An explanation for each register in this part

## 3. Third pull request: Stained Glass

- [ ] 3.1 The window, and A to switch the chip's help off and on
- [ ] 3.2 The story in the split
- [ ] 3.3 The organ
- [ ] 3.4 In the list on the page, with its source, names and a README, and a picture to compare with
- [ ] 3.5 A section in the guide to cartridges that follows it, with a test that does what the guide says
- [ ] 3.6 A person has looked at it and listened to it

## 4. For each pull request

- [ ] 4.1 Update the guide to cartridges, `docs/testing.md`, `docs/architecture.md` and the README, saying what has no
      public test
- [ ] 4.2 The validation commands in `AGENTS.md`, and all the full suites. Full speed in all three browsers with an MMC5
- [ ] 4.3 A person has played a game they own on this board, *Castlevania III* if they have it
