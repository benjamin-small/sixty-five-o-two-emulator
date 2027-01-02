# Spec Delta

## ADDED Requirements

### Requirement: The same debugger as the page
`emu6502 debug` SHALL offer breakpoints for running, reading, writing and changing, with conditions; stepping over, out and back; and the calls that led here. A command that both have SHALL have the same name and do the same in the web page's console.

#### Scenario: Pausing for a condition
- **WHEN** someone types `break 0610 if x = 3` and then `continue`
- **THEN** it stops at `$0610` with X at 3

#### Scenario: Stepping over
- **WHEN** the next instruction is a `JSR` and someone types `over`
- **THEN** it stops at the instruction after it
