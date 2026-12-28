# Spec Delta

## Purpose

Defines how any app using the library can pause a machine for a reason, step around routines, see how the processor got where it is, tell code from data, and go back.

## ADDED Requirements

### Requirement: Breakpoints
A debugger SHALL pause a machine before an instruction at an address runs, or after an instruction reads, writes or changes a byte in a range of addresses. It SHALL say which breakpoint it was and, except for the first kind, which instruction did it. Each breakpoint SHALL count how often it has paused the machine, and SHALL be possible to switch off and on.

#### Scenario: Before an instruction
- **WHEN** a breakpoint is set where a routine starts and the machine runs
- **THEN** it pauses with the routine's first instruction not yet run

#### Scenario: Reading a byte
- **WHEN** a breakpoint is set for reads of `$DC00` and a program checks the joystick
- **THEN** it pauses after that instruction, and says which one it was

#### Scenario: Switched off
- **WHEN** a breakpoint is switched off and its instruction runs
- **THEN** the machine doesn't pause, and the breakpoint is still in the list

#### Scenario: Running on
- **WHEN** a machine paused at a breakpoint is told to run
- **THEN** it moves on, and pauses the next time it gets there

### Requirement: Conditions
A breakpoint SHALL be able to have a condition comparing a register, a flag or a byte of memory with a number, and SHALL then pause only when it is true.

#### Scenario: Only the third time round
- **WHEN** a loop counts X up from 0 and a breakpoint inside it has the condition X = 3
- **THEN** the machine pauses once, with X at 3

### Requirement: Stepping around routines
A debugger SHALL step over a call, running the routine and pausing after it, and SHALL step out of a routine, pausing where it returns to. Breakpoints met on the way SHALL still pause it. Interrupts on the way SHALL NOT end the step early.

#### Scenario: A routine that calls itself
- **WHEN** someone steps over a call to a routine that calls itself from the same place
- **THEN** it pauses after the outer call has returned, not an inner one

#### Scenario: A routine that leaves something on the stack
- **WHEN** someone steps over a call to a routine that takes its return address off the stack, adds a byte, and jumps back
- **THEN** it pauses at the instruction after the call

#### Scenario: Stepping out
- **WHEN** someone steps out from the middle of a routine
- **THEN** it pauses at the instruction after the call that started it

### Requirement: How it got here
A debugger SHALL list the calls and interrupts that have not returned yet, latest first, each with where it was called from. Values pushed by other instructions SHALL NOT appear as calls.

#### Scenario: Data that looks like a return address
- **WHEN** a routine pushes two bytes that happen to point after a `JSR`
- **THEN** they aren't listed as a call

### Requirement: Telling code from data
A debugger SHALL mark which bytes are instructions, by following the program from places known to be code and from every instruction that has run.

#### Scenario: A picture between two routines
- **WHEN** a program has a picture between two routines that it calls
- **THEN** both routines are marked as code and the picture isn't

#### Scenario: Found by running
- **WHEN** a program jumps to an address it worked out
- **THEN** the code there is marked once it has run

### Requirement: Going back
A debugger SHALL be able to go back by one instruction, repeatedly, to the state the machine was in then, for as long as it has kept copies. How many to keep SHALL be adjustable, including none.

#### Scenario: Back and forward
- **WHEN** someone goes back ten instructions and then steps ten
- **THEN** the machine is exactly as it was

#### Scenario: After a key press
- **WHEN** a key was pressed since the last regular copy, and someone goes back to before and after that moment
- **THEN** the machine is as it was each time

#### Scenario: Nothing further back
- **WHEN** someone goes back past the oldest copy
- **THEN** the machine stays as it is, and the debugger says so
