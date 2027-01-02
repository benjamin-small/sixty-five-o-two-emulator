# Spec Delta

## ADDED Requirements

### Requirement: Choose a machine
`run`, `trace` and `debug` SHALL run a program on the flat machine by default, or on the C64 when asked. On the C64, users SHALL be able to supply their own system ROM files.

#### Scenario: Debugging a C64 program
- **WHEN** the user runs `emu6502 debug game.prg --machine c64`
- **THEN** the program is loaded as a C64 program and the prompt stops at its first instruction

#### Scenario: Wrong ROM size
- **WHEN** a supplied ROM file is not the size the C64 needs
- **THEN** the tool says which file, what size it has and what size is needed, and exits with a non-zero code

### Requirement: Show the screen
`emu6502 screen` SHALL run a C64 program for a chosen number of frames, then print the screen's text or save the picture as a PNG. It SHALL warn if the program used unsupported hardware.

#### Scenario: Saving a picture
- **WHEN** the user runs `emu6502 screen game.prg --frames 300 --png game.png`
- **THEN** `game.png` holds the picture as it was after 300 frames

#### Scenario: Printing text
- **WHEN** no PNG is asked for
- **THEN** the 25 rows of 40 characters are printed as plain text, or blank rows if the program has switched the screen off or shows a bitmap
