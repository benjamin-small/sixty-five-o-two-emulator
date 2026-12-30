#!/usr/bin/env bash
# Play the notes in crates/c64/tests/notes/notes.txt in VICE, and write down how loud each
# is in each octave. Run this after adding or changing a note. Needs Docker.
#
# Give a folder to keep VICE's recordings there, to listen to.
set -euo pipefail
cd "$(dirname "$0")/../.."

work="${1:-$(mktemp -d)}"
mkdir -p "$work"
work="$(cd "$work" && pwd)"
export NOTES="$work"
cargo test --quiet --release -p emu6502-c64 --test against_vice -- --ignored write_programs >/dev/null

docker build --quiet --tag emu6502-vice scripts/vice >/dev/null
# VICE writes an empty file if it runs faster than a real C64, so do many at once.
docker run --rm --volume "$PWD:/repo:ro" --volume "$work:/work" --user "$(id -u):$(id -g)" \
  --env HOME=/tmp emu6502-vice bash -c 'cd /repo;
    ls /work/*.prg | sed "s/\.prg$//" |
      xargs -P 8 -I "{}" /repo/scripts/vice/record-vice.sh "{}.prg" "{}.wav" 20000000'

cargo test --quiet --release -p emu6502-c64 --test against_vice -- --ignored measure_recordings >/dev/null
echo "wrote crates/c64/tests/notes/vice.txt"
