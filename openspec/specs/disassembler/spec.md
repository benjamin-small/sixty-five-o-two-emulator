# disassembler Specification

## Purpose

Turns bytes in memory into readable 6502 assembly so people and tools can see what a program is doing.

## Requirements

### Requirement: Disassemble any address
The disassembler SHALL turn the bytes at any address into an instruction with its address, bytes, name and operand, for all 256 opcodes, reading memory without side effects.

#### Scenario: Branch target
- **WHEN** the bytes `D0 FB` at `$0605` are disassembled
- **THEN** the text is `BNE $0602`

#### Scenario: End of memory
- **WHEN** an instruction starts at `$FFFF`
- **THEN** its operand bytes wrap around to `$0000`

### Requirement: Mark undocumented opcodes
The disassembler SHALL say whether an opcode is undocumented.

#### Scenario: Undocumented opcode
- **WHEN** the byte `$A7` is disassembled
- **THEN** the instruction is named `LAX` and marked undocumented

### Requirement: Agree with the processor
The disassembler SHALL report the same instruction length the processor consumes.

#### Scenario: Every opcode
- **WHEN** each opcode that neither jumps nor jams is disassembled and also executed
- **THEN** the program counter moves by the disassembled length
