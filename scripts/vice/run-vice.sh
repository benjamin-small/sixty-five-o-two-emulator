#!/usr/bin/env bash
# Run a program in VICE with our ROMs and colors until it ends VICE by writing to its
# debug cartridge, or runs out of cycles, and save the picture it ends with. Used inside
# the container by make-references.sh and make-checksums.sh, from the project's folder.
set -euo pipefail
program="$1" picture="$2" cycles="$3"

roms=crates/roms/open-roms

# Our palette, in VICE's format.
palette="$(mktemp)"
grep -E '^    \[0x' crates/c64/src/vic.rs |
  sed -E 's/.*0x(..), 0x(..), 0x(..).*/\1 \2 \3 0/' >"$palette"
[ "$(wc -l <"$palette")" = 16 ] || { echo "expected 16 colors" >&2; exit 1; }

exec xvfb-run --auto-servernum x64sc -default -pal -VICIImodel 6569 -ciamodel 0 \
  -kernal "$PWD/$roms/kernal_generic.rom" -basic "$PWD/$roms/basic_generic.rom" \
  -chargen "$PWD/$roms/chargen_openroms.rom" \
  -VICIIfilter 0 -VICIIborders 0 -VICIIextpal -VICIIpalette "$palette" \
  -VICIIbrightness 1000 -VICIIcontrast 1000 -VICIIsaturation 1000 -VICIIgamma 1000 -VICIItint 1000 \
  +sound -warp -debugcart -limitcycles "$cycles" -autostartprgmode 1 \
  -exitscreenshot "$picture" -autostart "$program"
