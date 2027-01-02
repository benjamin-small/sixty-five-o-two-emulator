# explanations Specification

## Purpose

Defines the library's short explanations of the 6502, the C64, the NES and the debugger, how apps find the right one, and what keeps them true.

## Requirements

### Requirement: One set of facts
The library SHALL hold a set of entries, each about one thing: an instruction, an addressing mode, a flag, a register, a region of memory, a register of a chip, a board, or an idea. An entry SHALL have a name, a first paragraph that is enough by itself, and MAY have more text, a table of bits, links to other entries and a link to a guide. Any app SHALL be able to read all of it.

#### Scenario: In a terminal and on the page
- **WHEN** someone asks for `LDA` on the page and on the command line
- **THEN** both say the same words, from the same file

#### Scenario: Without the text
- **WHEN** an app uses the C64 or the NES but not the facts
- **THEN** it carries none of their text

### Requirement: Finding an entry
The library SHALL find entries by name, by an instruction, by an address in a computer, and by words in them. An address SHALL lead to the chip register that answers there, also where it repeats, or else to the region.

#### Scenario: A register that repeats
- **WHEN** someone asks about D051 on a C64 whose chips are in view
- **THEN** they get the entry for D011

#### Scenario: Something else is there
- **WHEN** the program has switched the chips away and someone asks about D011
- **THEN** they get an entry about memory, not about the video chip

### Requirement: Numbers from the emulator
The bytes, cycles and flags of an instruction SHALL come from running it, and SHALL NOT be written in an entry.

#### Scenario: A load that can cross a page
- **WHEN** someone asks about `LDA $1234,X`
- **THEN** it says 3 bytes, 4 cycles or 5 into the next page, and that N and Z can change

### Requirement: Nothing missing and nothing untrue
Tests SHALL fail if an opcode, addressing mode, flag, register, region, chip register or board has no entry, if a link leads nowhere, or if an example in an entry doesn't do what the entry says.

#### Scenario: A new board
- **WHEN** someone adds a board without an entry
- **THEN** a test fails, and names the board

#### Scenario: A wrong example
- **WHEN** an entry says that `CMP #$05` with 4 in A sets C
- **THEN** a test fails, and names the entry
