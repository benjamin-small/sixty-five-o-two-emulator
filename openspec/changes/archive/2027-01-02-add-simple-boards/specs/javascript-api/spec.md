# Spec Delta

## ADDED Requirements

### Requirement: Which screen is where
JavaScript SHALL be able to ask an NES which of its screens shows in each of the four places, and read and change every register of every board.

#### Scenario: Side by side
- **WHEN** a script reads `nes.screens` for a cartridge whose screens are side by side
- **THEN** it gets `[0, 1, 0, 1]`

#### Scenario: Changing a register
- **WHEN** a script changes a bank number on an MMC2 board
- **THEN** the windows show the new bank
