# Spec Delta

## ADDED Requirements

### Requirement: A PC in JavaScript

JavaScript SHALL be able to run a DOS program with the same access as Rust: load it with its files, press keys, run,
step, go back, set breakpoints, read and change registers, memory and ports, take the picture, and list requests and files.
What the C64 and the NES have too SHALL have the same name and work the same way. Addresses SHALL be plain numbers.

#### Scenario: Three machines, one loop
- **WHEN** a script runs a frame, takes the picture and lists breakpoints on a C64, an NES and a PC
- **THEN** the same lines work for all three

#### Scenario: Files in and out
- **WHEN** a script gives a program two files, and the program changes one
- **THEN** the script can list both, tell which changed, and read its contents

#### Scenario: Errors as messages
- **WHEN** a script loads a program for Windows
- **THEN** it gets an error that says what the file is
