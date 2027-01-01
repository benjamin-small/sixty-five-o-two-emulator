#!/usr/bin/env bash
# Build our DOS programs, in roms/dos and roms/keepers-light. Run this after changing one.
# Microsoft's assembler and linker do the work, and they are DOS programs too: they run in our
# own emulator.
set -euo pipefail
cd "$(dirname "$0")/.."

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

cargo build --quiet --release -p emu6502-cli
emu6502="${CARGO_TARGET_DIR:-target}/release/emu6502"
tools=crates/roms/ms-dos

# Build one program: its name in DOS, its folder in roms, and what to tell the assembler and
# the linker.
build() {
  local name="$1" source="roms/$2" out="crates/roms/$2" here="$work/$1"
  mkdir -p "$here/source" "$out"
  # DOS has names in capitals, and ends lines with a return and a new line.
  for file in "$source"/*.asm "$source"/*.inc; do
    [ -e "$file" ] || continue
    awk '{ sub(/\r$/, ""); printf "%s\r\n", $0 }' "$file" \
      >"$here/source/$(basename "$file" | tr '[:lower:]' '[:upper:]')"
  done
  "$emu6502" run "$tools/MASM.EXE" --folder "$here/source" --save-changes "$here/object" -- "$3"
  "$emu6502" run "$tools/LINK.EXE" --folder "$here/object" --save-changes "$here/program" -- "$4"
  cp "$here/program"/* "$out/"
  echo "$name.EXE: $(wc -c <"$out/$name.EXE" | tr -d ' ') bytes"
}

build COUNT dos 'COUNT;' 'COUNT;'
# /MX keeps the names of its routines and variables as they are written, and /MAP lists them.
build KEEPER keepers-light '/MX KEEPER;' 'KEEPER,KEEPER,KEEPER/MAP;'
