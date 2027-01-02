# Agent instructions

This is a 6502 emulator library in Rust with apps built on top, and the start of a PC
that runs DOS programs. People use it
to learn, so clarity matters more than speed.

## Before changing anything

1. Read `docs/architecture.md`. Its rules are binding.
2. Look in `openspec/specs` for what the code must do, and `openspec/changes`
   for work in progress.
3. For new behavior, write an OpenSpec change and get it approved before
   building. The skills in `.agents/skills` (also linked from
   `.claude/skills`) walk through it.

## Validation

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build -p emu6502-cpu -p emu6502-machine -p emu6502-c64 -p emu6502-nes -p emu6502-roms -p emu6502-facts -p emu6502-lessons -p emu6502-x86 -p emu6502-pc --target wasm32-unknown-unknown
OPENSPEC_TELEMETRY=0 npx -y @fission-ai/openspec@2.4.2 validate --all --strict
```

If you changed `crates/cpu`, `crates/c64`, `crates/nes`, `crates/facts`, `crates/x86` or `crates/pc`, also run the full suites:

```sh
./scripts/fetch-test-suites.sh   # about 2.6 GB, once
cargo test --release -p emu6502-cpu --test full_suites -- --ignored
cargo test --release -p emu6502-facts --test measured -- --ignored
cargo test --release -p emu6502-c64 --test lorenz -- --ignored
cargo test --release -p emu6502-c64 --test vice -- --ignored
cargo test --release -p emu6502-c64 --test vice_sound -- --ignored
cargo test --release -p emu6502-nes --test suites -- --ignored
cargo test --release -p emu6502-x86 --test suite every_case -- --ignored
cargo test --release -p emu6502-x86 --test test386 -- --ignored
cargo test --release -p emu6502-pc --test games -- --ignored
```

If you changed `crates/wasm`, `crates/wasm-pc`, `crates/js`, `crates/facts`, `crates/lessons`, `web/ui`, or a library crate's public fields:

```sh
wasm-pack build crates/wasm --target web
wasm-pack build crates/wasm-pc --target web
node --test crates/wasm/tests/api.test.mjs crates/wasm/tests/nes.test.mjs crates/wasm/tests/facts.test.mjs crates/wasm/tests/lessons.test.mjs crates/wasm-pc/tests/pc.test.mjs
cd web/ui && pnpm install && pnpm check && pnpm test && pnpm test:browser
```

If you changed a video test program in `crates/c64/tests/video`, retake its
picture with `./scripts/vice/make-references.sh`, which needs Docker. Don't
retake pictures to make a failing test pass.

If you changed a game or BASIC in `roms`, run `./scripts/build-games.sh`, then the tests,
then retake its picture the same way if play changed on purpose.

If you changed `roms/dos`, `roms/keepers-light` or `roms/crossing`, run `./scripts/build-dos.sh`, then
`./scripts/dosbox/make-references.sh`, which needs Docker. Run that one too after changing
`crates/pc/tests/tools/cases.txt`, but never to make a failing test pass.

`emu6502 run|trace|disasm --json` is a quick way to check a program's behavior;
see `docs/cli.md`.

## Constraints

- Library crates stay `no_std` with no runtime dependencies.
- Keep state public and documented. Don't add access only our own apps can use.
- One tick is one clock cycle. On a PC it is one instruction.
- Write the failing test first.
- Never commit Commodore ROMs, commercial games, or GPL test suites. That goes for DOS games too.
- Don't add an MCP server.
- Tick off tasks in the change's `tasks.md` as they are finished, and keep docs
  and tests in step with behavior.
