# Proposal

## Why

The page we are working towards opens on a game running on a Commodore 64.
That needs a C64 to run it and a game we are allowed to publish. This change
builds both, in the library, so the web page that follows only has to show
them.

## What Changes

- Add a C64 to the library: its memory banking, video chip, timers, keyboard
  and joysticks, stepped one clock cycle at a time alongside the processor.
- Draw every character graphics mode, line by line, so a paused machine shows
  a half-drawn screen.
- Bundle the MEGA65 Open ROMs, a free replacement for Commodore's system
  software, so the C64 starts up to a prompt.
- Load `.prg` files the way C64 programs expect, and report when a program
  uses hardware we don't emulate yet.
- Add **Pellet Eater**, our own maze game in 6502 assembly. It is an ordinary
  C64 program, so it also runs on a real C64 and in other emulators.
- Let the command line tool run C64 programs and show or save their screen.

Out of scope: sprites, bitmap graphics, sound, disk and tape, NTSC timing,
BASIC, the web page, and playing live in the terminal. Until the web page
exists, the way to play Pellet Eater by hand is in another C64 emulator, such
as VICE.

### The game

You are a hamster in a burrow, gathering food pellets into your cheeks while
owls hunt you.

```
 +--------------------------------------+
 | . . . . . . ## . . . . . . . ## . . .|
 | . #### . ## ## . ####### . # ## . ## |
 | . #### . ## .  .  . o .  . #  . . ## |     @   hamster
 | . . . .  ## . ###     ### . ### . .  |     o   nest
 | ## ### . .  . #  V   V  # . .  . ### |     V   owls
 | .  . . . ## . ########### . ## . . . |     .   pellet
 | . ## # . ## . . . @ . . . . ## . # . |
 +--------------------------------------+
  SCORE 00420   CHEEKS #####---   LIVES 3
```

Pellets only count once you carry them back to the nest. The fuller your
cheeks, the slower you run, and an owl that catches you takes whatever you are
carrying. So each trip is a choice: go back now, or grab a few more.

That choice also keeps the game ours. A maze game was once ruled to infringe
Pac-Man because it looked and played too much like it. Ours has its own
characters, maze, rules, and look, with no power pellets and no ghosts.

## Capabilities

### New Capabilities

- `c64`: the machine's memory map, timers, input, start-up and program loading.
- `c64-video`: what the video chip draws, and how it slows the processor.
- `bundled-roms`: the system software and games that ship with the project.
- `pellet-eater`: how the game plays.

### Modified Capabilities

- `machine`: machines can have a screen, and run one frame at a time.
- `cli`: choosing a machine, and showing or saving its screen.

## Impact

- New crates: `crates/c64` (the hardware) and `crates/roms` (the bytes, with
  their licenses). Game source goes in `roms/pellet-eater`.
- The `Machine` interface gains two methods. The input methods sketched in the
  original plan stay on the C64 itself; `design.md` says why.
- The command line tool gains a PNG library. The other library crates still
  have no dependencies.
- Changing a game needs `ca65` (from cc65). Building the project does not.
- Depends on `add-cpu-core`, which is in pull request 1.
