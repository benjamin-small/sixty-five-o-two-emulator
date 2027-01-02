# Spec Delta

## MODIFIED Requirements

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
