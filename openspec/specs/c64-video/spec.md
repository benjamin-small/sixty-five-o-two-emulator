# c64-video Specification

## Purpose

Defines the picture the emulated C64 draws from characters and bitmaps, and how drawing it affects the processor. Sprites are in `c64-sprites`.

## Requirements

### Requirement: Character graphics
The video chip SHALL draw standard, multicolor and extended color text, using the screen memory, character set, colors, scrolling and 38-column or 24-row settings the program chose.

#### Scenario: Matches another emulator
- **WHEN** each of the project's video test programs runs for a set number of frames
- **THEN** its picture matches the reference picture saved from VICE, comparing color numbers

#### Scenario: Custom characters
- **WHEN** a program points the chip at its own character set and changes one character
- **THEN** every place that character appears changes in the next frame

### Requirement: Drawn as time passes
The picture SHALL be drawn 8 pixels per clock cycle, and the current drawing position SHALL be readable.

#### Scenario: Color changed partway down
- **WHEN** a program changes the background color at the start of line 150
- **THEN** lines above it keep the old color and lines from there down use the new one

#### Scenario: Paused mid-frame
- **WHEN** the machine is paused halfway down the screen
- **THEN** the top of the picture is from this frame and the rest is from the one before

### Requirement: PAL timing
A frame SHALL last 312 lines of 63 clock cycles.

#### Scenario: Frame length
- **WHEN** the machine runs for one frame
- **THEN** 19,656 cycles pass

### Requirement: Shared bus
On each line where the chip fetches a new row of characters, it SHALL pause the processor as a real C64 does, with writes already under way allowed to finish. While the video chip has the bus, reads the paused processor repeats SHALL NOT affect other chips.

#### Scenario: Slower while drawing text
- **WHEN** the same loop runs with the screen on and then blanked
- **THEN** it completes fewer rounds per frame with the screen on, by the amount the paused cycles account for

#### Scenario: Timer event during a pause
- **WHEN** a program's read of `$DC0D` is paused and a timer runs out while the video chip has the bus
- **THEN** the read reports that event when it completes

### Requirement: Line interrupt
The chip SHALL interrupt the processor when drawing reaches a line the program chose, if enabled.

#### Scenario: Interrupt at line 100
- **WHEN** a program asks for an interrupt at line 100
- **THEN** it receives one per frame, as line 100 begins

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
