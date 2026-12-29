# Spec Delta

## MODIFIED Requirements

### Requirement: Show the screen
`emu6502 screen` SHALL run a C64 program for a chosen number of frames, then print the screen's text or save the picture as a PNG.

#### Scenario: Saving a picture
- **WHEN** the user runs `emu6502 screen game.prg --frames 300 --png game.png`
- **THEN** `game.png` holds the picture as it was after 300 frames

#### Scenario: Printing text
- **WHEN** no PNG is asked for
- **THEN** the 25 rows of 40 characters are printed as plain text, or blank rows if the program has switched the screen off or shows a bitmap

### Requirement: Saving sound
`emu6502 sound` SHALL run a C64 or NES program for a chosen time and save what it plays as a WAV file, with a choice of rate and of voices to mute. For a machine without sound it SHALL say so and write nothing. It SHALL NOT write over the program it was given.

#### Scenario: Ten seconds
- **WHEN** someone runs `emu6502 sound game.nes --seconds 10 --wav out.wav`
- **THEN** the file plays for ten seconds in any music player

#### Scenario: A C64 program
- **WHEN** someone gives it a `.prg` file
- **THEN** it runs on the C64, and the file holds what it played

#### Scenario: Saving over the game
- **WHEN** someone gives the game's own file as the WAV file
- **THEN** it says so and fails, and the game is unchanged

### Requirement: Looking at voices
The debugger's `voices` SHALL show what each voice of a C64 or NES is playing and the latest writes to the sound chip, with the routine that made them where its name is known. On a C64 it SHALL also show the filter.

#### Scenario: Paused during a note
- **WHEN** someone pauses during a note and types `voices`
- **THEN** its pitch and volume are shown, and the write that started it is listed if it is among the latest
