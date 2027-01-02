# nes-sound Specification

## Purpose

Defines what the NES's sound chip plays when programs write to it, and how people can see what it was told.

## Requirements

### Requirement: Five voices
The sound chip SHALL play two pulses, a triangle, noise and recorded sound, with the pitches, shapes, fading and sliding that programs ask for.

#### Scenario: Concert pitch
- **WHEN** a program sets the first pulse to a pitch of 253 and starts a note
- **THEN** it plays 440 waves a second

#### Scenario: A note that fades
- **WHEN** a program starts a note that fades
- **THEN** its volume falls from 15 to 0 in steps, at the rate the program chose

#### Scenario: A note that slides too far
- **WHEN** a sliding pulse would go lower than the chip can count
- **THEN** it is silent

### Requirement: Mixed as in the console
The voices SHALL be mixed as the real console does, where they affect each other's loudness.

#### Scenario: Against its opposite
- **WHEN** a program plays the triangle, a pulse or recorded sound together with its exact opposite
- **THEN** what is left is at most 3% as loud as the program's own beeps

#### Scenario: Against a real console
- **WHEN** a program plays each voice in turn at full volume
- **THEN** once the average difference in loudness is taken away, each is within 2 dB of a recording of a real NES

### Requirement: What was written
The chip SHALL remember the latest writes to it: when, which address and value, and which instruction and bank made them.

#### Scenario: Finding what plays a note
- **WHEN** someone pauses just after a note starts
- **THEN** the latest writes name the instruction that started it

#### Scenario: An app writes to the chip
- **WHEN** an app writes to it as the processor would
- **THEN** the latest writes have it, and name no instruction

#### Scenario: Changing it by hand
- **WHEN** someone pauses during a note, changes the pitch stored in the chip, and runs on
- **THEN** the note goes on at the new pitch
