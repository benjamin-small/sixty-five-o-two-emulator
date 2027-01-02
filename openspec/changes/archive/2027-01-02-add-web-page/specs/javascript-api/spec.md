# Spec Delta

## Purpose

Defines how JavaScript runs, inspects and changes the emulated C64.

## ADDED Requirements

### Requirement: Same access as Rust
JavaScript SHALL be able to load programs, run, step, press keys, move joysticks, reset, and read and change every public part of the C64 that Rust code can, including each chip's registers and counters.

#### Scenario: Reading a chip's insides
- **WHEN** JavaScript asks for the first timer chip's state
- **THEN** it gets a plain object with every public field, under the same names as in Rust

#### Scenario: Changing a register between cycles
- **WHEN** JavaScript sets A to 5 partway through an instruction and runs on
- **THEN** the program carries on with A holding 5

#### Scenario: Looking changes nothing
- **WHEN** JavaScript reads every address and all chip state without using a bus read
- **THEN** the machine is exactly as it was

### Requirement: Run for a time or until something happens
JavaScript SHALL be able to run a number of cycles, one instruction or one frame, stopping early at breakpoints. The result SHALL say how many cycles ran and why it stopped.

#### Scenario: Stopping at a breakpoint
- **WHEN** a breakpoint is set on a routine and the machine runs for a million cycles
- **THEN** it stops before the routine's first instruction and says it was a breakpoint

### Requirement: Pictures
JavaScript SHALL be able to get the picture as it is being drawn, and the last whole frame, ready to put on a canvas.

#### Scenario: Stopped halfway down the screen
- **WHEN** the machine stops at line 150
- **THEN** the last whole frame has no part of the current one in it

### Requirement: Errors as messages
A failed call SHALL throw an `Error` with a message a person can act on, and leave the machine usable.

#### Scenario: Not a program
- **WHEN** JavaScript loads a one-byte file as a program
- **THEN** it throws an error saying the file is too short, and the machine still runs
