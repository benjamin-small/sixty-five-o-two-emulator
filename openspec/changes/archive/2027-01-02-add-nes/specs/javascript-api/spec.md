# Spec Delta

## ADDED Requirements

### Requirement: An NES in JavaScript
JavaScript SHALL have an `Nes` class with the same running, debugging and memory methods as `C64`, and every part of the console and cartridge readable and changeable.

#### Scenario: Watching a bank
- **WHEN** a script reads `nes.programWindows()` before and after a switch
- **THEN** it sees the bank change
