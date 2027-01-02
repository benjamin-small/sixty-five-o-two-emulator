# Spec Delta

## ADDED Requirements

### Requirement: Protected mode in JavaScript

JavaScript SHALL be able to read and change each segment's base, limit and rights, list the entries of the program's tables, tell which mode the processor is in, and find where an address leads.

#### Scenario: What a selector means
- **WHEN** a script asks for the entry of the selector in `CS`
- **THEN** it gets the segment's base, limit, ring and kind

#### Scenario: Addresses stay numbers
- **WHEN** a script sets a breakpoint at `0x401A2C`
- **THEN** it pauses there in protected mode, with the same call as for a 16-bit program
