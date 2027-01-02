# Spec Delta

## ADDED Requirements

### Requirement: Explain in the console
The console SHALL have an `explain` command that says the same as the page and the command line. Without a name it SHALL explain the next instruction.

#### Scenario: A chip's register
- **WHEN** someone types `explain $D011` in a C64 game
- **THEN** it prints the entry, and what each of its bits is now
