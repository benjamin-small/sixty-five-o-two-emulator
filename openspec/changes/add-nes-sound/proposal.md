# Proposal

## Why

The NES here keeps perfect time and makes no sound. Its sound chip already counts
how long notes last, interrupts the processor and fetches recorded sound, because
games rely on that. What is missing is the part you hear.

It is also a good chip to learn from. It has five voices, each a few counters
simple enough to draw, and a program plays them by writing to 21 addresses. You can
watch one instruction become a note.

## What Changes

- The **NES's sound chip plays**: two pulses, a triangle, noise and recorded sound,
  mixed the way the real console mixes them.
- **Any app can take the sound** from a machine, at whatever rate its speakers want. The
  library only hands over numbers. It never touches a speaker or a clock.
- The page gains a **Sound button** beside Pause and Restart. It starts off, so
  nobody is surprised.
- **Slower is lower.** At half speed, everything sounds an octave down, like a record
  slowed by hand. Below a tenth of real speed there is nothing useful to hear, and
  it is silent. Pausing fades it out at once. Steps, forwards or back, are silent.
- A **Sound panel** in Split and Inside draws each voice's wave as it plays, with its note
  and volume. It lists what the program wrote, in words, and which routine wrote it.
  You can mute a voice, or hear one alone.
- **Our own cartridges get sound**, all of it original:
  - **Deep Roots:** digging, finding a seed, bumping into things, and a short tune for each
    region. Each tune lives in its region's bank, so it changes when the bank does.
  - **Night Train:** the engine, which quickens with the train, brakes, doors, and a chime at
    each station. No tune, as the train is the rhythm.
- `emu6502 sound game.nes --wav out.wav` saves what a program plays. JavaScript can take
  sound too.

![A sketch: the Sound button on, and a panel with a wave, note and volume for each voice, above the latest writes](sketch.png)

The names and notes in the sketch are made up.

### Out of scope

- **The C64's sound chip.** `add-nes` said both computers should get sound together. This
  does the NES first, but everything outside the chip itself is shared, so the C64
  needs only its chip. The page shows no Sound button for a C64 until then.
- Recorded sound in our own games. It works for cartridges people open.
- Extra sound chips that some cartridges had, and European consoles.
- Changing notes in the panel, or a volume slider. Computers have one.

## Decisions for the project's owner

Everything else is decided in [the design](design.md). These four are matters of taste:

1. **Is sound off on every visit, or remembered?** I recommend off every time. One click
   turns it on, and a page that remembers could make noise at a bad moment.
2. **Should Deep Roots have tunes, or only effects?** I recommend tunes. They show music
   and effects sharing five voices, which every NES game had to solve. But I can't
   hear them, so you would judge them, and they are easy to leave out.
3. **Slower and lower, or silent below real speed?** I recommend lower. It is what really
   happens to a chip whose clock slows, and you can hear it as you move the slider.
4. **The page opens on Turnip Patrol, a C64 game, so a first visit has no sound at all.**
   I recommend leaving that for now. The alternative is to open on Deep Roots.

## Capabilities

### New Capabilities

- `sound`: how any app takes sound from any machine.
- `nes-sound`: what the NES's sound chip plays, and seeing what it was told.

### Modified Capabilities

- `nes`: its sound chip no longer only keeps time.
- `bundled-roms`: Deep Roots and Night Train have sound.
- `cli`, `javascript-api`, `web-page`: all three can play or save it.

## Impact

- New: `crates/machine/src/sound.rs`, and on the page a panel and a small file that runs
  beside the speakers. No new dependencies.
- `Machine` gains three methods with defaults, so existing machines still compile.
- **BREAKING:** `nes.unsupported` goes, as nothing would be left in it. On an NES,
  `missingHardware()` in JavaScript returns an empty list.
- An NES takes about a quarter longer to emulate with sound on: 2.2 ms a picture in
  WebAssembly, not 1.7. There are 16.6 to spend.
- `add-nes` is built but still open. It should be archived before this one, which
  changes one of its requirements.
