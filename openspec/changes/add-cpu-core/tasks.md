# Tasks

## 1. Test data

- [ ] 1.1 Script that downloads the full SingleStepTests NMOS suite and Dormann's functional test at pinned versions
- [ ] 1.2 Commit a small SingleStepTests sample covering all 256 opcodes, with its license
- [ ] 1.3 Test harness that checks registers, memory and every bus cycle

## 2. Opcode table and disassembler

- [ ] 2.1 Opcode table for all 256 opcodes: name, addressing mode, whether undocumented
- [ ] 2.2 Disassembler, tested for every addressing mode and for wrap-around

## 3. Processor

- [ ] 3.1 Stages, `next_access` and `tick` for reads, writes and read-modify-write in every addressing mode
- [ ] 3.2 Branches, jumps, subroutines and the stack
- [ ] 3.3 Arithmetic, including decimal mode
- [ ] 3.4 Undocumented opcodes and jams
- [ ] 3.5 Reset, NMI, IRQ and BRK, with hand-written cycle tests
- [ ] 3.6 RDY line
- [ ] 3.7 Tests that edit state between cycles, and `jump_to`

## 4. Machine

- [ ] 4.1 `Machine` interface with run control, `peek`, `poke`, `bus_read`, `bus_write`
- [ ] 4.2 Activity recording
- [ ] 4.3 Flat 64K RAM machine with named memory areas
- [ ] 4.4 Snapshot and replay tests
- [ ] 4.5 Runnable examples in the API docs

## 5. Command line tool

- [ ] 5.1 Loading files, and readable errors
- [ ] 5.2 `run`, `trace` and `disasm`, with JSON output
- [ ] 5.3 `debug` prompt
- [ ] 5.4 Sample program, and `docs/cli.md`

## 6. Verify

- [ ] 6.1 Full SingleStepTests suite and Dormann's functional test pass locally and in CI
- [ ] 6.2 Speed benchmark with recording on, and measured coverage, in `docs/testing.md`
- [ ] 6.3 Library crates build for wasm32; tests pass on Linux, macOS and Windows
