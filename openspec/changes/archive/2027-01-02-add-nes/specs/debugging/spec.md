# Spec Delta

## ADDED Requirements

### Requirement: Breakpoints for one bank
A breakpoint SHALL be able to name a bank, and SHALL then pause only while that bank is showing at its address. One without a bank SHALL work as before.

#### Scenario: Same address, two routines
- **WHEN** banks 1 and 2 both have code at `$8000`, and a breakpoint is for bank 2
- **THEN** the machine runs past `$8000` in bank 1, and pauses there in bank 2
