#!/usr/bin/env bash
# Download the public 6502 test suites at pinned versions into .cache/test-suites.
# Safe to run again: files already there are kept.
set -euo pipefail

# MIT licensed: https://github.com/SingleStepTests/65x02
SINGLESTEP_COMMIT=2f6980a2d95757486c7bee24355c360e40e2a224
# GPL-3.0, so it is downloaded and never committed:
# https://github.com/Klaus2m5/6502_65C02_functional_tests
DORMANN_COMMIT=7954e2dbb49c469ea286070bf46cdd71aeb29e4b
# Public domain: Wolfgang Lorenz's C64 test suite 2.15, from VICE's collection.
# Mirrored at https://github.com/libsidplayfp/VICE-testprogs
LORENZ_COMMIT=e7aa2aab2e5ac4208fcd53acd4bb237902149e4f
LORENZ_TESTS="cia1pb6 cia1pb7 cia1ta cia1tab cia1tb cia1tb123 cia2pb6 cia2pb7
  cia2ta cia2tb cia2tb123 cntdef cnto2 cpuport cputiming flipos icr01 imr irq
  loadth mmu mmufetch nmi oneshot"

root="$(cd "$(dirname "$0")/.." && pwd)"
dir="${EMU6502_TEST_SUITES:-$root/.cache/test-suites}"
mkdir -p "$dir/singlestep-6502" "$dir/dormann" "$dir/lorenz"

config="$(mktemp)"
trap 'rm -f "$config"' EXIT

want() { # url, destination
  [ -s "$2" ] || printf 'url = "%s"\noutput = "%s"\n' "$1" "$2" >>"$config"
}

for n in $(seq 0 255); do
  op="$(printf '%02x' "$n")"
  want "https://raw.githubusercontent.com/SingleStepTests/65x02/$SINGLESTEP_COMMIT/6502/v1/$op.json" \
    "$dir/singlestep-6502/$op.json"
done
want "https://raw.githubusercontent.com/Klaus2m5/6502_65C02_functional_tests/$DORMANN_COMMIT/bin_files/6502_functional_test.bin" \
  "$dir/dormann/6502_functional_test.bin"
for name in $LORENZ_TESTS; do
  want "https://raw.githubusercontent.com/libsidplayfp/VICE-testprogs/$LORENZ_COMMIT/general/Lorenz-2.15/src/$name.prg" \
    "$dir/lorenz/$name.prg"
done

if [ -s "$config" ]; then
  # --remove-on-error keeps a broken download from looking finished next time.
  curl --fail --silent --show-error --location --compressed --retry 3 \
    --remove-on-error --parallel --parallel-max 24 --config "$config"
fi

count="$(find "$dir/singlestep-6502" -name '*.json' | wc -l | tr -d ' ')"
[ "$count" = 256 ] || { echo "expected 256 opcode files, found $count" >&2; exit 1; }
echo "test suites ready in $dir"
