# c64-sound Specification

## Purpose

Defines what the C64's sound chip plays when programs write to it, what they can read back, and how people can see what it was told.

## Requirements

### Requirement: Three voices
The sound chip SHALL play three voices, each a triangle, sawtooth, pulse or noise, at the pitches and widths programs ask for. One voice SHALL be able to restart another's wave or turn its triangle over, as programs ask.

#### Scenario: Concert pitch
- **WHEN** a program sets a voice's pitch to 7,492 and starts a sawtooth
- **THEN** it plays 440 waves a second, within 1

#### Scenario: Next to each other
- **WHEN** each kind of wave plays in turn at full volume
- **THEN** once the average difference in loudness is taken away, each is within 1 dB of what VICE plays

### Requirement: Notes that rise and fade
A note SHALL rise, fall, hold and die away at the rates the program chose, on the same cycles as the real chip, including where the real chip is late to start one.

#### Scenario: Holding
- **WHEN** a program starts a note that holds at half, and leaves it
- **THEN** it rises to full, falls to half, and stays there until the program lets it go

#### Scenario: Late to start
- **WHEN** a program starts a note with a quick rise just after a slow fade
- **THEN** the note can start late by up to 32,768 cycles, as on the real chip

### Requirement: Filter
Voices a program chooses SHALL go through a filter that takes away high notes, low notes or both, at a place and strength the program can change during a note.

#### Scenario: Taking away what is high
- **WHEN** noise goes through the filter set to let low notes through
- **THEN** sound an octave above its edge is about 12 dB quieter than sound well below it, and two octaves above about 24

#### Scenario: Opening it slowly
- **WHEN** a program moves the filter's edge up during a note
- **THEN** the note gets brighter without a click

### Requirement: Reading the chip
Programs SHALL be able to read the third voice's wave and loudness. Other registers SHALL read as whatever was last on the chip's wires, until that fades.

#### Scenario: Rolling dice
- **WHEN** a program plays noise on the third voice and reads `$D41B` over and over
- **THEN** it gets numbers that vary from 0 to 255

### Requirement: Speech through the volume
Changing the chip's volume SHALL be heard even while no voice plays.

#### Scenario: A recorded word
- **WHEN** a program changes the volume 8,000 times a second to follow a recording
- **THEN** the recording is heard

### Requirement: What was written
The chip SHALL remember the latest writes to it, and say what each voice plays or why it is silent. All of its counters SHALL be readable and changeable between cycles.

#### Scenario: Finding what plays a note
- **WHEN** someone pauses just after a note starts
- **THEN** the latest writes name the instruction that started it

#### Scenario: Changing it by hand
- **WHEN** someone pauses during a note, changes the pitch stored in the chip, and runs on
- **THEN** the note goes on at the new pitch
