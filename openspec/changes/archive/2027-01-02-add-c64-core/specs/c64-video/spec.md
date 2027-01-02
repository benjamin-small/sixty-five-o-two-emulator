# Spec Delta

## Purpose

Defines the picture the emulated C64 draws in its character graphics modes, and how drawing it affects the processor.

## ADDED Requirements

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
