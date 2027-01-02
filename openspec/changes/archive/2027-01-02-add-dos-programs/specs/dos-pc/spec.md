# Spec Delta

## Purpose

Defines the emulated PC, and what DOS and the BIOS do for a program that runs on it.

## ADDED Requirements

### Requirement: Loading programs
The PC SHALL load `.COM` and `.EXE` files as DOS does, with the program's arguments. A file of another kind SHALL be refused with a message that names the kind.

#### Scenario: An EXE that is moved
- **WHEN** an `.EXE` lists places that depend on where it is loaded
- **THEN** each of them is adjusted, and it starts at the address in its header with the stack it asks for

#### Scenario: A Windows program
- **WHEN** someone loads a program for Windows
- **THEN** the message says that it needs Windows

### Requirement: Requests to DOS
Programs SHALL be able to print, read what was typed, use files, ask for memory, get the date, and leave with a code. DOS's requests SHALL be at addresses in memory, so that a program can replace one and still call the original.

#### Scenario: A program in the way
- **WHEN** a program replaces the routine for `INT 21h` with its own, which calls the original
- **THEN** both run

### Requirement: Unknown requests stop
When a program asks DOS or the BIOS for something that isn't there, it SHALL stop, and the reason SHALL name the interrupt, the number of the request, and the address.

#### Scenario: Asking for the mouse
- **WHEN** a program calls `INT 33h`
- **THEN** it stops, and the reason names interrupt 33

### Requirement: Files are the app's
The PC SHALL only use files that the app gave it. What a program changes SHALL stay in the PC, where the app can read it.

#### Scenario: Deleting a file
- **WHEN** a program deletes a file
- **THEN** the program can no longer open it, and the file on the real disk is untouched

#### Scenario: A file that outgrows the drive
- **WHEN** a program writes at a place that its drive has no room for, such as one in front of the file's start
- **THEN** nothing is written and the file stays as it was, as with DOS

### Requirement: Mistakes stop
When an instruction can't be done and the program has no routine for that, it SHALL stop, and the reason SHALL name the instruction's address.

#### Scenario: Out of bounds
- **WHEN** `BOUND` finds a number that is out of its bounds
- **THEN** the program stops at that instruction, while `INT 5`, which prints the screen, still does nothing

### Requirement: The same result every time
The same program, files, input, date and changes SHALL give the same result, tick for tick.

#### Scenario: Twice
- **WHEN** a program that uses the time runs twice from the same start
- **THEN** it prints the same both times

### Requirement: Cheap copies
Copies of a PC SHALL share the memory and files that none of them has changed since.

#### Scenario: Many moments
- **WHEN** an app keeps 100 copies of a PC with 8 MB of memory, and the program changed 100 KB between each
- **THEN** they take less than 100 MB together
