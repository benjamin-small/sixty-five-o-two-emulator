# Spec Delta

## ADDED Requirements

### Requirement: Explain in a terminal
`emu6502 explain` SHALL print the entry for a name or an address, with an instruction's bytes, cycles and flags, and with `--json` as data. If nothing has that name, it SHALL suggest entries that mention it and fail. `emu6502 debug` SHALL have the same command, and say what is so in its machine.

#### Scenario: An instruction
- **WHEN** someone runs `emu6502 explain lda`
- **THEN** it prints what `LDA` does, and its bytes and cycles for each addressing mode

#### Scenario: Not a name
- **WHEN** someone runs `emu6502 explain carry`
- **THEN** it names the C flag among others, and exits with an error
