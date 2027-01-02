#!/usr/bin/env bash
# Build our DOS programs, in roms/dos, roms/keepers-light and roms/crossing. Run this after
# changing one. Microsoft's assembler and linker do most of the work, and they are DOS programs
# too: they run in our own emulator. They are from before the 386's instructions, so Crossing
# needs Clang.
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

# Crossing. A .COM file is nothing but the program, so take it out of the object file that Clang
# makes. No linker is needed: the source has all its addresses already.
object="$work/crossing.o" out=crates/roms/crossing/CROSSING.COM
clang --target=i386-unknown-none-elf -c roms/crossing/crossing.s -o "$object"
# Read a number of this many bytes at a place in the object file.
number() { od -An -tu"$2" -j"$1" -N"$2" "$object" | tr -d ' '; }
mkdir -p "$(dirname "$out")"
sections="$(number 32 4)" count="$(number 48 2)"
for ((at = sections; at < sections + count * 40; at += 40)); do
  # The one that is code. Its first 256 bytes only stand for the notes that DOS makes.
  if (((($(number $((at + 8)) 4)) & 4) != 0)); then
    start="$(number $((at + 16)) 4)" size="$(number $((at + 20)) 4)"
    tail -c +$((start + 256 + 1)) "$object" | head -c $((size - 256)) >"$out"
  fi
done
echo "CROSSING.COM: $(wc -c <"$out" | tr -d ' ') bytes"
