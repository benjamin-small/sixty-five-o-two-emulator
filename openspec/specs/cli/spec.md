# cli Specification

## Purpose

Lets people and scripts run, trace, disassemble and debug 6502 programs from a terminal on macOS, Windows and Linux.

## Requirements

### Requirement: Load programs
The tool SHALL load `.prg` files at the address in their first two bytes, and any other file at an address the user can choose, defaulting to `$0600`. Problems SHALL be reported as a readable message with a non-zero exit code.

#### Scenario: Missing file
- **WHEN** the named file does not exist
- **THEN** the tool prints which file could not be read and exits with a non-zero code

#### Scenario: Program too large
- **WHEN** a file would run past `$FFFF`
- **THEN** the tool refuses to load it and says why

### Requirement: Run a program
`emu6502 run` SHALL run until BRK, a jam, an endless jump to itself, a chosen address, or a cycle limit, then report why it stopped and the final registers.

#### Scenario: Program ends with BRK
- **WHEN** a program reaches BRK
- **THEN** the tool reports BRK as the reason and prints the registers

### Requirement: Trace a program
`emu6502 trace` SHALL print each instruction with the registers before it runs, or each clock cycle with its bus access.

#### Scenario: Cycle trace
- **WHEN** a program is traced by cycle
- **THEN** each line shows the cycle number, address, value, direction and stage

### Requirement: Disassemble a program
`emu6502 disasm` SHALL print a listing of the loaded file.

#### Scenario: Listing
- **WHEN** a file holding `A2 00 E8` is disassembled at `$0600`
- **THEN** the listing shows `LDX #$00` at `$0600` and `INX` at `$0602`

### Requirement: Debug a program
`emu6502 debug` SHALL offer a prompt that steps by instruction or cycle, runs to breakpoints, and shows or changes registers, flags and memory. It SHALL accept commands from a pipe.

#### Scenario: Changing a register
- **WHEN** the user sets A to `42` and steps an instruction that stores A
- **THEN** memory holds `$42`

#### Scenario: Unknown command
- **WHEN** the user types something the prompt does not know
- **THEN** it says so, suggests `help`, and keeps running

### Requirement: Output for scripts
`run`, `trace` and `disasm` SHALL offer documented JSON output.

#### Scenario: JSON run result
- **WHEN** a program is run with JSON output
- **THEN** the output is one JSON object holding the stop reason, cycle count and registers
