#!/usr/bin/env bash
# Assemble the video test programs and take their pictures in VICE, and one of
# each game's demo after a minute. Run this after changing a game, or changing
# or adding a program in crates/c64/tests/video. Needs Docker.
set -euo pipefail
cd "$(dirname "$0")/../.."

if [ "${1:-}" != --inside ]; then
  docker build --quiet --tag emu6502-vice scripts/vice >/dev/null
  exec docker run --rm --volume "$PWD:/repo" --user "$(id -u):$(id -g)" \
    --env HOME=/tmp emu6502-vice /repo/scripts/vice/make-references.sh --inside
fi

video=crates/c64/tests/video
roms=crates/roms/open-roms
games=crates/roms
work="$(mktemp -d)"

# Our palette, in VICE's format.
grep -E '^    \[0x' crates/c64/src/vic.rs |
  sed -E 's/.*0x(..), 0x(..), 0x(..).*/\1 \2 \3 0/' >"$work/palette.vpl"
[ "$(wc -l <"$work/palette.vpl")" = 16 ] || { echo "expected 16 colors" >&2; exit 1; }

# Run $work/<name>.prg, and copy the picture it ends with to a folder. The
# programs end VICE themselves by writing to its debug cartridge.
picture() {
  local name="$1" folder="$2"
  if ! xvfb-run --auto-servernum x64sc -default -pal -VICIImodel 6569 -ciamodel 0 \
    -kernal "$PWD/$roms/kernal_generic.rom" -basic "$PWD/$roms/basic_generic.rom" \
    -chargen "$PWD/$roms/chargen_openroms.rom" \
    -VICIIfilter 0 -VICIIborders 0 -VICIIextpal -VICIIpalette "$work/palette.vpl" \
    -VICIIbrightness 1000 -VICIIcontrast 1000 -VICIIsaturation 1000 -VICIIgamma 1000 -VICIItint 1000 \
    +sound -warp -debugcart -limitcycles 200000000 -autostartprgmode 1 \
    -exitscreenshot "$work/$name.png" -autostart "$work/$name.prg" \
    >"$work/$name.log" 2>&1; then
    echo "$name: failed" >&2
    tail -20 "$work/$name.log" >&2
    return 1
  fi
  cp "$work/$name.png" "$folder/"
  echo "$name: done"
}

# Assemble one video test program and take its picture.
video_test() {
  local name="$1"
  ca65 "$video/$name.s" -o "$work/$name.o"
  ld65 -C "$video/link.cfg" "$work/$name.o" -o "$work/$name.prg"
  cp "$work/$name.prg" "$video/"
  picture "$name" "$video"
}

# Take a picture of a game after a number of turns of its main loop. That has to
# start by calling wait_for_frame and then the routine named here.
game() {
  local name="$1" show="$2" turns="$3" folder="$4"
  address() { awk -v name="$1" '$2 == name { print "$" $1 }' "$games/$name/$name.labels"; }
  mkdir "$work/$name"
  cp "$games/$name/$name.prg" "$work/$name/game.prg"
  ca65 scripts/vice/stop-game.s --bin-include-dir "$work/$name" -o "$work/$name.o" -D "TURNS=$turns" \
    -D "TURN=$(address turn)" -D "SHOW=$(address "$show")"
  ld65 -C "$video/link.cfg" "$work/$name.o" -o "$work/$name.prg"
  picture "$name" "$folder"
}
export -f picture video_test game
export video roms games work

# Four at a time. xargs fails if any of them does.
{
  basename -s .s "$video"/*.s | sed 's/^/video_test /'
  echo "game pellet-eater show_actors 3000 crates/roms/tests"
  echo "game turnip-patrol show_screen 3000 crates/roms/tests"
} | xargs -P 4 -I '{}' bash -euo pipefail -c '{}'
