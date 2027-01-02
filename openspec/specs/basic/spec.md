# basic Specification

## Purpose

Defines what the bundled BASIC does for someone typing at it, and what it says when it can't do something.

## Requirements

### Requirement: Ready to try
BASIC SHALL start with a short program in memory and a message that says how to run it, stop it and clear it.

#### Scenario: First minute
- **WHEN** someone starts BASIC and types `RUN`
- **THEN** a program runs until they press the STOP key

#### Scenario: Starting afresh
- **WHEN** they type `NEW`, then `LIST`
- **THEN** nothing is listed, and the memory it used is free

### Requirement: Runs BASIC programs
BASIC SHALL run commands typed directly and programs typed as numbered lines, with numbers of nine digits, text, arrays, loops, subroutines, input, stored data, user-defined functions and the mathematical functions. At least 28,000 bytes SHALL be free for programs.

#### Scenario: A sum
- **WHEN** someone types `PRINT 2+2`
- **THEN** it answers ` 4`

#### Scenario: Asking for input
- **WHEN** a program runs `INPUT "NAME";N$` and someone types a name
- **THEN** the program carries on with that name

#### Scenario: Correcting a line on screen
- **WHEN** someone moves the cursor up to a listed line, changes it and presses Return
- **THEN** the program has the changed line

### Requirement: Mistakes are explained
An error SHALL be named in words, with its line number if a program was running, and SHALL leave the program in memory.

#### Scenario: Dividing by zero
- **WHEN** line 20 of a program divides by zero
- **THEN** it says `?DIVISION BY ZERO ERROR IN` and the line number, and `LIST` still shows the program

### Requirement: Always a way back
The STOP key SHALL stop a running program, and `CONT` SHALL carry on from there. STOP and RESTORE together, or a `BRK` instruction in someone's machine code, SHALL return to this BASIC with the program intact.

#### Scenario: Stopping and continuing
- **WHEN** someone presses STOP in a running program, then types `CONT`
- **THEN** it stops with the line number, then continues where it was

#### Scenario: Stopping a wait
- **WHEN** someone presses STOP while `WAIT` is waiting, then types `CONT`
- **THEN** it stops with the line number, then goes on waiting

#### Scenario: STOP and RESTORE
- **WHEN** someone presses STOP and RESTORE together, then types `PRINT 2+2`
- **THEN** it answers ` 4`, and `LIST` still shows the program

### Requirement: Honest about missing drives
`LOAD`, `SAVE`, `VERIFY`, `OPEN` and `CLOSE` SHALL say that they aren't available, without harming the program in memory.

#### Scenario: Trying to save
- **WHEN** someone types `SAVE "MAZE"`
- **THEN** it says that saving isn't available, and the program is still there

### Requirement: Never overwrites itself
No BASIC statement other than `POKE` and `SYS`, which change whatever they are told to, SHALL alter BASIC's own code.

#### Scenario: The hidden joke
- **WHEN** someone types `WAIT 6502,1`
- **THEN** `MICROSOFT!` appears at the top of the screen, and BASIC still works

#### Scenario: A number too big for VAL
- **WHEN** someone runs `VAL("1E99")`, from a program or the prompt
- **THEN** it says `?OVERFLOW ERROR`, and BASIC's code, the program and the text are unchanged

### Requirement: Machine code with registers
`SYS` SHALL start machine code with A, X, Y and the flags from addresses 780 to 783, and SHALL store what they are afterwards in the same places.

#### Scenario: Printing through the KERNAL
- **WHEN** someone types `POKE 780,65:SYS 65490`
- **THEN** it prints `A`
