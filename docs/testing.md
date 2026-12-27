# Testing

## Current coverage

Measured on 2026-12-27: **93.12% line coverage** across the workspace.
Reproduce it with [cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov):

```sh
cargo llvm-cov --workspace --summary-only
```

## What is tested

`cargo test --workspace` runs offline and covers:

- **Every opcode, cycle by cycle.** Ten cases for each of the 256 opcodes,
  sampled from [SingleStepTests](https://github.com/SingleStepTests/65x02)
  (MIT). Each checks the registers, memory, and the address, value and
  direction of every bus cycle.
- **Reset, NMI, IRQ, BRK and RDY.** The public suites leave these out, so the
  tests are written by hand from published descriptions of the chip.
- **Open state.** Registers, flags, memory and the instruction in progress are
  changed between cycles, and the program carries on from the change.
- **The machine library.** Breakpoints, limits, activity counts, and replaying
  from a saved machine.
- **The command line tool**, by running the real program.

## The full CPU suites

These run in CI on every pull request. To run them yourself, download about
1 GB of test data once:

```sh
./scripts/fetch-test-suites.sh
cargo test --release -p emu6502-cpu --test full_suites -- --ignored
```

- **SingleStepTests, NMOS 6502:** all 2,560,000 cases pass. There are no
  exclusions. A few undocumented opcodes (ANE and LXA) vary between real
  chips; we use the same constant the suite does.
- **[Klaus Dormann's functional test](https://github.com/Klaus2m5/6502_65C02_functional_tests):**
  passes. It is GPL licensed, so it is downloaded and never committed.

On Windows, run the script from Git Bash.

## Speed

A real C64 runs about 985,000 cycles per second. Measured on 2026-12-27 on an
Apple silicon Mac:

| Build | Recording activity | Not recording |
|---|---|---|
| Native | 184 times a real C64 | 208 times |
| WebAssembly, in Node.js | 106 times | 158 times |

The WebAssembly figures come from a throwaway harness; the web build will
bring its own. For the native ones:

```sh
cargo run --release -p emu6502-machine --example speed
```
