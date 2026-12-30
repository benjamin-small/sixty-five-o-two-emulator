# Spec Delta

## ADDED Requirements

### Requirement: Reading a program in JavaScript
JavaScript SHALL be able to look ahead at the next instruction, find what uses an address, and get the blocks of a routine, on a C64 and an NES, with the same answers as in Rust.

#### Scenario: The next instruction
- **WHEN** a script looks ahead at `LDA #$05` on a C64
- **THEN** the answer says that A will be 5 after 2 cycles, and A is still what it was
