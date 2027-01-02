# Design

## Context

Today `Sid` in `crates/c64/src/c64.rs` keeps the numbers that programs write, and nothing reads them. The NES
already brought everything outside the chip: collecting sound, the button, the speakers, WAV files and
the panel. `add-nes-sound` said the C64 "needs only its chip". That is nearly true. Two things
don't fit, and both are below: its filter, and the size of its numbers.

A throwaway version was built to settle the risky parts, on a busy M-series Mac, from published
descriptions of the chip. Every number here comes from it, or from the programs as they are now.

## How the chip works

Each **voice** has a counter of 24 bits. On every cycle the chip adds the pitch to it, so a bigger number is a
higher note, the opposite of the NES. The wave is made from where the counter is:

| Wave | How |
|---|---|
| Sawtooth | The counter's top 12 bits, as they are |
| Triangle | The same, folded so that it climbs and then falls |
| Pulse | High once the counter passes a number the program chose |
| Noise | Bits shuffled each time the counter gets far enough |

A second counter gives how loud the note is, from 0 to 255. It rises when a note starts (**attack**), falls
(**decay**) to a level that holds (**sustain**), and falls to nothing once the program lets go (**release**). The
two are multiplied. Then each voice goes straight out or through the **filter**, and one number sets the
volume of it all.

Voices can also disturb each other: one can restart another's wave (sync), or turn its triangle upside
down (ring modulation). That is how the chip makes bells and growls.

## Decisions

### The filter belongs to the listener

What programs can read back, they can act on: voice 3's wave and loudness. So all three voices run on
every cycle, whether or not anyone listens.

The filter is different. No program can read what comes out of it, and it depends on which voices the
listener has muted. If it were part of the chip, muting would change the machine, which `sound` forbids. So
its memory lives in `Sound`, beside the filters for the wiring, and it only runs while someone listens.

`Sound` gains `hear_mixed`, for a chip that mixes its own voices, and the filter's memory. `hear` stays as it
is for the NES. The filter counts in whole numbers, so every computer still gives the same samples.

Making the chip run its filter always was considered. It would cost time in silence, and muting would need a
second one.

### Levels stay small, but only for drawing

`Levels` holds each voice as a number up to 255. This chip multiplies 4,096 steps by 256, and mixing from the
small numbers would hiss. So the mix uses the full ones, and `Levels` gets the top 8 bits, which is plenty for
a wave a few dozen pixels high. Nothing that uses `Levels` changes.

### Time

The NES's level changes rarely. This chip's can change on every cycle, and each change adds a curve of 16
samples. That was the biggest worry, and it is fine:

| One picture in WebAssembly, of 20 ms | Time |
|---|---|
| Now | 1.2 ms |
| Voices running, sound off | 1.4 ms |
| Three low pulses | 1.5 ms |
| Three high sawtooths, all through the filter | 1.8 ms |
| The same at a tenth of real speed, which needs ten times the samples | 2.0 ms |

Outside the browser, that worst case runs 16 times as fast as a real C64.

### Clean notes, and the chip's own roughness

A real one isn't perfectly clean. Its counter rarely comes round in a whole number of cycles, so
each wave ends a cycle early or late. At 1,834 waves a second, that adds false notes 54 dB below the real one.
At 1,924, which comes out even, nothing we add is louder than 88 dB below. So the test for clean notes uses pitches that
come out even, and we keep the roughness, as it is real.

### Which filter

On the older chip, the number that sets the filter doesn't rise evenly in pitch, and real chips differ widely. Published
measurements give one from about 220 to 18,000 waves a second. We use one fixed curve, and say so in the docs. It is a
short table in one place, `sid::FILTER_EDGES`, so that anyone can change it.

*As built:* the curve isn't through published measurements, as we found none in enough detail. Instead we played noise
through VICE's filter at nine settings, and found the edge that best explains what came out. It runs
from about 300 to 18,000 waves a second, which agrees with the published range.

The throwaway version used the newer chip's straight line. Its shape is right, 12 dB quieter for each octave, but it sat too high:
filtered noise came out much brighter than VICE's.

### Two waves at once

Programs can ask for more than one wave together. On the real chip these pull on each other electrically, and the result
is mostly near silence, not a mix. No short rule gives it exactly. We start from the bits that both waves have, let a
bit stay only if enough of its neighbors do, and measure that against recordings of real chips in the test
programs. The docs will say how close it gets. A few games use this for drums.

*As built:* the pull of each bit on its neighbors is a few numbers per mix, fitted to those recordings. At
least 96.6% of the steps are the same as on a real chip, and off by up to 1 of 256 on average.

Emulators solve it with large tables. Those we know of are under the GPL, so we neither use nor read them.

### Changing it by hand

`poke` changes the stored number, as for every chip. Pitch, wave, width, filter and volume are read from there, so a poke is
heard at once. It can't start a note, as on the NES. All counters are public, with a doc comment each.

`Sid::writes` keeps the latest 64 writes with who made them, as the NES's chip does. `Sid::note` says what a voice
plays, or why it is silent, for the panel, the console and the debugger.

### Speech through the volume

Many programs play recorded sound by changing the volume thousands of times a second. It works because the older chip's voices
never rest quite at zero. That small offset is included. It costs nothing, and without it those programs are silent.

### The panel

The same tab as on the NES, after Sprites and Line:

- **Voices** as now: the wave, the note, words, **Mute** and **Only this**.
- **How the note rises and fades** is a curve with a dot at where it is. The steps are drawn as long as they are, and
  very slow ones are squeezed, or a quick one next to them would vanish.
- **The filter** shows which pitches get through, and names the voices that go through it.
- **Latest writes** in words, with the routine that made each.
- The words have fixed room, so that the buttons don't move while someone presses them.
- In Inside there is less room. The words and the filter's sentence go, and the curves stay.

`SoundChip.svelte` splits into what both chips share and a small part for each. A test keeps the NES's panel as it is.

*As built:* one panel for both, `SoundChip.svelte`. A C64 adds `NoteCurve.svelte` and `SoundFilter.svelte`, and the words come from
`sid.ts` instead of `apu.ts`.

### Our own programs

| | Free in the file's space | Free cycles in a turn, of 19,656 |
|---|---|---|
| Turnip Patrol | 2.3 KB | 13,000 usually, 1,056 in the worst turn a test could make |
| Pellet Eater | 4.8 KB | 5,000 usually, under 1,700 in one turn of a hundred |
| Koi Pond | 3.3 KB | 15,800 usually, 14,300 at worst |

The chip fades its own notes, so an effect needs far fewer instructions than on the NES. A new shared routine plays
short lists of notes once a turn. In the two games:

- It takes at most 400 cycles, held to by a test. At most one new sound begins in a turn.
- Effects share the three voices by importance: losing a life beats a shot, which beats the beat.
- If the busiest turn is still too long, drawing gets shorter. The tests that no turn is ever missed stay as they are.

Pellet Eater takes nearly three turns to build a new maze. Notes that fade by themselves don't mind.

Koi Pond gets a tune in three voices, one through a slowly moving filter, and a drip for each ripple.

*As built:* the routine takes up to 397 cycles. No drawing had to get shorter. Koi Pond's own limit for its busiest turn
went from 5,500 cycles to 5,900, by exactly the routine's 400. The beam gives it about 9,800. Notes never use the chip's
fastest rise: with it, about one in nine would start 33 ms late, as on a real C64.

**Sound can't change a game.** Nothing reads the chip, and random numbers stay as they are. So all demos must still end on
the pictures VICE made.

### Checking it

- **Programs that test themselves.** VICE's collection has them for this chip, and several say that a real C64 with the older chip
  passes. 40 of them run here without a disk drive. The throwaway version passed 18 at the first try: how notes rise and
  fade, plain waves, noise. What failed is mostly about exact cycles, for the build to work through. 62 more
  check what noise does when mixed with other waves. Those that can't pass are listed with the reason, as for the video chip.
  *As built:* 100 of the 102 pass. The other two are about the newer chip.
- **Loudness and pitch, against VICE.** Our own short programs play a note each, and VICE saves what it hears. In a first try with
  six, the pitches were the same and every wave was equally loud next to the others within 0.5 dB. We keep the measurements, not the
  recordings.
- **The filter's shape** against its own arithmetic, and its curve against VICE within what real chips differ by.

These programs have no license, so they are downloaded and never committed. VICE is only run, and its code never read.

## Risks

- **The filter will not match someone's own C64.** Nobody's does. The docs say so.
- **Exact cycles may take long.** Some tests look at single cycles as a note starts. Each that fails is written down, and none
  holds up the rest.
- **Turnip Patrol may not fit.** Its worst turn would leave 650 cycles. If shortening the drawing isn't enough, it gets
  fewer sounds.
- **A person has to listen,** to our programs and to games of their own.
- **A first visit is still silent,** but there is now a Sound button on it, where some will expect to hear something.
