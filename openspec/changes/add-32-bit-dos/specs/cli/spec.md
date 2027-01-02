# Spec Delta

## ADDED Requirements

### Requirement: 32-bit DOS programs

`run`, `trace`, `disasm`, `debug` and `screen` SHALL take 32-bit DOS programs as they take others, and show 32-bit addresses where a program uses them.

#### Scenario: Running one
- **WHEN** someone runs `emu6502 run` with a 32-bit program and its files in `--folder`
- **THEN** it runs, and prints what the program prints

#### Scenario: Something that isn't there
- **WHEN** the program switches to another task
- **THEN** the command says so, with the address, and `--json` has `task_switch` as the reason

#### Scenario: Starting at the game
- **WHEN** someone types the command for the program's start in `debug`
- **THEN** it pauses at the program's first 32-bit instruction
