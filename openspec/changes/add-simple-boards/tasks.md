# Tasks

Each step starts with a failing test.

## 1. First pull request: boards that only choose banks

- [x] 1.1 Read the submapper, and let a board start itself again
- [x] 1.2 DxROM, mapper 206
- [x] 1.3 Color Dreams, mapper 11, against Holy Mapperel
- [x] 1.4 BNROM, against Holy Mapperel, and NINA-001, telling them apart
- [x] 1.5 Camerica, mapper 71, and the one game that picks its screen
- [x] 1.6 All of them in JavaScript, `emu6502 cartridge` and `banks`, and the panels

## 2. Second pull request: boards that do something new

- [x] 2.1 `screens()` for every board, used by the video chip, with every picture we test unchanged
- [x] 2.2 TxSROM, mapper 118, against Holy Mapperel
- [x] 2.3 The video chip tells the cartridge after each read, and it is still as fast
- [x] 2.4 MMC2 and MMC4, against Holy Mapperel, and our own tests of the moment and the addresses.
      Break each on purpose to see its test fail
- [x] 2.5 Finding shapes window by window, then TQROM, mapper 119
- [x] 2.6 All of them in JavaScript, `emu6502 cartridge` and `banks`, and the panels
- [x] 2.7 The Cartridge panel shows both choices for MMC2 and MMC4

## 3. For each pull request

- [x] 3.1 Update the guide to cartridges, `docs/testing.md`, `docs/architecture.md` and the README, saying
      which boards have no public test
- [ ] 3.2 The validation commands in `AGENTS.md`, and all the full suites
- [ ] 3.3 A person has played a game they own on one of these boards
