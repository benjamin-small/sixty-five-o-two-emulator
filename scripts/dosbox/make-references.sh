#!/usr/bin/env bash
# Run Microsoft's DOS tools and our own DOS programs in DOSBox, and keep what they print and
# write in crates/pc/tests/tools/expected. A test in crates/pc runs the same in our own PC.
# DEBUG isn't among them: what it prints in DOSBox 0.74-3 are only zeros, and it never ends.
#
# Run this after changing crates/pc/tests/tools/cases.txt, roms/dos, roms/keepers-light or
# roms/crossing.
# Needs Docker.
#
# Don't run it to make a failing test pass.
set -euo pipefail
cd "$(dirname "$0")/../.."

tests=crates/pc/tests/tools
work="$(mktemp -d "$PWD/target/dosbox.XXXXXX")" # where Docker may read it
trap 'rm -rf "$work"' EXIT
mkdir "$work/c"
cp crates/roms/ms-dos/*.COM crates/roms/ms-dos/*.EXE crates/roms/crossing/*.COM \
  "$tests"/files/* "$work/c/"
for file in roms/dos/*.asm roms/keepers-light/*.asm roms/keepers-light/*.inc; do
  awk '{ sub(/\r$/, ""); printf "%s\r\n", $0 }' "$file" \
    >"$work/c/$(basename "$file" | tr '[:lower:]' '[:upper:]')"
done
before="$(ls "$work/c")"

# A batch file that runs each case, and then notes how it ended. DOS can only say whether a
# code is at least some number, so ask about each.
{
  printf '@echo off\r\nc:\r\n'
  grep -v '^#' "$tests/cases.txt" | while read -r name program rest; do
    printf '%s %s > %s.OUT\r\n' "$program" "$rest" "$name"
    printf 'set CODE=0\r\n'
    for code in $(seq 1 64); do
      printf 'if errorlevel %s set CODE=%s\r\n' "$code" "$code"
    done
    # Without a space, a digit in front of > would be a handle.
    printf 'echo %%CODE%% > %s.COD\r\n' "$name"
  done
  printf 'exit\r\n'
} >"$work/c/RUN.BAT"
# Without programs that hand out the memory above 1 MB, the BIOS says how much there is.
printf '[dosbox]\nmachine=vgaonly\n[dos]\nxms=false\nems=false\n[cpu]\ncycles=max\n[autoexec]\nmount c /work/c\nc:\nRUN.BAT\nexit\n' >"$work/dosbox.conf"

docker build --quiet --tag emu6502-dosbox scripts/dosbox >/dev/null
docker run --rm --volume "$work:/work" --user "$(id -u):$(id -g)" --env HOME=/tmp \
  --env SDL_VIDEODRIVER=dummy --env SDL_AUDIODRIVER=dummy emu6502-dosbox \
  timeout -s KILL 60 dosbox -conf /work/dosbox.conf >"$work/log" 2>&1 || {
  tail -20 "$work/log" >&2
  exit 1
}

rm -rf "$tests/expected"
mkdir -p "$tests/expected"
for file in "$work"/c/*; do
  name="$(basename "$file")"
  # Files that were there at the start are not results.
  grep -qx "$name" <<<"$before"$'\nRUN.BAT' || cp "$file" "$tests/expected/$name"
done
ls "$tests/expected" | wc -l | xargs echo "files:"
