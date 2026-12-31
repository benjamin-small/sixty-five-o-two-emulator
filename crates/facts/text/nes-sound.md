# The NES's sound chip, and what is with it

What each voice is like, and what each register from 4000 on does: sound, sprites and controllers.

Sources: the NESdev wiki. Everything is in our own words.

## Pulse

```fact
id: nes/pulse
see: nes/4000, nes/4001, nes/4002, nes/4003
guide: sound.md#a-sound-is-a-wave
```

A voice that jumps between high and low. The NES has two of them, mostly for the tune.

Pulse 1 has 4000 to 4003, and pulse 2 has 4004 to 4007. They are the same, but for one detail of how they
slide.

A program can choose between four shapes. The thinner ones sound nasal, and the even one sounds full.

These are the only two voices that can slide by themselves, and with noise the only ones that can fade.

## Triangle

```fact
id: nes/triangle
see: nes/4008, nes/4002, nes/4003
guide: sound.md#a-sound-is-a-wave
```

A voice that climbs and falls in 32 steps. It is soft and low, and mostly plays the bass.

It has 4008, 400A and 400B. It is either on or off, as nothing about it can be louder or quieter.

For the same number it plays an octave lower than a pulse.

When it stops, it stays at whatever step it is at. So there is no click, and its line in the Sound panel is
often not at the bottom.

## Noise

```fact
id: nes/noise
see: nes/400c, nes/400e, nes/400f
guide: sound.md#a-sound-is-a-wave
```

A voice that jumps at random. It is for drums, wind, steps and explosions.

It has 400C, 400E and 400F. There is no pitch that you could sing, only 16 speeds.

The chance in it is only apparent. The chip shuffles 15 bits, always in the same way, and the pattern comes
round again after 32,767 steps.

## Recording

```fact
id: nes/recording
see: nes/4010, nes/4011, nes/4012, nes/4013, nes/4015
guide: sound.md#things-a-voice-does-by-itself
```

A voice that plays sound from the cartridge. It has 4010 to 4013.

Each bit moves the speaker a little up or down. That is rough, but it takes only one bit where a CD takes 16.

The chip fetches the bytes itself, and has the processor wait for a few cycles each time. So the program can
do something else while a drum or a voice plays.

Even so, a second takes 4 KB at the best quality. Most games have only a few drums, or none at all.

## Controller

```fact
id: nes/controller
see: nes/4016, nes/4017
```

Four buttons and a pad for four directions. A chip inside sends them to the console one by one.

That way a thin cable is enough. A program has the controller note what is held down, and then reads eight
times: A, B, Select, Start, up, down, left and right.

Most games do that once in every picture.

## A pulse's shape and volume

```fact
id: nes/4000
at: nes Sound, sprites and controllers, 4000
at: nes Sound, sprites and controllers, 4004
see: nes/pulse, nes/4003, nes/4015
guide: sound.md#things-a-voice-does-by-itself
```

How a pulse sounds, how loud it is, and whether it ends by itself.

| Bits | Name | What it does |
|---|---|---|
| 6-7 | Shape | How much of each wave is high: 0 is an eighth, 1 a quarter, 2 half, and 3 three quarters |
| 5 | Hold | 1 goes on until told to stop, and a fade starts over. 0 ends the note after the time in 4003 or 4007 |
| 4 | Fixed volume | 1 keeps the volume below. 0 fades from 15 to 0 |
| 0-3 | Volume | From 0 for silence to 15. For a fade, how slow it is |

The fastest fade takes a 16th of a second, and the slowest one second.

Most music doesn't use the fade. The program stores another volume here in every picture, and so gives its
notes any form it likes.

People call the shape "duty", and the fade "envelope". Three quarters high sounds just like one quarter.

## A pulse's slide

```fact
id: nes/4001
at: nes Sound, sprites and controllers, 4001
at: nes Sound, sprites and controllers, 4005
see: nes/pulse, nes/4002, nes/4003
guide: sound.md#things-a-voice-does-by-itself
```

Slides a pulse up or down by itself, as for a jump or a laser.

| Bits | Name | What it does |
|---|---|---|
| 7 | On | 1 slides, if "how far" isn't 0 |
| 4-6 | How often | 0 is 120 times a second, and 7 is 15 times |
| 3 | Up | 1 slides to higher notes, and 0 to lower ones |
| 0-2 | How far | 1 is the largest step, half of the number for the pitch. 7 is the smallest |

People call this "sweep".

There is a trap in it. The chip always works out where a slide would lead, even if it is off. If that is too
low for it, the voice is silent. So low notes go missing after storing 0 here. With `08`, they don't.

## Pitch, lower part

```fact
id: nes/4002
at: nes Sound, sprites and controllers, 4002
at: nes Sound, sprites and controllers, 4006
at: nes Sound, sprites and controllers, 400A
see: nes/4003, nes/pulse, nes/triangle
guide: sound.md#numbers-in-notes-out
```

How high a note is, in fine steps. 4003, 4007 or 400B has the rest of the number.

| Bits | Name | What it does |
|---|---|---|
| 0-7 | Pitch | The lower eight bits of a number from 0 to 2047 |

A larger number is a lower note. It says how long to wait before the wave moves on. For a pulse, 253 is an A
with 440 waves a second, and for the triangle the A an octave below.

A pulse with a number under 8 is silent.

Storing only here changes the pitch without starting the note again. That is how a note wavers.

If a pulse slides, the chip changes this number itself.

## Pitch, upper part, and start

```fact
id: nes/4003
at: nes Sound, sprites and controllers, 4003
at: nes Sound, sprites and controllers, 4007
at: nes Sound, sprites and controllers, 400B
see: nes/4002, nes/4000, nes/4008, nes/4015
guide: sound.md#numbers-in-notes-out
```

Storing here starts a note, of a pulse or the triangle.

| Bits | Name | What it does |
|---|---|---|
| 3-7 | Length | One of 32 lengths, from a 60th of a second to two seconds. It doesn't count for a note that holds |
| 0-2 | Pitch | The upper three bits of a number from 0 to 2047 |

The lengths aren't in order. The chip has a table of them that suits music: 0 is 10 steps, and 1 is 254. There
are 120 steps in a second.

The voice has to be switched on in 4015, or the note has no length and nothing is heard.

Storing here starts a pulse's wave over, which makes a small click. So a program that only bends a note
leaves this alone where it can.

## How long the triangle plays

```fact
id: nes/4008
at: nes Sound, sprites and controllers, 4008
see: nes/triangle, nes/4003
guide: sound.md#things-a-voice-does-by-itself
```

A second timer that only the triangle has, for short notes.

| Bits | Name | What it does |
|---|---|---|
| 7 | Hold | 1 sets the timer again and again, so that the note goes on |
| 0-6 | Time | How long until it stops, from 0 to 127. 240 of these are a second |

As the triangle has no volume, this is how a program silences it. Storing `80` while it holds does so.

It ends when the first of its two timers runs out: this one, or the length in 400B. People call it the "linear
counter".

## A register that isn't there

```fact
id: nes/4009
at: nes Sound, sprites and controllers, 4009
at: nes Sound, sprites and controllers, 400D
see: nes/triangle, nes/noise, idea/nothing
```

Nothing. The triangle and the noise need only three of their four addresses.

A pulse has its slide at this place, and the other two can't slide.

Some programs store 0 here anyway, as they clear everything from 4000 on in one go.

## The noise's volume

```fact
id: nes/400c
at: nes Sound, sprites and controllers, 400C
see: nes/noise, nes/400e, nes/400f, nes/4000
guide: sound.md#things-a-voice-does-by-itself
```

How loud the noise is, and whether it ends by itself.

| Bits | Name | What it does |
|---|---|---|
| 5 | Hold | 1 goes on until told to stop, and a fade starts over. 0 ends it after the time in 400F |
| 4 | Fixed volume | 1 keeps the volume below. 0 fades from 15 to 0 |
| 0-3 | Volume | From 0 for silence to 15. For a fade, how slow it is |

It is the same as for a pulse, but noise has no shape to choose.

A short fade is all it takes for a drum.

## The noise's speed

```fact
id: nes/400e
at: nes Sound, sprites and controllers, 400E
see: nes/noise, nes/400c, nes/400f
guide: sound.md#things-a-voice-does-by-itself
```

How often the noise jumps, and whether it hisses or buzzes.

| Bits | Name | What it does |
|---|---|---|
| 7 | Buzz | 1 repeats a short pattern, which sounds like metal. 0 hisses |
| 0-3 | Speed | 0 is the fastest, a bright hiss. 15 is the slowest, a rumble |

At speed 0 it may jump every 4 cycles, and at 15 every 4068.

With bit 7, the pattern comes round again after 93 steps instead of 32,767. In rare cases it is only 31, and
which of the two depends on the moment when the bit was set.

## The noise's length, and start

```fact
id: nes/400f
at: nes Sound, sprites and controllers, 400F
see: nes/noise, nes/400c, nes/4003, nes/4015
guide: sound.md#numbers-in-notes-out
```

Storing here starts the noise.

| Bits | Name | What it does |
|---|---|---|
| 3-7 | Length | One of 32 lengths, from a 60th of a second to two seconds. It doesn't count for a noise that holds |

It is the same table as in 4003.

The noise has to be switched on in 4015.

## A recording's speed

```fact
id: nes/4010
at: nes Sound, sprites and controllers, 4010
see: nes/recording, nes/4012, nes/4013, nes/4015
```

How fast to play a recording, and what to do when it is over.

| Bits | Name | What it does |
|---|---|---|
| 7 | Interrupt | 1 interrupts the processor at the end, unless it plays again |
| 6 | Again | 1 starts it over at the end |
| 0-3 | Speed | 0 is the slowest, with 4,182 bits a second. 15 is the fastest, with 33,144 |

Faster sounds clearer, and takes more room in the cartridge. The same recording at another speed is a higher or
a lower drum.

Some games use the interrupt to keep time, and play nothing but silence.

## The recording's level

```fact
id: nes/4011
at: nes Sound, sprites and controllers, 4011
see: nes/recording, nes/4010
```

Where the speaker is for the recorded voice. Playing a recording starts from there.

| Bits | Name | What it does |
|---|---|---|
| 0-6 | Level | From 0 to 127. A bit of a recording moves it by 2 |

A program that stores here thousands of times a second can play sound of much better quality. But then it has
no time for anything else, so it is for title screens.

A high level makes the triangle and the noise quieter, as they share a wire. Some games use that as the only
way to turn the triangle down.

## Where a recording is

```fact
id: nes/4012
at: nes Sound, sprites and controllers, 4012
see: nes/4013, nes/recording, nes/cartridge-program
```

The address where a recording begins, counted in steps of 64 bytes from C000.

| Bits | Name | What it does |
|---|---|---|
| 0-7 | Where | 0 is C000, 1 is C040, and 255 is FFC0 |

So a recording has to be in the upper half of the program. In a cartridge that switches banks, that is often the
one that always stays, where room is dear.

## A recording's length

```fact
id: nes/4013
at: nes Sound, sprites and controllers, 4013
see: nes/4012, nes/recording, nes/4015
```

How many bytes a recording has, in steps of 16.

| Bits | Name | What it does |
|---|---|---|
| 0-7 | Length | 16 times this, and one more: from 1 byte to 4081 |

The longest one takes about one second at the fastest speed, and nearly eight at the slowest.

It counts from the next start, in 4015.

## Copy the sprites

```fact
id: nes/4014
at: nes Sound, sprites and controllers, 4014
see: nes/sprite, nes/2003, nes/pause, idea/page
```

Storing a number here copies that page of memory, 256 bytes, to the video chip's sprites.

| Bits | Name | What it does |
|---|---|---|
| 0-7 | Page | The upper half of the address. 02 copies 0200 to 02FF |

So a game keeps all its sprites in ordinary memory and changes them whenever it likes. Once in each picture, in
the pause, it copies them in one go.

The processor waits while that is done, for 513 cycles or 514. A loop of instructions would take several times
as long.

People call this "OAM DMA".

## Which voices are on

```fact
id: nes/4015
at: nes Sound, sprites and controllers, 4015
see: nes/pulse, nes/triangle, nes/noise, nes/recording, nes/4017
guide: sound.md#try-it-yourself
```

Storing switches the voices on and off. Reading says which of them have something left to play.

| Bits | Name | What it does |
|---|---|---|
| 7 | Recording's interrupt | Reading gives 1 if one is waiting |
| 6 | Beat's interrupt | The same for the one in 4017 |
| 4 | Recording | Storing 1 starts it, unless it is playing, and 0 stops it |
| 3 | Noise | Storing 1 lets it play, and 0 ends its note |
| 2 | Triangle | The same for the triangle |
| 1 | Pulse 2 | The same for pulse 2 |
| 0 | Pulse 1 | The same for pulse 1 |

`0F` is what most programs store at the start: all but the recording.

Switching a voice on doesn't start a note. That takes a store in its last register.

Reading clears bit 6, and storing clears bit 7.

## The controllers, and the first one's buttons

```fact
id: nes/4016
at: nes Sound, sprites and controllers, 4016
see: nes/controller, nes/4017
```

Storing 1 and then 0 has both controllers note what is held. Each read then gives one button.

| Bits | Name | What it does |
|---|---|---|
| 0 | Button | Reading gives 1 if the next button is held. Storing 1 has the controllers look, and 0 has them send |

They come in this order: A, B, Select, Start, up, down, left, right. After those, it only gives ones.

The other bits come from whatever was on the wires, which is mostly `40`. So a program that compares the whole byte
with 1 goes wrong.

On a real NES, a recording that plays can swallow a button now and then. Careful games read everything twice.

## How the sound chip keeps time, and the second controller

```fact
id: nes/4017
at: nes Sound, sprites and controllers, 4017
see: nes/controller, nes/4016, nes/4015, idea/irq
```

Two things that share an address. Storing is for the sound chip, and reading is for controller 2.

| Bits | Name | What it does |
|---|---|---|
| 7 | Longer beat | 1 has the chip count in fives instead of fours, and never interrupt |
| 6 | No interrupt | 1 stops it from interrupting 60 times a second |
| 0 | Button | Reading gives 1 if the next button of controller 2 is held |

The chip has a beat of its own, which fades notes, slides them and ends them.

When an NES is switched on, it wants to interrupt. The processor refuses at first, but a program that allows
interrupts without storing `40` here gets some that it didn't expect.

## After the last register

```fact
id: nes/4018
at: nes Sound, sprites and controllers, 4018-401F
see: nes/sound-and-controllers, idea/nothing
```

Nothing that a program can use.

The factory tested the chip with these. In a finished console they are switched off.

From 4020 on, the addresses are the cartridge's.
