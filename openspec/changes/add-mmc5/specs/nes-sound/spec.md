# Spec Delta

## ADDED Requirements

### Requirement: Voices in the cartridge
A cartridge that has voices of its own SHALL be heard with the console's. An app SHALL be able to list, mute and watch them as it does the others.

#### Scenario: Two more pulses
- **WHEN** a program plays the same note on the console's first pulse and on the MMC5's
- **THEN** both have the same pitch and loudness

#### Scenario: Other cartridges
- **WHEN** an app lists the voices with any other board
- **THEN** there are five, as before

#### Scenario: Recorded sound
- **WHEN** a program writes levels to `$5011`
- **THEN** they are heard as the cartridge's recording
