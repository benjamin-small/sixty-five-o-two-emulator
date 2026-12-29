#!/usr/bin/env bash
# Run VICE's own video test programs in VICE, and fill in the checksums of their pictures
# in crates/c64/tests/vice/programs.txt. Only those that have no checksum yet are run, so
# one that is there never changes by accident. Needs Docker and Rust, and the programs,
# from fetch-test-suites.sh.
#
# VICE takes a different time to start a program each time, and a few programs draw
# something else depending on it. So each is run 20 times, and all its pictures count.
#
# With --pictures it changes no checksums. It takes every picture once and keeps it beside
# the programs, so that a test that fails can say how many pixels differ, and you can look.
set -euo pipefail
cd "$(dirname "$0")/../.."
list=crates/c64/tests/vice/programs.txt

if [ "${1:-}" = --inside ]; then
  one() {
    local picture="/pictures/$3/${1//\//-}.png"
    # Running out of cycles is how some of them end, so only a missing picture is an error.
    scripts/vice/run-vice.sh "/programs/$1.prg" "$picture" "$2" >/dev/null 2>&1 || true
    [ -s "$picture" ] || { echo "$1: failed" >&2; exit 1; }
  }
  export -f one
  for run in $(seq "$3"); do
    mkdir -p "/pictures/$run"
    grep -v '^#' "$list" | grep "$2" | cut -d ' ' -f 1,2 | sed "s/\$/ $run/" |
      xargs -P 4 -I '{}' bash -euo pipefail -c 'one {}'
    echo "run $run of $3 done"
  done
  exit
fi

suites="${EMU6502_TEST_SUITES:-$PWD/.cache/test-suites}"
if [ "${1:-}" = --pictures ]; then
  which=. runs=1 pictures="$suites/vice/pictures"
  mkdir -p "$pictures"
else
  which=' picture$' runs=20 pictures="$(mktemp -d)"
fi
docker build --quiet --tag emu6502-vice scripts/vice >/dev/null
docker run --rm --volume "$PWD:/repo:ro" --volume "$suites/vice:/programs:ro" \
  --volume "$pictures:/pictures" --user "$(id -u):$(id -g)" --env HOME=/tmp --workdir /repo \
  emu6502-vice scripts/vice/make-checksums.sh --inside "$which" "$runs"
[ "${1:-}" = --pictures ] ||
  PICTURES="$pictures" cargo test -p emu6502-c64 --test vice_checksums -- --ignored
