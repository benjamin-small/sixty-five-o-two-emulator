# sound Specification

## Purpose

Defines how an app takes sound from any emulated machine, and what it can choose about it, without the library playing anything itself.

## Requirements

### Requirement: Taking sound
An app SHALL be able to ask a machine to collect its sound as samples at a rate the app chooses, and take them whenever it likes. Nothing SHALL be collected until asked for. A machine without a sound chip SHALL say that it has none.

#### Scenario: A second of sound
- **WHEN** an app asks for 48,000 samples a second and runs an NES for one second of its time
- **THEN** 48,000 samples are ready, give or take one

#### Scenario: Nobody takes them
- **WHEN** an app turns collecting on and never takes the samples
- **THEN** only the latest are kept, up to a limit it can change

### Requirement: Clean notes
Collected sound SHALL hold no audible notes that the machine didn't play, at any rate from 44,100 up. Roughness that the real chip has SHALL stay.

#### Scenario: A high note
- **WHEN** a pulse plays 1,834 waves a second on an NES and is collected at 44,100 or 48,000
- **THEN** everything below 16,000 that isn't part of that note is at least 60 dB quieter than it

#### Scenario: A high note on a C64
- **WHEN** a sawtooth with a pitch of 32,768, whose wave lasts a whole number of cycles, is collected at 44,100 or 48,000
- **THEN** everything below 16,000 that isn't part of that note is at least 60 dB quieter than it

### Requirement: Listening changes nothing
Collecting sound, changing its rate, or muting voices SHALL NOT change what the machine does, even if its chip has a filter with a memory. The same start, inputs and choices SHALL give the same samples on every computer.

#### Scenario: Muted
- **WHEN** two copies of a machine run for a minute, one with sound on and a voice muted
- **THEN** apart from the sound, both are exactly the same

#### Scenario: Going back
- **WHEN** an app goes back 100 instructions with sound on
- **THEN** its choices are as they were, and going back added no samples

### Requirement: Voices one by one
An app SHALL be able to read the name of each voice and its recent levels, mute any of them, and hear one alone. It SHALL be able to read the levels that each voice would have next, without collecting sound or changing the machine.

#### Scenario: One voice
- **WHEN** an app mutes every voice but the triangle
- **THEN** the samples hold only the triangle, and the other voices' recent levels still show what they play

#### Scenario: Drawing a wave while paused
- **WHEN** an app asks a paused machine for its voices' next levels, with sound off
- **THEN** it gets the levels they have once the machine runs on, if the program changes nothing, and the machine is as it was
