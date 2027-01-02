# Spec Delta

## ADDED Requirements

### Requirement: Commands for reading a program
The console SHALL have commands that say what the next instruction will do, list what uses an address, list a routine's blocks, show source, and add, change and remove names and comments. Those that `emu6502 debug` has too SHALL have the same words.

#### Scenario: Who writes to it
- **WHEN** someone types `uses lives` while Pellet Eater runs
- **THEN** they get a table of the instructions that name it, which the console's own filters work on
