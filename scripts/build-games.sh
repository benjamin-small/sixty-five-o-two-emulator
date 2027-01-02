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

# Assemble one program: its name, and what its file ends in. Write down which line of
# source each of its bytes came from too.
assemble() {
  source="roms/$1"
  ca65 -g -I "$source" -I roms/shared "$source/main.s" -o "$work/$1.o"
  ld65 -C "$source"/*.cfg "$work/$1.o" -o "$work/$1.$2" -Ln "$work/$1.vice" \
    --dbgfile "$work/$1.dbg"
  awk -f scripts/source-lines.awk "$work/$1.dbg" >"$work/$1.lines"
}

for name in pellet-eater turnip-patrol koi-pond basic; do
  out="crates/roms/$name"
  mkdir -p "$out"
  assemble "$name" prg
  # The linker writes "al 000810 .start". Keep the routines and variables,
  # whose names are in lower case, as "0810 start".
  sed -nE 's/^al 00([0-9A-F]{4}) \.([a-z][a-z0-9_]*)$/\1 \2/p' "$work/$name.vice" |
    LC_ALL=C sort >"$work/$name.names"
  # Say which are routines, as "0810 start code", how many bytes the others
  # have, as "0002 turns 2", and where all the code is.
  awk -v ranges="$work/$name.code" -f scripts/code-or-data.awk \
    "$work/$name.dbg" "$work/$name.names" >"$work/$name.labels"
  cp "$work/$name.prg" "$work/$name.labels" "$work/$name.lines" "$out/"
  cp "$work/$name.code" crates/roms/tests/
  echo "$name: $(wc -c <"$out/$name.prg" | tr -d ' ') bytes"
done

# NES cartridges have banks, which share addresses. Do each on its own, and write
# its number first: "2:8011 move code". The last one is always in view, and so is
# memory, so those need no number.
for cartridge in deep-roots:16384 night-train:8192 stained-glass:8192; do
  name="${cartridge%:*}"
  bank_size="${cartridge#*:}"
  out="crates/roms/$name"
  mkdir -p "$out"
  assemble "$name" nes
  : >"$work/$name.labels"
  : >"$work/$name.code"
  # The fifth byte says how many times 16 KB the program is. Shapes come after it.
  last=$(($(od -An -tu1 -j4 -N1 "$work/$name.nes") * 16384 / bank_size - 1))
  for bank in $(seq 0 "$last"); do
    awk -v bank="$bank" -v fixed_bank="$last" -v bank_size="$bank_size" -f scripts/names-in-bank.awk "$work/$name.dbg" |
      LC_ALL=C sort >"$work/bank.names"
    : >"$work/bank.code"
    prefix="$bank:"
    if [ "$bank" = "$last" ]; then prefix=""; fi
    awk -v ranges="$work/bank.code" -v bank="$bank" -v fixed_bank="$last" -v bank_size="$bank_size" \
      -f scripts/code-or-data.awk "$work/$name.dbg" "$work/bank.names" |
      sed "s/^/$prefix/" >>"$work/$name.labels"
    sed "s/^/$bank:/" "$work/bank.code" >>"$work/$name.code"
  done
  cp "$work/$name.nes" "$work/$name.labels" "$work/$name.lines" "$out/"
  cp "$work/$name.code" crates/roms/tests/
  echo "$name: $(wc -c <"$out/$name.nes" | tr -d ' ') bytes"
done
