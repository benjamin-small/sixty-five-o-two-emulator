# Tasks

## 1. Test data

- [x] 1.1 Script that downloads the full SingleStepTests NMOS suite and Dormann's functional test at pinned versions
- [x] 1.2 Commit a small SingleStepTests sample covering all 256 opcodes, with its license
- [x] 1.3 Test harness that checks registers, memory and every bus cycle

## 2. Opcode table and disassembler

- [x] 2.1 Opcode table for all 256 opcodes: name, addressing mode, whether undocumented
- [x] 2.2 Disassembler, tested for every addressing mode and for wrap-around

## 3. Processor

- [x] 3.1 Stages, `next_access` and `tick` for reads, writes and read-modify-write in every addressing mode
- [x] 3.2 Branches, jumps, subroutines and the stack
- [x] 3.3 Arithmetic, including decimal mode
- [x] 3.4 Undocumented opcodes and jams
- [x] 3.5 Reset, NMI, IRQ and BRK, with hand-written cycle tests
- [x] 3.6 RDY line
- [x] 3.7 Tests that edit state between cycles, and `jump_to`

## 4. Machine

- [x] 4.1 `Machine` interface with run control, `peek`, `poke`, `bus_read`, `bus_write`
- [x] 4.2 Activity recording
- [x] 4.3 Flat 64K RAM machine with named memory areas
- [x] 4.4 Snapshot and replay tests
- [x] 4.5 Runnable examples in the API docs

## 5. Command line tool

- [x] 5.1 Loading files, and readable errors
- [x] 5.2 `run`, `trace` and `disasm`, with JSON output
- [x] 5.3 `debug` prompt
- [x] 5.4 Sample program, and `docs/cli.md`

## 6. Verify

- [x] 6.1 Full SingleStepTests suite and Dormann's functional test pass locally and in CI
- [x] 6.2 Speed benchmark with recording on, and measured coverage, in `docs/testing.md`
- [x] 6.3 Library crates build for wasm32; tests pass on Linux, macOS and Windows
