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
# No license, so they are downloaded and never committed: VICE's test programs for the
# C64's video and sound chips, from the same collection.
VIDEO_TESTS=crates/c64/tests/vice/programs.txt
SOUND_TESTS=crates/c64/tests/vice/sound.txt
# No license, so they are downloaded and never committed: Shay Green's and others'
# test programs for the NES, collected at
# https://github.com/christopherpow/nes-test-roms
NES_COMMIT=95d8f621ae55cee0d09b91519a8989ae0e64753b
NES_TESTS="
apu_mixer: dmc noise square triangle
apu_reset: 4015_cleared 4017_timing 4017_written irq_flag_cleared len_ctrs_enabled works_immediately
apu_test/rom_singles: 1-len_ctr 2-len_table 3-irq_flag 4-jitter 5-len_timing 6-irq_flag_timing 7-dmc_basics 8-dmc_rates
blargg_apu_2005.07.30: 01.len_ctr 02.len_table 03.irq_flag 04.clock_jitter 05.len_timing_mode0 06.len_timing_mode1 07.irq_flag_timing 08.irq_timing 09.reset_timing 10.len_halt_timing 11.len_reload_timing
blargg_ppu_tests_2005.09.15b: palette_ram power_up_palette sprite_ram vbl_clear_time vram_access
branch_timing_tests: 1.Branch_Basics 2.Backward_Branch 3.Forward_Branch
cpu_dummy_reads: cpu_dummy_reads
cpu_dummy_writes: cpu_dummy_writes_oam cpu_dummy_writes_ppumem
cpu_exec_space: test_cpu_exec_space_apu test_cpu_exec_space_ppuio
cpu_interrupts_v2/rom_singles: 1-cli_latency 2-nmi_and_brk 3-nmi_and_irq 4-irq_and_dma 5-branch_delays_irq
cpu_reset: ram_after_reset registers
dmc_dma_during_read4: dma_2007_read dma_2007_write dma_4016_read double_2007_read read_write_2007
instr_misc/rom_singles: 01-abs_x_wrap 02-branch_wrap 03-dummy_reads 04-dummy_reads_apu
instr_test-v5/rom_singles: 01-basics 02-implied 03-immediate 04-zero_page 05-zp_xy 06-absolute 07-abs_xy 08-ind_x 09-ind_y 10-branches 11-stack 12-jmp_jsr 13-rts 14-rti 15-brk 16-special
instr_timing/rom_singles: 1-instr_timing 2-branch_timing
exram: mmc5exram
mmc3_test_2/rom_singles: 1-clocking 2-details 3-A12_clocking 4-scanline_timing 5-MMC3 6-MMC3_alt
mmc5test: mmc5test
mmc5test_v2: mmc5test
oam_read: oam_read
oam_stress: oam_stress
ppu_open_bus: ppu_open_bus
ppu_read_buffer: test_ppu_read_buffer
ppu_vbl_nmi/rom_singles: 01-vbl_basics 02-vbl_set_time 03-vbl_clear_time 04-nmi_control 05-nmi_timing 06-suppression 07-nmi_on_timing 08-nmi_off_timing 09-even_odd_frames 10-even_odd_timing
sprdma_and_dmc_dma: sprdma_and_dmc_dma sprdma_and_dmc_dma_512
sprite_hit_tests_2005.10.05: 01.basics 02.alignment 03.corners 04.flip 05.left_clip 06.right_edge 07.screen_bottom 08.double_height 09.timing_basics 10.timing_order 11.edge_timing
sprite_overflow_tests: 1.Basics 2.Details 3.Timing 4.Obscure 5.Emulator
vbl_nmi_timing: 1.frame_basics 2.vbl_timing 3.even_odd_frames 4.vbl_clear_timing 5.nmi_suppression 6.nmi_disable 7.nmi_timing
volume_tests: volumes
"
# zlib licensed: https://github.com/pinobatch/holy-mapperel
HOLY_URL=https://github.com/pinobatch/holy-mapperel/releases/download/v0.02/holy-mapperel-bin-0.02.7z
# Code MIT licensed, recordings in the public domain: a real 386, instruction by
# instruction: https://github.com/SingleStepTests/80386
X86_COMMIT=96d4dca7dca4111928391204e0bec7b15ebae757
X86_TESTS=crates/x86/tests/suite.txt
# GPL-3.0, so it is downloaded and built here, and never committed. It tests protected mode:
# https://github.com/barotto/test386.asm
TEST386_COMMIT=cfd052d1e64d5375dea5a681c1eadeed64ceda2c
# MIT licensed, two small games for DOS: https://github.com/dalf/stetris and
# https://github.com/Arkowski24/nasm-tetris
STETRIS_COMMIT=5541dea110ea2f622f1fd4425bbb466947c69706
NASM_TETRIS_COMMIT=3fc95987c68e71200538b2f52f1b032e9b15b85f
# Free to pass on, but with no license, so it is downloaded and never committed: the first
# episode of DOOM 1.9, as id Software gave it away. It is a 32-bit program.
DOOM_URL=https://www.gamers.org/pub/idgames/idstuff/doom/doom19s.zip
DOOM_SHA256=cacf0142b31ca1af00796b4a0339e07992ac5f21bc3f81e7532fe1b5e1b486e6
# Under a license of its own, much like Apache's: DOS/32A 9.1.2, which gets 32-bit programs
# running, and two small tools that use it.
DOS32A_URL=https://www.ibiblio.org/pub/micro/pc-stuff/freedos/files/repositories/1.3/util/dos32a.zip
DOS32A_SHA256=f9094975c61d03a5c3fffc778f49f46995d4a9ade0ec0c9b2e9750f987198f86

root="$(cd "$(dirname "$0")/.." && pwd)"
dir="${EMU6502_TEST_SUITES:-$root/.cache/test-suites}"
mkdir -p "$dir/singlestep-6502" "$dir/singlestep-nes" "$dir/dormann" "$dir/lorenz" \
  "$dir/holy-mapperel" "$dir/singlestep-386" "$dir/dos-games"

config="$(mktemp)"
trap 'rm -f "$config"' EXIT

want() { # url, destination
  [ -s "$2" ] || printf 'url = "%s"\noutput = "%s"\n' "$1" "$2" >>"$config"
}

for n in $(seq 0 255); do
  op="$(printf '%02x' "$n")"
  want "https://raw.githubusercontent.com/SingleStepTests/65x02/$SINGLESTEP_COMMIT/6502/v1/$op.json" \
    "$dir/singlestep-6502/$op.json"
  want "https://raw.githubusercontent.com/SingleStepTests/65x02/$SINGLESTEP_COMMIT/nes6502/v1/$op.json" \
    "$dir/singlestep-nes/$op.json"
done
want "https://raw.githubusercontent.com/Klaus2m5/6502_65C02_functional_tests/$DORMANN_COMMIT/bin_files/6502_functional_test.bin" \
  "$dir/dormann/6502_functional_test.bin"
for name in $LORENZ_TESTS; do
  want "https://raw.githubusercontent.com/libsidplayfp/VICE-testprogs/$LORENZ_COMMIT/general/Lorenz-2.15/src/$name.prg" \
    "$dir/lorenz/$name.prg"
done
while read -r name _; do
  mkdir -p "$dir/vice/$(dirname "$name")"
  want "https://raw.githubusercontent.com/libsidplayfp/VICE-testprogs/$LORENZ_COMMIT/VICII/$name.prg" \
    "$dir/vice/$name.prg"
done < <(grep -v '^#' "$root/$VIDEO_TESTS")
while read -r name _; do
  mkdir -p "$dir/vice-sound/$(dirname "$name")"
  want "https://raw.githubusercontent.com/libsidplayfp/VICE-testprogs/$LORENZ_COMMIT/SID/$name.prg" \
    "$dir/vice-sound/$name.prg"
done < <(grep -v '^#' "$root/$SOUND_TESTS")
while IFS=: read -r folder names; do
  [ -n "$folder" ] || continue
  mkdir -p "$dir/nes/$folder"
  for name in $names; do
    want "https://raw.githubusercontent.com/christopherpow/nes-test-roms/$NES_COMMIT/$folder/$name.nes" \
      "$dir/nes/$folder/$name.nes"
  done
done <<<"$NES_TESTS"
while read -r name; do
  want "https://raw.githubusercontent.com/SingleStepTests/80386/$X86_COMMIT/v1_ex_real_mode/$name.MOO.gz" \
    "$dir/singlestep-386/$name.MOO.gz"
done < <(grep -v '^#' "$root/$X86_TESTS")
want "https://raw.githubusercontent.com/SingleStepTests/80386/$X86_COMMIT/80386.csv" \
  "$dir/singlestep-386/80386.csv"
want "https://raw.githubusercontent.com/dalf/stetris/$STETRIS_COMMIT/STETRIS.COM" \
  "$dir/dos-games/STETRIS.COM"
want "https://raw.githubusercontent.com/Arkowski24/nasm-tetris/$NASM_TETRIS_COMMIT/bin/TETRIS.EXE" \
  "$dir/dos-games/TETRIS.EXE"
want "$DOOM_URL" "$dir/dos-games/doom19s.zip"
want "$DOS32A_URL" "$dir/dos-games/dos32a.zip"
want "$HOLY_URL" "$dir/holy-mapperel.7z"
mkdir -p "$dir/test386"
want "https://codeload.github.com/barotto/test386.asm/tar.gz/$TEST386_COMMIT" \
  "$dir/test386/source.tar.gz"

if [ -s "$config" ]; then
  # --remove-on-error keeps a broken download from looking finished next time.
  curl --fail --silent --show-error --location --compressed --retry 3 \
    --remove-on-error --parallel --parallel-max 24 --config "$config"
fi

# Only the boards that are emulated. bsdtar reads .7z files; elsewhere 7z does.
boards() { find "$dir/holy-mapperel" -name '*.nes' | wc -l | tr -d ' '; }
if [ "$(boards)" != 33 ]; then
  unpacked="$(mktemp -d)"
  tar -xf "$dir/holy-mapperel.7z" -C "$unpacked" 2>/dev/null ||
    7z x -y -bso0 -o"$unpacked" "$dir/holy-mapperel.7z"
  for board in 0 1 2 3 4 7 9 10 11 34 66 118; do
    find "$unpacked" -name "M${board}_*.nes" -exec cp {} "$dir/holy-mapperel/" \;
  done
  rm -rf "$unpacked"
fi

# These two have no version in their address, so make sure that they are still the same files.
if [ ! -s "$dir/dos-games/DOOMS_19.EXE" ] || [ ! -s "$dir/dos-games/SB.EXE" ]; then
  (cd "$dir/dos-games" && shasum -a 256 --check --quiet) <<END || {
$DOOM_SHA256  doom19s.zip
$DOS32A_SHA256  dos32a.zip
END
    echo "doom19s.zip or dos32a.zip isn't the file that the tests were written for" >&2
    rm -f "$dir/dos-games/doom19s.zip" "$dir/dos-games/dos32a.zip"
    exit 1
  }
  # It came on two floppy disks. Together they are a DOS program that unpacks the game.
  unzip -p "$dir/dos-games/doom19s.zip" DOOMS_19.1 DOOMS_19.2 >"$dir/dos-games/DOOMS_19.EXE"
  unzip -joq "$dir/dos-games/dos32a.zip" BIN/DOS32A.EXE BIN/SS.EXE BIN/SB.EXE -d "$dir/dos-games"
fi

# It has to be assembled, by NASM if it is here or else in a container. Its text goes to port E9.
if [ ! -s "$dir/test386/test386.bin" ]; then
  work="$(mktemp -d)"
  tar -xzf "$dir/test386/source.tar.gz" -C "$work" --strip-components 1
  sed 's/^OUT_PORT equ .*/OUT_PORT equ 0xE9/' "$work/src/configuration.asm" >"$work/changed.asm"
  mv "$work/changed.asm" "$work/src/configuration.asm"
  build="nasm -i./src/ -f bin src/test386.asm -w-all -o test386.bin"
  if command -v nasm >/dev/null; then
    (cd "$work" && $build)
  else
    docker run --rm --volume "$work:/work" --workdir /work \
      --env DEBIAN_FRONTEND=noninteractive debian:trixie-slim sh -c \
      "apt-get -qq update && apt-get -qq install -y --no-install-recommends nasm >/dev/null && $build"
  fi
  cp "$work/test386.bin" "$work/test386-EE-reference.txt" "$dir/test386/"
  rm -rf "$work"
fi

count="$(find "$dir/singlestep-6502" -name '*.json' | wc -l | tr -d ' ')"
[ "$count" = 256 ] || { echo "expected 256 opcode files, found $count" >&2; exit 1; }
count="$(find "$dir/singlestep-nes" -name '*.json' | wc -l | tr -d ' ')"
[ "$count" = 256 ] || { echo "expected 256 NES opcode files, found $count" >&2; exit 1; }
count="$(boards)"
[ "$count" = 33 ] || { echo "expected 33 cartridge boards, found $count" >&2; exit 1; }
count="$(find "$dir/vice" -name '*.prg' | wc -l | tr -d ' ')"
[ "$count" = 157 ] || { echo "expected 157 of VICE's test programs, found $count" >&2; exit 1; }
count="$(find "$dir/vice-sound" -name '*.prg' | wc -l | tr -d ' ')"
[ "$count" = 102 ] || { echo "expected 102 of VICE's sound programs, found $count" >&2; exit 1; }
count="$(find "$dir/singlestep-386" -name '*.MOO.gz' | wc -l | tr -d ' ')"
[ "$count" = 941 ] || { echo "expected 941 files for the 386, found $count" >&2; exit 1; }
count="$(wc -c <"$dir/test386/test386.bin" | tr -d ' ')"
[ "$count" = 65536 ] || { echo "expected 65536 bytes of test386, found $count" >&2; exit 1; }
echo "test suites ready in $dir"
