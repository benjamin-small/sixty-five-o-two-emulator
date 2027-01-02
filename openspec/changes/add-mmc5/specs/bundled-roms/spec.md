# Spec Delta

## ADDED Requirements

### Requirement: Stained Glass
The project SHALL include a cartridge of its own that uses the MMC5's colors for each tile, its split screen and its two extra pulses. It SHALL be free to publish, and built from source that is in the repository.

#### Scenario: Watching it
- **WHEN** someone opens Stained Glass
- **THEN** it plays by itself, with a window on one side, a story going up on the other, and organ music once sound is on

#### Scenario: Without the chip's help
- **WHEN** they press A
- **THEN** the window is drawn with the console's own colors, one set for each square of four tiles, and pressing it again brings the chip's back
