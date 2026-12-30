#!/usr/bin/env bash
# Run a program in VICE with our ROMs until it ends VICE by writing to its debug cartridge, or
# runs out of cycles, and save what it plays as a WAV file. Used inside the container by
# measure-notes.sh, from the project's folder.
set -euo pipefail
program="$1" sound="$2" cycles="$3"

roms=crates/roms/open-roms

# 256 is the older chip, the 6581.
exec xvfb-run --auto-servernum x64sc -default -pal -VICIImodel 6569 \
  -kernal "$PWD/$roms/kernal_generic.rom" -basic "$PWD/$roms/basic_generic.rom" \
  -chargen "$PWD/$roms/chargen_openroms.rom" \
  -sound -sounddev wav -soundarg "$sound" -soundrate 48000 -sidenginemodel 256 \
  -debugcart -limitcycles "$cycles" -autostartprgmode 1 -autostart "$program" >/dev/null 2>&1
