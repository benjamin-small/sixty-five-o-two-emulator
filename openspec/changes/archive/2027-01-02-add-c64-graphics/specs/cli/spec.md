# Spec Delta

## ADDED Requirements

### Requirement: Screens that aren't text
When a C64 program shows a bitmap, `emu6502 screen` SHALL print blank rows where the bitmap is instead of making text out of its colors, and SHALL suggest `--png`.

#### Scenario: A bitmap picture
- **WHEN** someone runs `emu6502 screen picture.prg` and it shows a bitmap
- **THEN** 25 blank rows are printed, and standard error says that `--png` saves the picture

#### Scenario: A picture with words below
- **WHEN** a program shows a bitmap on the top half of its screen and text on the bottom half
- **THEN** the rows of the bitmap are blank, and the text is printed as usual

### Requirement: What the video chip did, from the command line
For a C64, `emu6502 debug` SHALL have `line`, which shows what the video chip did on each cycle of the line and when the processor waited, and `sprites`, which lists each time a sprite is shown in the picture. `trace --cycles --json` SHALL give what the chip did on each cycle. For another machine, both commands SHALL say that they are about a C64.

#### Scenario: Paused on a line with sprites
- **WHEN** someone pauses a C64 at the end of a line with sprites and types `line`
- **THEN** it lists the cycles on which each was read, and those on which the processor waited

#### Scenario: Another machine
- **WHEN** someone types `sprites` while debugging an NES game
- **THEN** it says that this is about the C64's video chip
