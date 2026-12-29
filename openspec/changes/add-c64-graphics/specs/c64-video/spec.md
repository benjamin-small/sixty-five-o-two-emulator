# Spec Delta

## ADDED Requirements

### Requirement: Bitmap graphics
The video chip SHALL draw both bitmap modes, dot by dot, from the memory the program chose. Combinations of modes that a real C64 shows as black SHALL be black, and sprites SHALL still touch what they hide.

#### Scenario: Matches another emulator
- **WHEN** the project's bitmap test programs run
- **THEN** their pictures match the ones saved from VICE

#### Scenario: Half and half
- **WHEN** a program switches from a bitmap to characters at line 150
- **THEN** the picture is a bitmap above it and characters from there down

### Requirement: Rows on any line
The chip SHALL fetch a new row whenever the program's vertical scroll asks for one, on any line and partway along it, with the same effect on the picture and the processor as on a real C64.

#### Scenario: New colors on every line
- **WHEN** a program changes the scroll on each line so that every one fetches a row
- **THEN** each line has its own colors, and the first three characters of each show the same wrong colors as in VICE

### Requirement: Opened borders
The borders SHALL open when a program changes the number of rows or columns at the right moment, and sprites SHALL show there.

#### Scenario: A sprite below the picture
- **WHEN** a program opens the bottom border and puts a sprite there
- **THEN** the sprite is in view

### Requirement: What the chip read
An app SHALL be able to see, for each of the 63 cycles of a line, what the video chip read in each half, from which address, whether it asked the processor to wait, and whether the processor did. Cycles not reached yet SHALL be from the line before.

#### Scenario: Paused at a sprite
- **WHEN** an app stops at cycle 58 of a line where sprite 0 is fetched
- **THEN** the record says that the chip read where sprite 0's shape is, and that it has asked the processor to wait since cycle 55

### Requirement: Public video tests
VICE's test programs for the chip SHALL match VICE when run with the bundled ROMs, except those that `docs/testing.md` lists with a reason. None SHALL be committed.

#### Scenario: A program that stops matching
- **WHEN** a change makes a program that isn't listed differ
- **THEN** the full suite fails and names it
