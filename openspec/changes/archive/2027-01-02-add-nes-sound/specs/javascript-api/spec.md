# Spec Delta

## ADDED Requirements

### Requirement: Sound in JavaScript
JavaScript SHALL be able to choose a rate, take samples in the form browsers play, mute voices, read what each one plays or why it is silent, and read every part of the sound chip and its latest writes. Both classes SHALL have the same methods for this, and one without sound SHALL list no voices.

#### Scenario: Taking samples
- **WHEN** a script turns sound on, runs an NES for one picture and takes the samples
- **THEN** it gets a sixtieth of a second of them, each between -1 and 1, and taking again gives none

#### Scenario: A C64
- **WHEN** a script asks a C64 for its voices
- **THEN** the list is empty, and taking samples gives none
