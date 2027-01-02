# dos-debugging Specification

## Purpose

Defines how people pause a DOS program, step through it, and go back.

## Requirements

### Requirement: The same reasons to pause
A PC's debugger SHALL pause when an instruction is about to run, and when an instruction reads, writes or changes a byte, with the same conditions as for the other machines. Reading several bytes at once SHALL count for each of them.

#### Scenario: Two bytes at once
- **WHEN** a breakpoint waits for a change at `0742:0201`, and a program stores a 16-bit number at `0742:0200` that changes both bytes
- **THEN** it pauses after that instruction, and says which instruction it was

#### Scenario: Another name for the same place
- **WHEN** a breakpoint is at `0742:0100`, and the program gets there as `0752:0000`
- **THEN** it pauses, as both are the same byte

### Requirement: Pausing for a request
The debugger SHALL be able to pause when a program asks DOS or the BIOS for something, for any request or one by its number, before it is done.

#### Scenario: Opening a file
- **WHEN** someone waits for DOS request `3D`, and the program opens `DATA.TXT`
- **THEN** it pauses at the `INT 21h`, and says that it is about to open `DATA.TXT`

### Requirement: Steps by routine
Steps over, out of and to an address SHALL work with near and far calls, with interrupts, and with routines that remove their own arguments. A repeated instruction SHALL be one step.

#### Scenario: Over a far call
- **WHEN** someone steps over a `CALL` to another segment
- **THEN** it pauses at the instruction after the call

### Requirement: Looking ahead
The debugger SHALL say what the next instruction will do without doing it.

#### Scenario: Before a store
- **WHEN** `MOV [0200],AX` is next
- **THEN** it names the address and the bytes that will be there, and memory hasn't changed

### Requirement: Going back
The debugger SHALL go back any number of steps, as far as the copies it keeps, and SHALL restore registers, memory, files and calls exactly.

#### Scenario: Undoing a file
- **WHEN** a program writes to a file, and someone goes back to before that
- **THEN** the file is as it was
