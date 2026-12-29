# Design

## Context

`crates/nes/src/apu.rs` already has note lengths, the chip's own timer, both interrupts, and
recorded sound down to the paused processor. The public tests for those pass. It keeps
the pitches and volumes that programs write, but nothing reads them.

Missing: waves, fading and sliding notes, the triangle's second timer, the random bits behind
noise, mixing, and a way out of the machine.

A throwaway version was built to settle the risky parts, on a busy M-series Mac. The numbers
about the page come from it. The rest were measured again with the finished code of part 1.

## Decisions

### Sound is collected, like activity

`crates/machine` gains `Sound`, a plain struct beside `Activity`. The machine gives it a level on
every cycle, and an app takes the samples when it likes. All of it is public:

- `enabled`: off until an app asks. `rate`: samples for each second of the machine's own time.
- `samples`: what is ready, as 16-bit numbers, up to a `limit`.
- `muted`: voices the app doesn't want to hear.
- `recent`: each voice's own level, over the last 60th of a second, for drawing.
- `filters`: what the console's wiring takes away.

`Machine` gains `sound()`, `sound_mut()` and `voices()`, which are empty by default. `voices()`
gives each one's name and the highest level it can have, so an app can draw any machine's waves.
Switching on starts from the level there is, so it makes no click.

It belongs to the listener, not the hardware. So muting changes nothing a program could
notice, and going back leaves it alone. Calling the app for every sample was considered, but that is
slow in JavaScript, and a machine that holds a callback can't be copied or compared.

### From 1.79 million levels a second to 48,000

Taking every 37th level adds notes that aren't there, as film makes wheels turn backwards. Here is
how loud those are for a pulse of 1,834 waves a second, listening below 16,000:

| Way | False notes, against the real one |
|---|---|
| Take the nearest level | 14 dB quieter |
| Average those in between | 27 dB quieter |
| **Add a smooth step for each change** | **81 dB quieter**, which nobody can hear |

The third is chosen. Each time the level changes, it adds a ready-made curve of 16 samples in place
of a sharp edge. The curves are worked out as the library compiles, so it needs no float math
library. Running uses only whole numbers, so every computer gives the same samples.

| One picture in WebAssembly, of 16.6 ms | Time |
|---|---|
| Before | 1.7 ms |
| New voices, sound off | 1.9 ms |
| Four voices playing | 2.3 ms |
| The worst a program could ask for | 2.7 ms |

The page keeps real speed with sound collected and the browser slowed four times, in all three
views, even with the worst a program could ask for: 1.000 of real speed over ten seconds each. Playing it is part 3.
Outside the browser, an NES runs 11 times as fast as a real one with sound off, 10 with four voices
and 8.5 at worst.

### Mixing

The console doesn't simply add its voices: loud ones hold each other down. The published formulas for that
are used, in whole numbers. Then its wiring cuts what is below 90 waves a second, and some of what is
above 14,000. With that, the twelve tones of a test program compare as they do in a recording of a real NES:
once the average difference is taken away, pulses are within 0.7 dB, and every voice within 1.6.
Noise is furthest, as it has the most of the highest sound.

### From the page to the speakers

On each refresh, `Machine` posts the samples to an `AudioWorklet`, a small program that the browser runs
beside the speakers, apart from the page. It keeps about 50 ms waiting, and fades out if that runs
dry. This needs no shared memory, which GitHub Pages can't allow. A sound follows its cause by about
75 ms. Measured, 53 to 57 of those are ours, and the browsers say they add 16 to 24.

| Gaps in 10 to 12 seconds of Inside | 25 to 30 ms waiting | 50 ms |
|---|---|---|
| Chromium, and the same slowed four times | 0 | 0 |
| Firefox | 0 | 0 |
| Safari's engine | 1 | 0 |

Two other ways were ruled out without trying them. A new piece of sound for each refresh has to be joined without a
click 60 times a second. `ScriptProcessorNode` stalls when the page does, and is deprecated.

**Two clocks.** The page and the sound card each keep their own time. If they differ by 200 parts in a million, 50 ms
is gone in four minutes. So the worklet says how much is waiting, and the page asks for up to 0.5% more or
fewer samples. In simulated runs of 20 minutes, with clocks up to five times further apart and some late refreshes,
there were no gaps, and the pitch was never off by more than 0.4%. If over 100 ms is waiting, the extra
is dropped.

**Built, and slowed four times,** Night Train kept real speed for ten seconds without a gap, in each view
and in all three browsers. Only Chromium can really be slowed. In the others, the page wasted three times
the time that each refresh had taken.

The worklet must be a file of its own, imported with `?worker&url`. Otherwise the build tucks it into another
file, and the page's own rules against foreign scripts then refuse it, in all three browsers.

### What you hear, and when

| What is happening | Sound |
|---|---|
| Real speed | As a real NES |
| Slower, down to a tenth | Lower by as much. The page asks for more samples from each machine second |
| Slower than that | None |
| Paused, or at a breakpoint | Fades out in 5 ms, so no note hangs |
| Any step, forwards or back | None, even if it takes a while |
| The page is hidden | None, as the machine stops then |
| A computer that can't keep up | Gaps, each faded. The page already says it is slow |

### The button

It goes after Restart, and says **Sound off** or **Sound on**. Browsers want a click before any sound, and this
is one. It is only there for a machine with voices. Nothing for sound is downloaded before the first click.
If the browser can't play sound, it says **No sound**, and a notice says why. Pressing it tries again.
Someone who presses it with a mouse goes on playing: the keys stay with the game.
A demo that plays itself is heard too, as whoever turned sound on wants to hear something.

### The Sound panel

A tab in Split and Inside, after Cartridge and Tiles:

```
Pulse 1    ▔▁▁▁▔▁▁▁▔▁▁▁▔▁▁▁   G4  392 Hz   ▮▮▮▮▮▮▯▯▯   [Mute] [Only this]
Triangle   ╱╲╱╲╱╲╱╲╱╲         G2   98 Hz   ▮▮▮▮▮▮▮▮▮   [Mute] [Only this]
Noise      ▁▔▁▁▔▁▔▔▁▔▁▁▁▔▔▁   no note      ▮▮▮▮▯▯▯▯▯   [Mute] [Only this]
...
Latest writes
4003  09  Pulse 1 starts a note, and lasts until it is told to stop   by play_tune
4002  1C  Pulse 1's pitch: 392 waves a second                         by play_tune
```

- **Waves** are lined up so that a steady note stands still, and show with sound off. When you slow
  down, a line on each shows where the chip is now.
- **Writes** come from `apu.writes`, which works as `cartridge.switches` does and goes back in time with the
  machine. Choosing one shows the code.
- In Inside there is less room, so the volume and the words go and the buttons are icons.

**Built, with these changes:**

- **Waves come from the chip's next moments, not from `recent`.** `Machine::levels_ahead` lets a copy of the chip play on.
  `recent` needs sound to be collected, and is out of date after a step back or a change by hand. A
  60th of a second for all five voices takes about 1.5 ms, four times a second at most. `recent` stays for other apps.
- **`Apu::note` says what a voice plays, or why it is silent.** The panel, **Chips**, the console and the
  debugger all use it, so they can't disagree. JavaScript has it as `nes.notes`.
- **Writes are worded as orders,** as in "Pulse 1: start a note, G4". What an order leads to depends on the rest
  of the chip. The sketch's "lasts until it is told to stop" comes from another write.
- **A write made by hand** says "by hand", and leads to no code.
- **The console has `voices` and `writes`,** as it has `banks` and `switches`. In `emu6502 debug`, `voices`
  shows both. That has no names, so it gives addresses.
- **Muted voices stay muted** when the same program restarts, but not for another one.

Changing the chip by hand found three mistakes, now fixed. A new "until told to stop" was undone a
cycle later. A volume above the highest took ages to come down. Stopping a recording while the
processor waited for it made the next read too short. `Voice::next_holds` became optional to fix the first, which
breaks programs that use it.

**Slowed four times** in Chromium with the panel open and sound on, both games kept real speed for ten seconds with no gaps.
The panel costs no more than Cartridge or Map, which it takes turns with.
In Safari's engine, wasting time as before, one of seven runs had 3 gaps. Firefox had none in three of four runs and
7 in the other on a quiet computer, and up to several hundred on a very busy one, with the panel closed too.

**Chips** already describes the voices in words, and will add how each fades and slides. A roll of past
notes and a chart of frequencies were left out, to keep the panel readable.

### Our own games

Room measured in the files that ship, and time over three minutes of each demo and three of play:

| | Free in the bank always in view | Free cycles in a picture, of 29,780 |
|---|---|---|
| Deep Roots | 11.5 KB, and 14.6 KB in each region's bank | 23,000 at worst |
| Night Train | 4.4 KB, and an empty 8 KB bank beside it | 24,000 usually, 2,200 at worst |

One sound routine in `roms/shared` runs last in each picture's interrupt, so a tune doesn't stumble
while a region is drawn. A test holds it to 1,500 cycles. An effect borrows a voice from the tune and gives it
back. A tune stops before its bank is switched away, so its notes are never read from the wrong one.

### Changing registers by hand

`poke` promises to do what a write would. For the sound chip it only changes the stored number, and `$4015`
ignores it. Shape, volume and pitch will be read from those numbers, so a poke is heard at once. Its
documentation will say what it can't do, such as start a note.

### Ready for the C64

Its sound chip, the SID, has three voices. It will hold a `Sound` too, and give it a level each cycle at the C64's own
clock. There is room for eight voices, and the filters are a list. The button, worklet, waves, WAV files and
JavaScript then work unchanged. Only the words for its registers are new.

### Checking it

- **Timing and recorded sound:** the programs already used. All still pass with the new voices in.
- **Mixing:** Shay Green's `apu_mixer`, in the same collection. It plays a voice against its opposite, which
  leaves silence only if the mix is right. Three of its four programs leave under 2% of a beep. With the triangle
  11% too loud, 8% was left; with voices simply added, over 20%. So a limit of 3% finds mistakes. The fourth is
  for the ear.
- **Volumes:** Damian Yerrick's `volume_tests`, also there, with that recording of a real NES. The test holds only
  measurements of the recording.
- **Fading, sliding and the triangle's second timer:** our own tests, from published descriptions. We found no
  program that checks them by itself.

`apu_mixer` has no license. `volume_tests` has the zlib license, but doesn't say whether that covers the
recording. So both are downloaded and never committed. `dmc_tests` doesn't say what it expects, so it isn't used.
AccuracyCoin still isn't either.

## Risks

- **Nobody has listened yet.** Tests can say a note is right, not that a game sounds good. A person has to.
- **Phones are untried.** An iPhone's silent switch may mute the page, which can't tell.
- **CI's computers have no sound card.** In a Linux container without one, Chromium and Safari's engine
  pass every test. Firefox never starts playing, so CI skips those tests in it.
- **The time that the games' sound routine takes was a guess** until it was written. With everything starting
  at once it is 1,180, 1,217, 1,422 and 1,182 cycles in Deep Roots' four regions, and 725 in Night Train.
  At worst a turn leaves 22,000 and 20,000 free. A picture in which Night Train finishes redrawing
  everything in the dark has 1,900 left, where it had 2,200.
