# Spec Delta

## ADDED Requirements

### Requirement: Debugging in both modes

Breakpoints, conditions, steps, the record of calls and going back SHALL work in real and in protected mode, and across the switch between them.

#### Scenario: Over a request
- **WHEN** someone steps over an `INT 21h` in 32-bit code, and the extender goes to real mode and back to do it
- **THEN** it pauses at the instruction after the `INT 21h`

#### Scenario: Back before the switch
- **WHEN** someone goes back from protected mode to before the program switched
- **THEN** the registers, segments, tables and memory are as they were, and it can run on from there

#### Scenario: Calls from both
- **WHEN** a real-mode routine was called before the switch and hasn't returned
- **THEN** the list of calls still shows its right address

### Requirement: Where the program itself begins

The debugger SHALL be able to pause at the first instruction of a 32-bit program, after its extender has loaded it. If it can't tell where that is, it SHALL say so.

#### Scenario: Past the extender
- **WHEN** someone opens a 32-bit game and asks for its start
- **THEN** it pauses at the game's first instruction, and not in the extender

### Requirement: Who asked

For a request that reaches DOS through an extender, the debugger SHALL tell which instruction of the program asked for it, beside the one in the extender.

#### Scenario: Opening a file
- **WHEN** 32-bit code opens `LEVEL1.DAT` with `INT 21h`
- **THEN** the request is listed with the address of that `INT 21h`
