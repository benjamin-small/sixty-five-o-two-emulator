# Spec Delta

## ADDED Requirements

### Requirement: Only sound is missing
The C64 SHALL report sound as the hardware it doesn't emulate yet, and SHALL NOT report sprites or bitmap graphics.

#### Scenario: Sprites and a bitmap
- **WHEN** a program turns on a sprite and a bitmap
- **THEN** both are drawn and nothing is reported as missing

#### Scenario: A note
- **WHEN** a program starts a note
- **THEN** the program keeps running and the record says sound was used
