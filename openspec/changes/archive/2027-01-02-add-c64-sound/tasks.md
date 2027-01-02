# Tasks

Each step starts with a failing test. Each part can land by itself, with its own docs.

## 1. A chip that plays

- [x] 1.1 Download the test programs, with a list of them and a test that runs those for the older chip
- [x] 1.2 Voices: pitch, the four waves, sync and ring modulation, and what programs read back from voice 3
- [x] 1.3 How notes rise and fade, until the programs about that pass or are listed with a reason
- [x] 1.4 `Sound::hear_mixed` and the filter's memory. Muting, going back and copying still leave the machine alone
- [x] 1.5 Mixing, volume, speech through the volume, and the filter with its curve, whose source is named
- [x] 1.6 Two waves at once, measured against the recordings from real chips
- [x] 1.7 Our own notes against VICE, with a script that takes the measurements again
- [x] 1.8 `unsupported` goes. `emu6502 sound` and JavaScript work for the C64
- [x] 1.9 The button and the page's words. Ten seconds without gaps, slowed four times, in all three views
- [x] 1.10 Docs: architecture, testing, the command line, JavaScript, BASIC's example, README and roadmap
- [ ] 1.11 A person has heard C64 programs of their own

**Try it:** open a C64 game of your own, and press **Sound off**.

## 2. Seeing it

- [x] 2.1 `Sid::writes` and `Sid::note`, and both in words, tested without a browser
- [x] 2.2 Split the panel into shared and separate parts, with the NES's unchanged
- [x] 2.3 The rising and fading curve, and the filter's
- [x] 2.4 The panel tested by keyboard, for screen readers, with less motion, at every size and with wide letters. Buttons stay put
- [x] 2.5 `voices` in `emu6502 debug`, and `voices` and `writes` in the console, for the C64
- [x] 2.6 Real speed with the panel open, slowed four times
- [x] 2.7 Docs: a guide to this chip beside the NES's, whose steps a test follows
- [ ] 2.8 A person has used the panel to find which routine plays a sound

**Try it:** slow a note down until you can watch the dot move along its curve.

## 3. Our own programs

- [x] 3.1 The shared sound routine, tested for its time and for which sound wins a voice
- [x] 3.2 Turnip Patrol: effects, and the beat that quickens. No turn is missed in ten minutes
- [x] 3.3 Pellet Eater: effects. No turn takes longer than it may
- [x] 3.4 Koi Pond: the tune, the moving filter and the drips
- [x] 3.5 All demos still end on their known pictures
- [x] 3.6 Docs: each program's guide says how its sound works
- [x] 3.7 The validation commands in `AGENTS.md`, and the full suites
- [ ] 3.8 A person has listened to all of it, on a computer and on a phone

**Try it:** play Turnip Patrol with sound on, and listen as the last few aliens speed up.
