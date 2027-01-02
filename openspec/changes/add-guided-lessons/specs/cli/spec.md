# Spec Delta

## ADDED Requirements

### Requirement: Finishing a picture in the debugger
`emu6502 debug` SHALL be able to run a C64 or an NES until its picture is finished, once or several times, with the same command as the web page's console.

#### Scenario: One picture
- **WHEN** someone debugging a C64 program types `frame`
- **THEN** it stops when the picture is finished, or sooner at a breakpoint

#### Scenario: A machine with no picture
- **WHEN** someone types `frame` on the flat machine
- **THEN** it says that this machine has no picture
