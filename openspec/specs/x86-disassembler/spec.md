# x86-disassembler Specification

## Purpose

Defines how the PC's instructions are shown as text.

## Requirements

### Requirement: Every instruction as text
The library SHALL turn the bytes at an address into an instruction, with its length and its text in Intel's order, destination first. Bytes that are no instruction SHALL be shown as data.

#### Scenario: A read through a pointer
- **WHEN** the bytes are `8B 47 02`
- **THEN** the text is `MOV AX,[BX+0002]`, and the length is 3

### Requirement: The same as what runs
The processor and the disassembler SHALL get what an instruction is from one table.

#### Scenario: Lengths agree
- **WHEN** any instruction in the suite runs without jumping
- **THEN** the instruction pointer moves by the length that the disassembler gives
