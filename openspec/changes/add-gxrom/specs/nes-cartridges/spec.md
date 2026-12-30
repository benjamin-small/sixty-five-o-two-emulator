# Spec Delta

## ADDED Requirements

### Requirement: A board that switches everything at once
The GxROM board, mapper 66, SHALL work as the real one does: one write anywhere from `$8000` up chooses which 32 KB of the program and which 8 KB of the shapes are in view.

#### Scenario: One write
- **WHEN** a program on this board writes `$12` to `$8000`
- **THEN** the processor sees program bank 1, and the video chip sees bank 2 of the shapes

#### Scenario: Two games in one
- **WHEN** someone opens a cartridge file for mapper 66
- **THEN** it runs, and the Cartridge panel names the board and says what it does
