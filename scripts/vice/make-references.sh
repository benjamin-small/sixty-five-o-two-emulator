#!/usr/bin/env bash
# Assemble the video test programs and take their pictures in VICE. Run this
# after changing or adding a program in crates/c64/tests/video. Needs Docker.
set -euo pipefail
cd "$(dirname "$0")/../.."

if [ "${1:-}" != --inside ]; then
  docker build --quiet --tag emu6502-vice scripts/vice >/dev/null
  exec docker run --rm --volume "$PWD:/repo" --user "$(id -u):$(id -g)" \
    --env HOME=/tmp emu6502-vice /repo/scripts/vice/make-references.sh --inside
fi

video=crates/c64/tests/video
roms=crates/roms/open-roms
work="$(mktemp -d)"

# Our palette, in VICE's format.
grep -E '^    \[0x' crates/c64/src/vic.rs |
  sed -E 's/.*0x(..), 0x(..), 0x(..).*/\1 \2 \3 0/' >"$work/palette.vpl"
[ "$(wc -l <"$work/palette.vpl")" = 16 ] || { echo "expected 16 colors" >&2; exit 1; }

# Assemble one program and take its picture.
picture() {
  local name="$1"
  ca65 "$video/$name.s" -o "$work/$name.o"
  ld65 -C "$video/link.cfg" "$work/$name.o" -o "$video/$name.prg"
  # The programs end VICE themselves by writing to its debug cartridge.
  if ! xvfb-run --auto-servernum x64sc -default -pal -VICIImodel 6569 -ciamodel 0 \
    -kernal "$PWD/$roms/kernal_generic.rom" -basic "$PWD/$roms/basic_generic.rom" \
    -chargen "$PWD/$roms/chargen_openroms.rom" \
    -VICIIfilter 0 -VICIIborders 0 -VICIIextpal -VICIIpalette "$work/palette.vpl" \
    -VICIIbrightness 1000 -VICIIcontrast 1000 -VICIIsaturation 1000 -VICIIgamma 1000 -VICIItint 1000 \
    +sound -warp -debugcart -limitcycles 60000000 -autostartprgmode 1 \
    -exitscreenshot "$work/$name.png" -autostart "$PWD/$video/$name.prg" \
    >"$work/$name.log" 2>&1; then
    echo "$name: failed" >&2
    tail -20 "$work/$name.log" >&2
    return 1
  fi
  cp "$work/$name.png" "$video/$name.png"
  echo "$name: done"
}
export -f picture
export video roms work

# Four at a time. xargs fails if any of them does.
basename -s .s "$video"/*.s | xargs -P 4 -I '{}' bash -euo pipefail -c 'picture {}'
