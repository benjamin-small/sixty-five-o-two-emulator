# Testing

## Current coverage

Measured on 2026-12-27, when the repository held only its starting code:
**92.68% line coverage**. Reproduce it with
[cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov):

```sh
cargo llvm-cov --workspace --summary-only
```

## What is tested

The tests cover the processor's status flags. The CPU suites arrive with the
`add-cpu-core` change.
