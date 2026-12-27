# sixty-five-o-two-emulator

[![CI](https://github.com/benjamin-small/sixty-five-o-two-emulator/actions/workflows/ci.yml/badge.svg)](https://github.com/benjamin-small/sixty-five-o-two-emulator/actions/workflows/ci.yml)

This is a 6502 emulator you can see inside. The 6502 is the processor that ran
the Commodore 64, the Apple II and the NES. This project provides a Rust
library that imitates it one clock cycle at a time, with every register, flag
and byte of memory open to read and change while it runs.

It is built for learning and playing. The goal is a web page where you land on
a game already running on an emulated Commodore 64, then slow it down until
you are watching the processor think.

**Status: early.** The processor is being built now. There is no web page or
screen yet. See the [roadmap](docs/ROADMAP.md).

## Getting started

Requires Rust 1.87 or newer.

```sh
git clone https://github.com/benjamin-small/sixty-five-o-two-emulator
cd sixty-five-o-two-emulator
cargo test
cargo run -p emu6502-cli
```

## How it fits together

| Folder | What it is |
|---|---|
| `crates/cpu` | The 6502 itself, and a disassembler |
| `crates/machine` | The interface apps use to run, inspect and edit a machine |
| `crates/cli` | `emu6502`, the command line tool |
| `openspec` | What the project must do, and changes in progress |

The library never opens files, reads the clock or talks to a browser. Apps do
that, which is how one library can serve a web page, a terminal and a desktop
window. [docs/architecture.md](docs/architecture.md) has the rules.

## Contributing, with or without an agent

Changes start as a short proposal in `openspec/changes`, written in plain
Markdown. The repository includes [OpenSpec](https://github.com/Fission-AI/OpenSpec)
skills for Claude Code and Codex, and `AGENTS.md` for any other coding agent.
Start with [CONTRIBUTING.md](CONTRIBUTING.md).

## More

- [Architecture](docs/architecture.md)
- [Roadmap, and what we can legally bundle](docs/ROADMAP.md)
- [Testing](docs/testing.md)
- [Configuration](docs/configuration.md)
- [Releases](docs/releases.md)

## License

MIT. See [LICENSE](LICENSE).
