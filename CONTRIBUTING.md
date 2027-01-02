# Contributing

## Propose first

Anything that changes behavior starts as an OpenSpec change: a folder in
`openspec/changes` with a proposal, a design, the specs it changes, and a task
list. Open a pull request with just the proposal if you want feedback before
building. Typos, docs and small fixes can skip this.

With Claude Code, run `/openspec-propose "your idea"`. With Codex, use
`$openspec-propose`. By hand, copy the shape of one in
`openspec/changes/archive`, where finished changes go once `openspec/specs` says
what they added. Node.js 22 or newer is needed for the OpenSpec tool:

```sh
npx @fission-ai/openspec@2.4.2 list
npx @fission-ai/openspec@2.4.2 validate --all --strict
```

OpenSpec collects anonymous usage counts. Set `OPENSPEC_TELEMETRY=0` to turn
that off. If you run its `init` or `update` yourself, keep `--scope project`,
or it installs its skills for every project on your computer.

## Check your work

Rust 1.87 or newer:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build -p emu6502-cpu -p emu6502-machine -p emu6502-c64 -p emu6502-nes -p emu6502-roms -p emu6502-facts -p emu6502-lessons -p emu6502-x86 -p emu6502-pc --target wasm32-unknown-unknown
```

The last command needs `rustup target add wasm32-unknown-unknown`. If you
changed `crates/cpu`, also run the [full CPU suites](docs/testing.md#the-full-suites).

If you changed `crates/wasm`, `crates/wasm-pc`, `crates/lessons` or `web/ui`, follow the
[web page's guide](web/ui/README.md).

If you changed a game or BASIC in `roms`, run `./scripts/build-games.sh` and commit what
it builds. It needs [ca65](https://cc65.github.io) or Docker.

Keep pull requests focused, and include tests and docs for changed behavior.
Never add ROMs or games you don't have the right to publish; the
[roadmap](docs/ROADMAP.md#what-we-can-bundle) explains what is allowed.
