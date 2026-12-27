# Proposal

## Why

Everything planned for this project, from a playable Commodore 64 to a page
that shows a processor thinking, needs a 6502 that is correct on every clock
cycle and open enough to watch and change while it runs. This change builds
that foundation and a command line tool to use it.

## What Changes

- Add a cycle-accurate NMOS 6502 covering all 256 opcodes, including the
  undocumented ones real programs use.
- Add a disassembler that shares the processor's opcode table.
- Add a machine interface for running, inspecting and editing, with a plain
  64K RAM machine as its first implementation.
- Add `emu6502`, a command line tool with `run`, `trace`, `disasm` and `debug`.
- Check the processor against public test suites, cycle by cycle.

Out of scope: the C64, any screen or keyboard, the web page, an assembler, and
other processor variants such as the 65C02.

## Capabilities

### New Capabilities

- `cpu`: how the processor executes, takes interrupts, and exposes its state.
- `disassembler`: turning bytes back into readable assembly.
- `machine`: running, inspecting, editing and recording a whole machine.
- `cli`: the `emu6502` command line tool.

### Modified Capabilities

None.

## Impact

- New code in `crates/cpu`, `crates/machine` and `crates/cli`.
- The library crates have no runtime dependencies. The command line tool uses
  `clap` and `serde_json`; tests use `serde_json`.
- CI downloads about 1 GB of test data once and caches it. A small sample is
  committed so `cargo test` works offline.
