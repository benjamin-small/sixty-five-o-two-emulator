# Spec Delta

## ADDED Requirements

### Requirement: Looking ahead
An app SHALL be able to ask what the next instruction will do, on any machine, without changing the machine. The answer SHALL have each cycle's access, the registers and flags afterwards, how many cycles it takes, and whether an interrupt comes instead.

#### Scenario: Looking changes nothing
- **WHEN** an app looks ahead at an instruction that reads a chip whose value changes when read
- **THEN** the answer has the value it will read, and the chip is as it was

#### Scenario: It comes true
- **WHEN** an app looks ahead and then runs one instruction
- **THEN** every access, register and flag is as the answer said

### Requirement: What uses an address
An app SHALL be able to ask which known instructions name an address, and whether each calls, jumps, branches, reads or writes there. For an instruction that adds X or Y, it SHALL be the address before adding. The answer SHALL leave out uses through a pointer, and the documentation SHALL say so.

#### Scenario: Every write to a variable
- **WHEN** a bundled game runs and an instruction that names a variable writes to it
- **THEN** that instruction is among the uses of the variable

### Requirement: Blocks of a routine
An app SHALL be able to ask for the blocks of a routine from its first address: the instructions in each, and which blocks follow it, for what reason. Leaving for another routine SHALL be told apart from going to another block. It SHALL finish for any contents of memory.

#### Scenario: A loop
- **WHEN** a routine ends with a branch back to its start, then `RTS`
- **THEN** the block with the branch is followed by the first block if taken, and by the one with `RTS` if not

#### Scenario: Nonsense
- **WHEN** an app asks for the blocks at an address that holds data
- **THEN** it gets an answer, with no more blocks than its limit
