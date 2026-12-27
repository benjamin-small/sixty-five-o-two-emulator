# cpu Specification

## Purpose

Defines how the emulated NMOS 6502 executes instructions, reacts to its input lines, and exposes its state to the app using it.

## Requirements

### Requirement: Cycle-accurate execution
The processor SHALL advance one clock cycle at a time, and each cycle SHALL perform exactly one bus read or write with the same address, value and direction as an NMOS 6502.

#### Scenario: Indexed read that crosses a page
- **WHEN** `LDA $12FF,X` runs with X = 1
- **THEN** it takes 5 cycles, the fourth reads the uncorrected address `$1200`, and the fifth reads `$1300`

#### Scenario: Public test suite
- **WHEN** the SingleStepTests NMOS 6502 suite is run
- **THEN** registers, memory and every bus cycle match for every case not listed as an exclusion in `docs/testing.md`

### Requirement: All opcodes
The processor SHALL implement all 256 opcodes, including undocumented ones. Opcodes that lock up the real chip SHALL put the processor in a visible jammed state that only a reset or a jump clears.

#### Scenario: Undocumented opcode
- **WHEN** opcode `$A7` (LAX zero page) runs
- **THEN** A and X both hold the value read

#### Scenario: Jam
- **WHEN** opcode `$02` runs
- **THEN** the processor reports that it is jammed and executes no further instructions

### Requirement: Open state
Every register, flag, input line and field of the instruction in progress SHALL be readable and changeable between any two cycles, and execution SHALL continue from the changed state.

#### Scenario: Editing a register mid-program
- **WHEN** an app sets A to `$42` just before `STA $10` starts
- **THEN** `$42` is written to address `$10`

#### Scenario: Jumping mid-instruction
- **WHEN** an app jumps to a new address while an instruction is in progress
- **THEN** that instruction is dropped and the next cycle fetches an opcode from the new address

### Requirement: Preview of the next bus access
The processor SHALL report the next cycle's address, direction and any value to be written without changing any state.

#### Scenario: Looking ahead
- **WHEN** an app asks for the next access and then advances one cycle
- **THEN** the cycle performs exactly the access that was reported

### Requirement: Interrupts and reset
The processor SHALL service reset, NMI and IRQ in 7 cycles through their vectors. NMI SHALL trigger once each time its line becomes active. IRQ SHALL trigger while its line is active and the interrupt-disable flag is clear.

#### Scenario: Interrupt-disable delay
- **WHEN** IRQ is active and `CLI` runs
- **THEN** one more instruction runs before the interrupt is serviced

#### Scenario: NMI takes over a BRK
- **WHEN** NMI becomes active during the first four cycles of `BRK`
- **THEN** execution continues at the NMI vector and the pushed status has the B bit set

### Requirement: RDY line
While RDY is low, the processor SHALL repeat a pending read without advancing, and SHALL still complete pending writes.

#### Scenario: Paused on a read
- **WHEN** RDY is low for 3 cycles before an opcode fetch
- **THEN** the same address is read each time and the instruction starts 3 cycles late
