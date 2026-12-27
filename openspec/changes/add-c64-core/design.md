# Design

## Context

The processor steps one cycle at a time, has working IRQ, NMI and RDY lines,
and reports each bus access. The C64 is what those were built for: its video
chip pauses the processor through RDY, and its timer chips interrupt it.

Chip behavior comes from Christian Bauer's
[VIC-II article](https://cebix.net/VIC-Article.txt) and the MOS 6526
datasheet.

## Goals / Non-Goals

**Goals:**

- Run character-graphics programs with the same timing as a real PAL C64.
- Keep every chip register and counter public and editable.
- Ship a game that is fun for a few minutes and shows off the internals.

**Non-Goals:**

- Running commercial games, most of which need sprites and sound.
- The rarer video chip tricks, such as opening the border.

## Decisions

**One C64 tick, in a fixed order.** Each tick runs the video chip, then both
timer chips, sets the processor's IRQ, NMI and RDY lines, then ticks the
processor. A fixed order keeps the machine deterministic.

**Draw eight pixels per cycle, as the real chip does.** The alternative,
drawing a whole line or frame at once, is simpler and faster, but it cannot
show a half-drawn screen or a color changed partway across. Watching the
picture appear is one of the best things to show someone in slow motion.

**PAL numbers.** 63 cycles per line and 312 lines per frame, so 19,656 cycles
and about 50 frames a second. On every eighth line of the text area, the video
chip needs the bus to fetch characters: it holds RDY low from cycle 12 and
takes the bus in cycles 15 to 54. These "bad lines" cost the processor about
40 of the line's 63 cycles.

**The picture is 384 by 272 color numbers, 0 to 15.** That is the 320 by 200
text area plus most of the border. The library also gives the 16 colors as red,
green and blue, so apps can use those or their own.

**Input belongs to the C64, not to `Machine`.** Every machine has a different
keyboard, so a shared `set_input` would either be vague or be about the C64
anyway. The C64 has a `Key` type, `press` and `release`, and two public
joysticks. `Machine` gains only `screen` and `run_frame`.

**ROMs are handed in.** `C64::new(roms)` takes the bytes. `crates/roms` holds
the ones we can publish, apart from the hardware crate so that the LGPL files
and their license stay together. People can pass their own instead. A C64 with
no ROMs also works, for programs that don't need them.

**Loading a `.prg` skips BASIC.** Most C64 programs start with a one-line
BASIC program such as `10 SYS 2064`. The loader waits for start-up to finish,
copies the program in, reads that line and jumps to the address. A program
without that line starts at its load address.

**Unsupported hardware is reported.** When a program turns on sprites or
bitmap graphics, or plays a sound, the machine notes it in a public list. The
web page can then say "this program uses sprites, which aren't supported yet"
instead of just looking broken.

**The game moves smoothly without sprites.** Each character on screen is an
8 by 8 tile. The game redraws a few spare tiles each frame to show the hamster
and owls between two squares. Many early C64 games did the same.

**The game plays itself until you touch a control.** This demo mode is part of
the game, so the web page gets it for free.

**Testing against another emulator.** Pictures we made ourselves only prove
nothing changed. So we run small test programs of our own in VICE, a mature
C64 emulator, save its screenshots, and compare ours with them. VICE is needed
only to make new reference pictures.

**Two pull requests.** The C64 hardware comes first, then the game.

## Risks / Trade-offs

- **Timer chips have subtle one-cycle quirks.** We use the timer programs from
  Wolfgang Lorenz's C64 test suite, downloaded and not committed. Any that we
  can't pass yet are listed in `docs/testing.md` with the reason.
- **Open ROMs may lean on hardware we left out.** Booting it is an early task,
  so we find out first. The game doesn't use it, so the game isn't at risk.
- **Whether the game is fun can't be tested automatically.** Tests prove the
  rules work. Someone has to play it.
- **Bundling LGPL files in an MIT project.** They stay unmodified, separate
  and labelled, with a link to the exact source they were built from.

## Learned while building the hardware

Published descriptions don't say exactly which pixel a changed register first
affects. Comparing with VICE settled it:

- A new color shows from the second of the 8 pixels drawn that cycle.
- Switching multicolor changes the colors from the fifth pixel, but the pairing
  of pixels only from the eighth. Extended color starts at the fifth and stops
  at the seventh.
- A new horizontal scroll waits for the next 8 pixels, and is ignored once the
  chip has fetched the last character of the line.

Four of the Lorenz programs depend on bytes in Commodore's ROMs, so the test
puts stand-ins in its own copy. `docs/testing.md` explains which.

## Learned for later

The Open ROMs instructions say its system ROM only works together with its own
BASIC ROM. So milestone 4 can't simply swap in Microsoft's BASIC. It should
load that BASIC into memory as an ordinary program, which was the fallback in
the original plan. Open ROMs' own BASIC gained new math code in 2026, so it is
worth checking again at that point.
