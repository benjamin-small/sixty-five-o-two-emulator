# Spec Delta

## ADDED Requirements

### Requirement: Saving sound
`emu6502 sound` SHALL run a program for a chosen time and save what it plays as a WAV file, with a choice of rate and of voices to mute. For a machine without sound it SHALL say so and write nothing. It SHALL NOT write over the program it was given.

#### Scenario: Ten seconds
- **WHEN** someone runs `emu6502 sound game.nes --seconds 10 --wav out.wav`
- **THEN** the file plays for ten seconds in any music player

#### Scenario: A C64 program
- **WHEN** someone gives it a `.prg` file
- **THEN** it says that the C64 has no sound yet, and fails

#### Scenario: Saving over the game
- **WHEN** someone gives the game's own file as the WAV file
- **THEN** it says so and fails, and the game is unchanged

### Requirement: Looking at voices
The debugger's `voices` SHALL show what each voice is playing and the latest writes to the sound chip, with the routine that made them where its name is known.

#### Scenario: Paused during a note
- **WHEN** someone pauses during a note and types `voices`
- **THEN** its pitch and volume are shown, and the write that started it is listed if it is among the latest
