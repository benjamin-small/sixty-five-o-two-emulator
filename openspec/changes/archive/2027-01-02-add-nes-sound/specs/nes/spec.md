# Spec Delta

## MODIFIED Requirements

### Requirement: Sound chip timing
The sound chip SHALL count its notes' lengths and interrupt as the real one does, whether or not anyone is listening.

#### Scenario: Waiting on a note
- **WHEN** a program plays a note and waits for `$4015` to say it is over
- **THEN** that happens after the right time

#### Scenario: Nothing missing
- **WHEN** a program plays a note
- **THEN** the machine doesn't report sound as missing
