# javascript-api Specification

## Purpose

Defines how JavaScript runs, inspects and changes the emulated C64, NES and PC.

## Requirements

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

### Requirement: The debugger in JavaScript
JavaScript SHALL be able to use everything the library's debugger offers, and read and change its breakpoints, its record of calls and its map of code.

#### Scenario: Writing another page
- **WHEN** someone writes their own page with only the published JavaScript API
- **THEN** it can do everything our page's debugger does

### Requirement: An NES in JavaScript
JavaScript SHALL have an `Nes` class with the same running, debugging and memory methods as `C64`, and every part of the console and cartridge readable and changeable.

#### Scenario: Watching a bank
- **WHEN** a script reads `nes.programWindows()` before and after a switch
- **THEN** it sees the bank change

### Requirement: Sound in JavaScript
JavaScript SHALL be able to choose a rate, take samples in the form browsers play, mute voices, read what each one plays or why it is silent, and read every part of the sound chip and its latest writes. Both classes SHALL have the same methods for this.

#### Scenario: Taking samples
- **WHEN** a script turns sound on, runs an NES for one picture and takes the samples
- **THEN** it gets a sixtieth of a second of them, each between -1 and 1, and taking again gives none

#### Scenario: A C64
- **WHEN** a script asks a C64 for its voices, turns sound on, runs it for one picture and takes the samples
- **THEN** there are three voices, and it gets a fiftieth of a second of samples

### Requirement: Sprites in JavaScript
JavaScript SHALL be able to read and change each sprite's state and the records of touches, and to read what the chip read on each cycle and every sprite shown in a picture.

#### Scenario: Moving through a line
- **WHEN** a script steps one cycle at a time through a line with sprites
- **THEN** it can say what the video chip read on each, and when the processor waited

### Requirement: Which screen is where
JavaScript SHALL be able to ask an NES which of its screens shows in each of the four places, and read and change every register of every board.

#### Scenario: Side by side
- **WHEN** a script reads `nes.screens` for a cartridge whose screens are side by side
- **THEN** it gets `[0, 1, 0, 1]`

#### Scenario: Changing a register
- **WHEN** a script changes a bank number on an MMC2 board
- **THEN** the windows show the new bank

### Requirement: Reading a program in JavaScript
JavaScript SHALL be able to look ahead at the next instruction, find what uses an address, and get the blocks of a routine, on a C64 and an NES, with the same answers as in Rust.

#### Scenario: The next instruction
- **WHEN** a script looks ahead at `LDA #$05` on a C64
- **THEN** the answer says that A will be 5 after 2 cycles, and A is still what it was

### Requirement: Facts in JavaScript
JavaScript SHALL be able to read the entries, find them in all the ways that Rust can, and measure an instruction. The text SHALL be a file apart from the WebAssembly, so that a page can fetch it when it likes.

#### Scenario: A page of someone else
- **WHEN** a script hands the text to the library and asks for `flag/z`
- **THEN** it gets the name, the paragraphs and the links as plain values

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
