# x86-cpu Specification

## Purpose

Defines how the PC's processor behaves, and what an app can see and change in it.

## Requirements

### Requirement: The instructions of a 386
The processor SHALL run every documented instruction of a 386 that is valid in real mode, with 16-bit and 32-bit operands and addresses, and SHALL leave registers, flags and memory as the real chip does, except for flags that Intel leaves undefined.

#### Scenario: Against a real chip
- **WHEN** an instruction from the hardware-recorded suite runs from its recorded start
- **THEN** the registers, the defined flags and memory are as they were recorded

### Requirement: One instruction at a time
One tick SHALL run one instruction, or one round of an instruction that repeats. Nothing SHALL be left half done between two ticks.

#### Scenario: A long copy
- **WHEN** `REP MOVSB` starts with `CX` at 3, and one tick runs
- **THEN** one byte is copied, `CX` is 2, and the same instruction is next

#### Scenario: An interrupt during a copy
- **WHEN** an interrupt arrives between two rounds, and its routine returns
- **THEN** the copy goes on from where it was

### Requirement: Open state
Every register, flag, segment base and segment limit SHALL be readable and changeable between two ticks, and the program SHALL carry on from the change.

#### Scenario: Changing a register
- **WHEN** an app sets `AX` to `1234` between two instructions
- **THEN** the next instruction uses `1234`

### Requirement: Mistakes interrupt the program
The processor SHALL interrupt a program that divides by zero, runs an invalid instruction, or goes past the end of a segment, as a real 386 does, with the address of the instruction at fault on the stack.

#### Scenario: Dividing by zero
- **WHEN** a program runs `DIV BL` while `BL` is 0
- **THEN** interrupt 0 runs, and would return to the `DIV`

### Requirement: Protected mode is named
Until protected mode exists, a program that switches to it SHALL stop with a reason that says so.

#### Scenario: A 32-bit game
- **WHEN** a program that brings DOS/4GW along tries to enter protected mode
- **THEN** it stops there, and the reason names protected mode
