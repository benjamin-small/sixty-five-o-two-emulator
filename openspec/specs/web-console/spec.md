# web-console Specification

## Purpose

Defines the web page's command prompt for inspecting and changing the running machine.

## Requirements

### Requirement: Console in every view
The page SHALL have a console that opens and closes without changing the view or the machine. It SHALL NOT be downloaded until first opened.

#### Scenario: Never opened
- **WHEN** someone plays without opening the console
- **THEN** none of its files are requested

#### Scenario: Same machine
- **WHEN** someone types `poke lives 9` during Pellet Eater
- **THEN** the memory panel shows 9 there, and losing a life leaves eight

### Requirement: Debugger commands
The console SHALL offer the commands of `emu6502 debug` with the same meaning, except those for leaving it. It SHALL also offer commands to pause, to list the routines using the most time, to find routines and variables by name, and to pause when a byte of memory changes. `continue` SHALL return at once, and changing something SHALL NOT pause a running machine. Pausing, stepping and breakpoints SHALL be reflected in the page's controls and panels.

#### Scenario: Same results as the command line tool
- **WHEN** the same program is stepped, changed and inspected with the same commands in both
- **THEN** the registers and memory they report agree

#### Scenario: Stopping at a routine
- **WHEN** someone types `break bank_pellets` and the hamster reaches its nest with pellets
- **THEN** the machine pauses there and the console, code panel and pause button show it

#### Scenario: Finding what changes a byte
- **WHEN** someone types `watch lives` and an owl catches the hamster
- **THEN** the machine pauses after the instruction that changed it, and the console says which instruction and routine that was

#### Scenario: Changing a running game
- **WHEN** someone types `poke lives 9` while the game is running
- **THEN** the game keeps running, with nine lives

### Requirement: Names and addresses
Commands SHALL accept a hexadecimal address or, for bundled programs, the name of a routine or variable.

#### Scenario: Dollar sign
- **WHEN** someone opens the console
- **THEN** it says that addresses are typed without a `$`, with an example

#### Scenario: Completing a name
- **WHEN** someone types `break bank` and presses Tab
- **THEN** it becomes `break bank_pellets`

### Requirement: Results that can be piped
Commands that report something SHALL return structured values, so the console's own filters work on them.

#### Scenario: The busiest few
- **WHEN** someone types `hot | head 5`
- **THEN** a table of five routines with their share of the time is shown

### Requirement: Suggestions that fit
The commands the console suggests when it opens SHALL work in the program that is running then. When a program with other suggestions starts, it SHALL show those.

#### Scenario: Opened during Turnip Patrol
- **WHEN** someone opens the console while Turnip Patrol runs
- **THEN** it suggests commands that use that game's own names, and each of them works

#### Scenario: Switching games
- **WHEN** someone has used the console in Pellet Eater, then chooses Turnip Patrol
- **THEN** the console says what is running now, and suggests that game's commands

#### Scenario: A program without names
- **WHEN** someone opens the console while running a file of their own
- **THEN** it suggests only commands that need no names

### Requirement: Commands for reading a program
The console SHALL have commands that say what the next instruction will do, list what uses an address, list a routine's blocks, show source, and add, change and remove names and comments. Those that `emu6502 debug` has too SHALL have the same words.

#### Scenario: Who writes to it
- **WHEN** someone types `uses lives` while Pellet Eater runs
- **THEN** they get a table of the instructions that name it, which the console's own filters work on

### Requirement: Explain in the console
The console SHALL have an `explain` command that says the same as the page and the command line. Without a name it SHALL explain the next instruction.

#### Scenario: A chip's register
- **WHEN** someone types `explain $D011` in a C64 game
- **THEN** it prints the entry, and what each of its bits is now
