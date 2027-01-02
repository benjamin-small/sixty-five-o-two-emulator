# Spec Delta

## ADDED Requirements

### Requirement: Watching the MMC5
The page SHALL show what an MMC5 is doing: what sprites and the background each see, what its memory is used for, which screens show, where the split is, the line it has counted to, and its latest product. Every one of its registers SHALL have an explanation.

#### Scenario: Two sets of shapes
- **WHEN** sprites and the background see different shapes
- **THEN** the Cartridge panel shows both, each with its banks

#### Scenario: Memory among the program
- **WHEN** a program has put cartridge memory where the program usually is
- **THEN** the Cartridge panel shows that window, and which piece of memory is in it

#### Scenario: Hearing its voices
- **WHEN** someone opens the Sound panel with this board
- **THEN** the chip's three voices are listed after the console's five, and can be muted

#### Scenario: What a store will do
- **WHEN** someone rests the pointer on an instruction that writes to `$5105`
- **THEN** they read which screens it will choose
