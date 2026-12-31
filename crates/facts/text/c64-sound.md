# The C64's sound chip

How a voice makes a sound, and what each of the chip's registers does.

Sources: Commodore's *Programmer's Reference Guide*, the data sheet of the 6581, and the memory map at
pagetable.com. Everything is in our own words.

## Voice

```fact
id: c64/voice
see: c64/d400, c64/d404, c64/envelope, c64/filter
guide: sound-c64.md#play-a-note-yourself
```

One of the three things that the chip can play at the same time.

Each has seven registers of its own. Voice 1 has D400 to D406, voice 2 has D407 to D40D, and voice 3
has D40E to D414. The filter and the volume come after those, and are for all of them.

A tune, a bass and drums take all three. So musicians have one voice do the work of several. The best
known way is to run through the notes of a chord on it, 50 times a second.

## The four waves

```fact
id: c64/wave
see: c64/d404, c64/d402, c64/voice
guide: sound-c64.md#four-waves
```

Triangle, sawtooth, pulse and noise: the shape of a wave is what makes a flute sound unlike a trumpet.

A triangle is soft, and a sawtooth is bright. A pulse is only ever high or low. How long it is high can
be chosen, and that changes how full it sounds. Noise goes up and down at random, for drums, wind
and explosions.

A voice can use several at once. They don't add up: the chip's wires pull each other down, and what
is left is thin and strange. With noise among them, it soon goes silent.

## How a note rises and fades

```fact
id: c64/envelope
see: c64/d405, c64/d406, c64/d404, c64/d41c
guide: sound-c64.md#how-a-note-rises-and-fades
```

Each note has four parts, known as attack, decay, sustain and release, or ADSR for short.

It rises to full, falls to a level, and stays there for as long as the program holds it. When the
program lets go, it fades to nothing.

A piano starts at once and then fades. A flute swells and stays. Most of what tells such sounds apart is
this, more than their waves.

The level goes from 0 to 255. On the way down it goes ever slower, as real sounds do.

## Filter

```fact
id: c64/filter
see: c64/d416, c64/d417, c64/d418
guide: sound-c64.md#the-filter
```

Takes some of the sound away: what is above an edge, what is below it, or what isn't near it.

The three voices can each go through it or around it. There is only one, so all that go through get the
same.

Moving the edge while a note plays gives the "wow" that this chip is known for. Few other home
computers could do that.

It was made from parts that vary, so no two C64s sound the same here. A tune could be bright on one,
and dull on another.

## Pitch

```fact
id: c64/d400
at: c64 Sound chip, D400-D7FF by 20
at: c64 Sound chip, D401-D7FF by 20
at: c64 Sound chip, D407-D7FF by 20
at: c64 Sound chip, D408-D7FF by 20
at: c64 Sound chip, D40E-D7FF by 20
at: c64 Sound chip, D40F-D7FF by 20
see: c64/voice, c64/d404, idea/low-byte-first
guide: sound-c64.md#play-a-note-yourself
```

How high a voice's note is. It takes two bytes: D400 and D401, D407 and D408, or D40E and D40F.

| Bits | Name | What it does |
|---|---|---|
| 0-7 | Pitch | Half of a number from 0 to 65,535. The first address has the lower half |

A larger number is a higher note, and twice the number is an octave up.

The chip adds it to a counter 985,248 times a second. Each time that gets to 16,777,216 is one wave.
So an A, with 440 waves a second, takes 7493, or `1D45`.

An American C64 runs a little faster. A tune that was made for one is lower and slower on the other,
unless it has a table of notes for both.

## Pulse width, lower part

```fact
id: c64/d402
at: c64 Sound chip, D402-D7FF by 20
at: c64 Sound chip, D409-D7FF by 20
at: c64 Sound chip, D410-D7FF by 20
see: c64/d403, c64/d404, c64/wave
```

How long each pulse is low, in fine steps. D403, D40A or D411 has the rest of the number.

| Bits | Name | What it does |
|---|---|---|
| 0-7 | Width | The lower eight bits of a number from 0 to 4095 |

It only matters if the voice uses the pulse wave.

## Pulse width, upper part

```fact
id: c64/d403
at: c64 Sound chip, D403-D7FF by 20
at: c64 Sound chip, D40A-D7FF by 20
at: c64 Sound chip, D411-D7FF by 20
see: c64/d402, c64/d404, c64/wave
```

How long each pulse is low, in coarse steps. `08` is half of the wave, which sounds the fullest.

| Bits | Name | What it does |
|---|---|---|
| 0-3 | Width | The upper four bits of a number from 0 to 4095 |

Near either end it is thin and nasal. At 0 the wave is always high, and as only a change can be heard,
that is silence. A pulse without a sound is often one whose width was forgotten.

Changing it while a note plays makes one voice shimmer like two.

## Wave and note

```fact
id: c64/d404
at: c64 Sound chip, D404-D7FF by 20
at: c64 Sound chip, D40B-D7FF by 20
at: c64 Sound chip, D412-D7FF by 20
see: c64/wave, c64/envelope, c64/d405
guide: sound-c64.md#four-waves
```

Picks a voice's wave, and starts and ends its notes. D404 is for voice 1, D40B for 2 and D412 for 3.

| Bits | Name | What it does |
|---|---|---|
| 7 | Noise | 1 for random noise |
| 6 | Pulse | 1 for a wave that is only high or low |
| 5 | Sawtooth | 1 for a wave that climbs and drops |
| 4 | Triangle | 1 for a wave that climbs and falls |
| 3 | Test | 1 holds the wave at its start |
| 2 | Ring | 1 turns the triangle over in time with the voice before, like a bell |
| 1 | Sync | 1 starts the wave over each time the voice before does, like tearing metal |
| 0 | Note | 1 starts a note and holds it, and 0 lets go |

`21` plays a note with a sawtooth, and `20` ends it. The wave has to stay chosen while it fades, or
there is nothing left to hear.

To start another note, a program has to let go first. Storing `21` twice does nothing the second time.

The voice before the first one is voice 3.

## How fast a note rises and falls

```fact
id: c64/d405
at: c64 Sound chip, D405-D7FF by 20
at: c64 Sound chip, D40C-D7FF by 20
at: c64 Sound chip, D413-D7FF by 20
see: c64/envelope, c64/d406, c64/d404
guide: sound-c64.md#how-a-note-rises-and-fades
```

How long a note takes to get to full, and then to fall to the level where it stays.

| Bits | Name | What it does |
|---|---|---|
| 4-7 | Attack | The rise, from 0 for 2 ms to 15 for 8 seconds |
| 0-3 | Decay | The fall, from 0 for 6 ms to 15 for 24 seconds |

`09` starts at once and falls for three quarters of a second, like something that was struck. `A9`
swells for half a second first.

The steps between aren't even. They are close together where notes are short, as that is where people
hear the difference.

## How a note is held, and fades

```fact
id: c64/d406
at: c64 Sound chip, D406-D7FF by 20
at: c64 Sound chip, D40D-D7FF by 20
at: c64 Sound chip, D414-D7FF by 20
see: c64/envelope, c64/d405, c64/d404
guide: sound-c64.md#how-a-note-rises-and-fades
```

The level at which a note stays while it is held, and how long it takes to fade once it is let go.

| Bits | Name | What it does |
|---|---|---|
| 4-7 | Sustain | The level, from 0 for silence to 15 for full |
| 0-3 | Release | The fading, from 0 for 6 ms to 15 for 24 seconds |

With a level of 0, a note fades away by itself even if nobody lets go. That is right for a drum, and
the program can forget about it.

With `F0` it stays at full, and ends as soon as it is let go, like an organ.

## The filter's edge, lower part

```fact
id: c64/d415
at: c64 Sound chip, D415-D7FF by 20
see: c64/d416, c64/filter
```

The finest steps of the filter's edge. D416 has the rest, and most programs only use that.

| Bits | Name | What it does |
|---|---|---|
| 0-2 | Edge | The lower three bits of a number from 0 to 2047 |

The steps are so small that nobody hears them, and leaving this at 0 saves time.

## The filter's edge

```fact
id: c64/d416
at: c64 Sound chip, D416-D7FF by 20
see: c64/filter, c64/d417, c64/d418
guide: sound-c64.md#the-filter
```

Where the filter begins to take sound away, from low notes at 0 to high ones at 255.

| Bits | Name | What it does |
|---|---|---|
| 0-7 | Edge | The upper eight bits of a number from 0 to 2047 |

Raising it a little in every picture opens the sound up, as if someone took a hand from a speaker.

Which pitch a number stands for is different on each C64. In this emulator it goes from 280 waves a
second to 18,000, which is in the middle of what people have measured.

## What goes through the filter

```fact
id: c64/d417
at: c64 Sound chip, D417-D7FF by 20
see: c64/filter, c64/d416, c64/d418
guide: sound-c64.md#the-filter
```

Which voices go through the filter, and how much it stresses what is near its edge.

| Bits | Name | What it does |
|---|---|---|
| 4-7 | Strength | How much louder what is near the edge gets, from 0 to 15 |
| 3 | Outside | 1 filters what comes in from the plug at the back |
| 2 | Voice 3 | 1 sends it through |
| 1 | Voice 2 | 1 sends it through |
| 0 | Voice 1 | 1 sends it through |

People call the strength resonance. With a lot of it, a moving edge seems to sing.

A voice that goes through needs one of bits 4 to 6 in D418 as well, or nothing comes out.

## Volume

```fact
id: c64/d418
at: c64 Sound chip, D418-D7FF by 20
see: c64/filter, c64/d417, c64/voice
guide: sound-c64.md#the-filter
```

How loud everything is, and what the filter lets through.

| Bits | Name | What it does |
|---|---|---|
| 7 | Voice 3 off | 1 silences it, unless it goes through the filter |
| 6 | High | 1 lets through what is above the filter's edge |
| 5 | Middle | 1 lets through what is near it |
| 4 | Low | 1 lets through what is below it |
| 0-3 | Volume | From 0 for silence to 15 for full |

`0F` is full volume without the filter, and `1F` the same with low notes let through. A C64 starts at 0,
so a program that forgets this is silent.

Each change of the volume makes a small click. That was a fault, but someone found that thousands of
clicks a second can play a recording. That is how a C64 talks, and plays real drums.

Voice 3 can be off so that a program can use what it does without anyone hearing it. See D41B.

## Paddles

```fact
id: c64/d419
at: c64 Sound chip, D419-D7FF by 20
at: c64 Sound chip, D41A-D7FF by 20
see: c64/sound-chip, c64/dc00
```

How far two knobs are turned: one in D419, and the other in D41A.

| Bits | Name | What it does |
|---|---|---|
| 0-7 | Turned | From 0 to 255 |

A paddle is a knob with a button, for games with a bat and a ball. It is plugged in where a joystick
goes, and so is a mouse, which uses the same two.

They have nothing to do with sound. The chip only had room for them.

This emulator has no paddles, so both read `FF`.

## Voice 3's wave

```fact
id: c64/d41b
at: c64 Sound chip, D41B-D7FF by 20
see: c64/d41c, c64/d418, c64/wave
```

How high voice 3's wave is at this moment. It can only be read.

| Bits | Name | What it does |
|---|---|---|
| 0-7 | Height | From 0 at the bottom to 255 at the top. 128 is the middle |

With noise, this is a new random number each time, and many games use it as dice. For that they have to
do without the voice, so they switch it off in D418.

With a slow triangle, a program can add it to another voice's pitch, and that voice wavers like a
singer.

## Voice 3's level

```fact
id: c64/d41c
at: c64 Sound chip, D41C-D7FF by 20
see: c64/d41b, c64/envelope, c64/d416
```

How loud voice 3's note is at this moment. It can only be read.

| Bits | Name | What it does |
|---|---|---|
| 0-7 | Level | From 0 for silence to 255 for full |

It rises and falls as D413 and D414 say. A program can use that for something else, such as moving the
filter's edge with every note.

## After the sound chip's registers

```fact
id: c64/d41d
at: c64 Sound chip, D41D-D7FF
see: c64/sound-chip, idea/nothing, idea/mirror
```

Nothing. The chip has 29 registers, and these addresses come after the last one.

Reading gives whatever byte was last on the chip's wires, until that fades.

There is room for 32, so three are left over. From D420 on, the same registers come round again.
