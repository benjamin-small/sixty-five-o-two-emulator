#!/usr/bin/env bash
# Build the DOS program in roms/dos. Run this after changing it. Microsoft's assembler and
# linker do the work, and they are DOS programs too: they run in our own emulator.
set -euo pipefail
cd "$(dirname "$0")/.."

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
mkdir "$work/source" "$work/object"

cargo build --quiet --release -p emu6502-cli
emu6502="${CARGO_TARGET_DIR:-target}/release/emu6502"
tools=crates/roms/ms-dos

# DOS ends lines with a return and a new line.
awk '{ sub(/\r$/, ""); printf "%s\r\n", $0 }' roms/dos/count.asm >"$work/source/COUNT.ASM"
"$emu6502" run "$tools/MASM.EXE" --folder "$work/source" --save-changes "$work/object" -- 'COUNT;'
"$emu6502" run "$tools/LINK.EXE" --folder "$work/object" --save-changes "$work/program" -- 'COUNT;'
mkdir -p crates/roms/dos
cp "$work/program/COUNT.EXE" crates/roms/dos/COUNT.EXE
echo "COUNT.EXE: $(wc -c <crates/roms/dos/COUNT.EXE | tr -d ' ') bytes"
