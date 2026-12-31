# Spec Delta

## ADDED Requirements

### Requirement: DOS programs
`run`, `trace`, `disasm` and `debug` SHALL accept `.COM` and `.EXE` files, and run them on a PC without being told. Whatever follows `--` SHALL be the program's arguments.

#### Scenario: Sorting
- **WHEN** someone runs `emu6502 run SORT.EXE --input names.txt`
- **THEN** it prints the lines of that file in order, as DOS would

#### Scenario: For scripts
- **WHEN** someone adds `--json` to `run`
- **THEN** the result has the exit code, why it stopped, the registers, and what was printed

### Requirement: A folder to work in
`--folder` SHALL give the program a copy of the files in a folder. `--save-changes` SHALL write the files that it made or changed into another folder, and SHALL NOT replace a file there.

#### Scenario: Without saving
- **WHEN** a program writes `HELLO.OBJ`, and `--save-changes` isn't given
- **THEN** no file is written, and the command says that `HELLO.OBJ` was made

#### Scenario: A file is in the way
- **WHEN** the folder for the changes already has a `HELLO.OBJ`
- **THEN** the command says so and writes nothing

### Requirement: Watching requests
`trace` SHALL be able to print only what a program asks of DOS and the BIOS, with names.

#### Scenario: Which files does it open?
- **WHEN** someone runs `emu6502 trace MASM.EXE --requests`
- **THEN** each line names a request, such as opening a file, with the file's name and how it went
