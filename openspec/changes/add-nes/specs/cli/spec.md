# Spec Delta

## ADDED Requirements

### Requirement: NES programs
Every command that runs a program SHALL accept `.nes` files, and use an NES for them without being told.

#### Scenario: A picture
- **WHEN** someone runs `emu6502 screen game.nes --png picture.png`
- **THEN** the file shows what the NES drew

### Requirement: Looking at a cartridge
`emu6502 cartridge` SHALL describe a `.nes` file: its board, its chips, and what is in view when it starts. The debugger's `banks` SHALL show what is in view now and the latest switches.

#### Scenario: For scripts
- **WHEN** someone adds `--json`
- **THEN** the same facts come as one JSON object
