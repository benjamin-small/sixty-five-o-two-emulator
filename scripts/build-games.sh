#!/usr/bin/env bash
# Assemble the bundled games and BASIC from their source. Run this after changing one.
# Uses ca65, from https://cc65.github.io, if you have it, and Docker if not.
set -euo pipefail
cd "$(dirname "$0")/.."

if ! command -v ca65 >/dev/null; then
  docker build --quiet --tag emu6502-vice scripts/vice >/dev/null
  exec docker run --rm --volume "$PWD:/repo" --user "$(id -u):$(id -g)" \
    emu6502-vice /repo/scripts/build-games.sh
fi

work="$(mktemp -d)"
for name in pellet-eater turnip-patrol basic; do
  source="roms/$name"
  out="crates/roms/$name"
  ca65 -g -I "$source" -I roms/shared "$source/main.s" -o "$work/$name.o"
  ld65 -C "$source"/*.cfg "$work/$name.o" -o "$work/$name.prg" -Ln "$work/$name.vice" \
    --dbgfile "$work/$name.dbg"
  # The linker writes "al 000810 .start". Keep the routines and variables,
  # whose names are in lower case, as "0810 start".
  sed -nE 's/^al 00([0-9A-F]{4}) \.([a-z][a-z0-9_]*)$/\1 \2/p' "$work/$name.vice" |
    LC_ALL=C sort >"$work/$name.names"
  # Say which are routines, as "0810 start code", how many bytes the others
  # have, as "0002 turns 2", and where all the code is.
  awk -v ranges="$work/$name.code" -f scripts/code-or-data.awk \
    "$work/$name.dbg" "$work/$name.names" >"$work/$name.labels"
  cp "$work/$name.prg" "$work/$name.labels" "$out/"
  cp "$work/$name.code" crates/roms/tests/
  echo "$name: $(wc -c <"$out/$name.prg" | tr -d ' ') bytes"
done
