# Spec Delta

## ADDED Requirements

### Requirement: What the background sees
JavaScript SHALL be able to ask which banks of shapes the background sees, apart from those that sprites see, and to read and change every register of the MMC5 and its memory.

#### Scenario: Two lists
- **WHEN** a script calls `nes.pictureWindows()` and `nes.backgroundWindows()` while an MMC5 has different shapes for each
- **THEN** the first says what sprites see, and the second what the background does

#### Scenario: The shapes of each
- **WHEN** a script calls `nes.peekChip("PictureRom", offset, length)` with where one of those windows leads
- **THEN** it gets the bytes that are there, whichever of the two is being drawn

#### Scenario: Its own screens
- **WHEN** a script reads `nes.screens` while the chip shows its memory in the second place and fills the third
- **THEN** the second number is 2 and the third is 4
