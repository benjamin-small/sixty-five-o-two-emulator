# Spec Delta

## ADDED Requirements

### Requirement: Reading a program in debug
`emu6502 debug` SHALL be able to say what the next instruction will do, what uses an address, how a routine branches, and which line of source an instruction came from if it is running a program we wrote. People SHALL be able to name addresses, write comments, and load both from a file that the web page saved.

#### Scenario: Names from the page
- **WHEN** someone saves their names on the page and starts `emu6502 debug` with that file
- **THEN** the listing uses them, and `break` takes them in place of an address

#### Scenario: A file with a mistake
- **WHEN** a line in that file can't be read
- **THEN** the command says which line and why, and doesn't start
