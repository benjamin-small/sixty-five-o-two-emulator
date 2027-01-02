# The `emu6502` command

```sh
cargo install --path crates/cli     # or put `cargo run -p emu6502-cli --` in place of emu6502
emu6502 run examples/fibonacci.prg
```

Addresses are hexadecimal; `0600`, `$0600` and `0x0600` all mean the same. In
most shells, quote the `$` form: `'$0600'`.

A `.prg` file says where to load itself in its first two bytes. Any other file
is treated as raw bytes and loads at `$0600` unless you pass `--load`. Programs
start where they were loaded unless you pass `--start`.

## Programs for the C64

`run`, `trace` and `debug` use a flat machine, just a processor and 64K of RAM,
unless you pass `--machine c64`. `screen` always uses a C64, unless the file is for an NES or a PC.

```sh
emu6502 debug game.prg --machine c64
```

The C64 starts up first, then the program is loaded, and cycles are counted from
its first instruction. A program that begins with a BASIC line such as
`10 SYS 2064` starts at that address. Files that aren't `.prg` need `--load`.
One that starts where a ROM or the chips would hide it, such as `$A000`, runs
with them switched out.

The C64 comes with the free Open ROMs. To use ROM files you own instead, pass
`--kernal`, `--basic` and `--characters`. A KERNAL usually needs the BASIC ROM
made for it, so replace both together.

A program that returns goes back to the C64's prompt, which waits for typing.
`run` then carries on to its cycle limit, so pass a smaller `--max-cycles`.

## NES cartridges

A `.nes` file is a whole cartridge, and always runs on an NES. Every command that takes
a program takes one, without being told what it is.

`cartridge` describes one: its board, its chips, and what is in view when the
console is switched on. [The hardware inside a cartridge](cartridges.md) explains what that means.

```
$ emu6502 cartridge crates/roms/deep-roots/deep-roots.nes
MMC1 board (mapper 1)
  128 KB of program ROM, in 8 banks of 16 KB
  8 KB of program RAM, kept by a battery
  8 KB of picture RAM, in 2 banks of 4 KB
  Its background screens are only the first
When it is switched on
The processor sees:
  6000-7FFF  program RAM, all of it
  8000-BFFF  program ROM, bank 0 of 0-7
  C000-FFFF  program ROM, bank 7 of 0-7, always
The video chip sees:
  0000-0FFF  picture RAM, bank 0 of 0-1
  1000-1FFF  picture RAM, bank 1 of 0-1
```

Where banks are switched, an address starts with the number of the bank that is
there: `7:C000`. Everywhere that takes an address in `debug` takes one like that too.

```sh
emu6502 disasm game.nes --bank 3
```

What a battery would keep isn't kept from one run to the next.

## Programs for DOS

A `.COM` or `.EXE` file runs on a PC, without being told. `run`, `trace`, `disasm` and `debug` take
them. [Programs for DOS](dos.md) is the guide.

```sh
emu6502 run crates/roms/dos/COUNT.EXE --folder . -- README.md
```

| Option | Meaning |
|---|---|
| `-- <arguments>` | What the program gets, as if typed after its name. It has to come last |
| `--folder <folder>` | Give the program a copy of the files there, up to 64 MB. Links are left out, as they can lead anywhere |
| `--save-changes <folder>` | Write the files that it made or changed into this folder. Nothing there is ever replaced: if one is in the way, nothing is saved |
| `--input <file>` | What the program reads in place of typing. You can also pipe it in |
| `--date <date>` | The date when the PC starts, such as `1995-12-09` or `1995-12-09T18:30`. Default: noon on 1 January 1990 |
| `--requests` | For `trace`: print only what the program asks of DOS and the BIOS, and how that went |

`--max-cycles` counts instructions here, and is 1 billion unless you say. An address is `0752:001A`, `ds:0080`, an
offset in the program's code such as `001A`, or `$` and one number.

While 32-bit code runs, offsets have up to eight digits, such as `0170:00188B48` or `ds:esi`, and the registers end with
`protected`. The number of a segment then stands for an entry in the program's own table, so an address from one mode
isn't one in the other. `$` and a number always means the same. An address that is in no segment we know of is shown like that
too. `disasm` lists what DOS loads. In a game with a DOS extender, that is the extender: `start` in
`debug` goes to the game itself, and `dis` lists it from there.

What the program prints goes to standard output. In a terminal, bytes that would command it, such as escape
codes, are shown as a PC's screen shows them. Everything `emu6502` has to say about it goes to standard
error. The code that a program ends with is printed there. It isn't a failure of `emu6502`, so that ends with 0.

In `debug`, what the program prints has `| ` in front. The commands are those below, except that a PC has no
`tick`, `uses`, `blocks`, `source`, `explain`, `banks`, `line`, `sprites` or `voices`. These are only for a PC:

| Command | Meaning |
|---|---|
| `break dos 3d` | Stop before the program asks DOS for that. Without a number, for anything |
| `break int 10` | The same for another interrupt |
| `start` | Run to where 32-bit code begins, and say whether that is the program in the file or may be part of its DOS extender |
| `type [text]`, `key <text>` | Type for the program, with Enter or without |
| `files` | The files that are open, and all that there are |
| `areas` | What each part of memory is for |

## run

Runs a program and says why it stopped.

```
$ emu6502 run examples/fibonacci.prg
Stopped at $061B after 277 cycles: reached BRK.
A=E9 X=0C Y=00 SP=FF ----ZC
```

The last column shows the flags that are set, in the order N V D I Z C.

| Option | Meaning |
|---|---|
| `--until <address>` | Stop before running the instruction there |
| `--max-cycles <count>` | Stop after this many clock cycles, even partway through an instruction. Default: 100 million |
| `--run-brk` | Run BRK instructions instead of stopping at them |
| `--json` | Print one JSON object |

## trace

Prints each instruction with the registers as they were before it ran. With
`--cycles`, prints every clock cycle and what the processor was doing in it.
Takes the same options as `run`.

```
$ emu6502 trace --cycles examples/fibonacci.prg
       0  0600 = A9  read   fetch opcode
       1  0601 = 00  read   read value
```

## disasm

Lists a file as assembly. Undocumented opcodes are marked `*`.

## debug

A prompt for stepping through a program and changing it as it runs. Type `help`
there for the commands. This stops in a loop, changes a register, and looks at
the result:

```
> break 0616
> continue
> set a ff
> step
> mem 0200 14
```

Breakpoints can also wait for a byte: `watch 0200` pauses when it changes and says
which instruction did it. `break 0200 read` and `break 0200 written` wait for
those. Any of them can take a range and a condition:

```
> break 0200-02ff written if x = 5
> watch 0200 if 0200 > 7f
```

A condition compares a register, a flag or a byte with a number, using `=`, `<>`,
`<` or `>`. `off` and `on` switch a breakpoint off and on again, and `break` alone
lists them.

To go by routines instead of instructions, use `over` to run a whole routine as
one step, `out` to finish the one you are in, and `until <address>` to run to a
place. `frame` runs to the end of the picture, on a computer that draws one. `calls` shows which calls led to where you are. `step` and `tick` with a
count stop early at a breakpoint.

`next` says what the next instruction will do, without doing it: what it reads and
writes, which registers and flags change, and how many cycles it takes.

```
> next
LDA $0200,X takes 4 cycles.
0200  read 00
A     01 to 00
```

`uses` lists the instructions that name an address, without running them. Those that get
there through a pointer aren't among them, as only running shows where one points.

```
> uses 0201
writes    0607  8D 01 02  STA $0201
reads     0610  7D 01 02  ADC $0201,X
```

`blocks` shows how the routine at an address branches. Each block is instructions that always
run one after the other, and under it is where the processor can go next. Without an address,
it is the routine that the processor is in.

```
> blocks
0600  A2 03     LDX #$03
        then 0602

0602  CA        DEX
0603  D0 FD     BNE $0602
        0602 if it jumps, or else 0605

0605  60        RTS
```

For the programs that come with this project, `source` shows the line that made an
instruction, among those around it. Without an address, it is the next instruction.

```
$ emu6502 debug crates/roms/pellet-eater/pellet-eater.prg --machine c64
> source 09c1 4
roms/pellet-eater/rules.s
   174  bank_pellets:
>  175          ldx cheeks
   176          beq @done
   177          lda unbanked
```

A program from a file has only addresses. `name` gives one a name, and `note` writes a comment on
it. Both show wherever the address does, and every command takes the name in its place:

```
$ emu6502 debug examples/fibonacci.prg
> name 0200 numbers
0200 is now called numbers.
> name 060c add_up
060C is now called add_up.
> note add_up each is the sum of the two before
Wrote that at 060C.
> dis add_up 2
add_up:
060C  18        CLC  ; each is the sum of the two before
060D  BD 00 02  LDA numbers,X
> break add_up if x = 3
```

With only an address, they take it away again, and alone they list what there is. To start with
names, put them in a text file and use `--names`:

```
$ emu6502 debug examples/fibonacci.prg --names fibonacci.txt
```

Each line of it is an address, a name if it has one, and a comment if there is one. After the name can be `code`, or how many
bytes it has.

```
; What I found out about fibonacci.prg
0200 numbers 14
060C add_up code ; each is the sum of the two before
0616 ; on to the next one
```

For one bank of a cartridge, the bank goes in front of the address: `3:8123 draw_player code`.
Its name then brings the bank along, as in `break draw_player`. A condition can't use it, as that reads whichever bank shows.
[The web page](debugging.md#write-down-what-you-find) saves the same kind of file, and the `.labels` files of our own
programs are of that kind too. If a line can't be read, `debug` says which one and why, and doesn't start.

`back` undoes the last instruction, and `back 100` the last hundred. Everything is as
it was then, changes of your own included. It works by keeping copies of the machine,
one for each second of a C64's time and one after each change you make. `--copies`
says how many to keep, 120 unless you say, at up to 0.2 MB each. With `--copies 0`
there is no going back.

`explain` says what the next instruction does, and `explain z` what a flag or anything else is
for, with what it is right now. It is the command below, inside a machine. So `explain d011` says what
is there at this moment and what each of its bits says. A program can't read `d418` back, nor `2001` on an NES, but this says what it was
set to. In a cartridge's ROM, it says which of the board's registers
hears a store.

It also reads commands from a pipe. The web page has the same commands and a few
more in its [console](console.md).

On the C64, the chips set `irq`, `nmi` and `rdy` on every cycle, so changing
those by hand has no lasting effect there.

On an NES, `banks` shows what the cartridge has in view and the latest switches. `break
3:8123` pauses at `8123` only while bank 3 is there.

On a C64, `line` shows what the video chip did on each cycle of a line and when the
processor waited, and `sprites` lists each sprite in the picture. [Watching a sprite take
its time](sprites.md) explains what they show.

`voices` shows what each voice of the sound chip plays, or why it is silent, and the latest writes to
the chip. On a C64 it shows the filter and the volume too. Try it on `examples/note.nes` and
`examples/note-c64.prg`. [How the NES makes sound](sound.md) and [how the C64
does](sound-c64.md) explain what it says.

## explain

Says what an instruction, a flag, a register or a word about them means, or what is at an address.
It needs no program.

```
$ emu6502 explain beq
$ emu6502 explain the stack
$ emu6502 explain carry
error: Nothing is called "carry". Try flag/c, adc, sbc, bcs, bcc or clc.
$ emu6502 explain mmc3
$ emu6502 explain '$D011'
$ emu6502 explain 2000 --machine nes
```

An address is `$` and up to four digits, or exactly four digits without it. Most shells need the quotes
around a `$`. It is about a C64 unless you say `--machine nes` or `--machine flat`, just after it is switched on.

For an instruction it lists the ways to write it, with the bytes and cycles that each takes.
Those come from running it. With `--json`, you get one object with the same facts.
The words are [in Markdown](explanations.md), if you would like to change them.

## screen

Runs a program for a while, then prints the text on its screen. The NES has
no text of its own to print, so it needs `--png`.

```
$ emu6502 screen game.prg
```

| Option | Meaning |
|---|---|
| `--frames <count>` | How many frames to run first; a second has 50 on a C64 and 60 on an NES. Default: 50 |
| `--png <file>` | Save the picture as a PNG instead: 384 by 272 pixels on a C64, 256 by 240 on an NES, and as many as the mode has on a PC |

A DOS program has no frames. It takes these instead, and the options for files and arguments [above](#programs-for-dos):

| Option | Meaning |
|---|---|
| `--seconds <count>` | How many seconds of its own time it runs, such as `2.5`. Default: 1 |
| `--keys <keys>` | Keys to press on the way, each for a tenth of a second. `1:enter,2:left+space` presses Enter after one second and two keys at once after two. A name that isn't there gets you a list of all |

```sh
emu6502 screen game.exe --seconds 3 --keys 1:enter --png title.png
```

Programs that draw their own character shapes may not read as text, and one that
has switched the screen off prints blank rows. Rows that show a bitmap, a picture
drawn dot by dot, are blank too, and `screen` then suggests `--png` on standard error.

## sound

Runs a C64 or NES program for a while and saves what it plays as a WAV file, which any music
player can open.

```sh
emu6502 sound game.nes --seconds 10 --wav out.wav
```

| Option | Meaning |
|---|---|
| `--wav <file>` | The file to save it in |
| `--seconds <count>` | How many seconds of the machine's time to run, up to an hour. Default: 10 |
| `--rate <count>` | How many samples to save for each second. Default: 48000 |
| `--mute <voices>` | Voices to leave out: `pulse-1`, `pulse-2`, `triangle`, `noise` or `recording` on an NES, with `pulse-3`, `pulse-4` and `recording-2` too if its cartridge has an MMC5, and `voice-1`, `voice-2` or `voice-3` on a C64, with commas between |

To hear one voice alone, mute the rest: `--mute pulse-1,pulse-2,noise,recording` leaves the
triangle. Nobody presses any buttons, so a game plays only what it plays by itself.
Deep Roots plays the garden's tune, then its demo. Night Train drives itself. For a C64 you can also use
your own ROMs, with the same options as `screen`.

## JSON

For scripts and coding agents. All numbers are plain decimal integers.

`run --json` prints one object:

| Field | Meaning |
|---|---|
| `stop` | `brk`, `jammed`, `endless_loop`, `address` or `cycle_limit`. The C64 never reports `endless_loop`, because an interrupt can end one |
| `cycles` | Clock cycles run |
| `registers` | `a`, `x`, `y`, `sp`, `pc`, and `flags` |
| `registers.flags` | `negative`, `overflow`, `decimal`, `interrupt_disable`, `zero`, `carry`, each true or false |

`disasm --json` prints one object per line: `address`, `bytes`, `text` and
`undocumented`. Where a cartridge switches banks, each also has `bank`. `trace --json` adds `cycle` and `registers` to each. If the file
ends partway through an instruction, `disasm` shows the leftover bytes as
`.byte`.

`trace --cycles --json` prints one object per line: `cycle`, `address`,
`value`, `write` and `stage`. The wording of `stage` may change between
versions. With `--machine c64`, each also has `video_chip`, which says what that chip did
on the cycle:

| Field | Meaning |
|---|---|
| `line`, `cycle` | Where it is: a line from 0 to 311, and a cycle from 1 to 63 |
| `first`, `second` | What it read in each half: `purpose`, `sprite`, `address` and `value`. `second` is `null` when the processor has it |
| `purpose` | `nothing`, `refresh`, `character`, `bitmap_colors`, `dots`, `sprite_pointer` or `sprite_shape` |
| `asked_to_wait` | Whether the chip asked the processor to wait |
| `waited` | Whether it did. It may finish writing first |

For a DOS program, `run --json` prints one object:

| Field | Meaning |
|---|---|
| `stop` | `finished`, `unknown_request`, `unknown_mode`, `fault`, `task_switch`, `virtual_8086`, `shutdown`, `halted`, `no_more_input`, `address` or `instruction_limit` |
| `message` | The same in words |
| `exit_code` | The code that the program ended with, or `null` |
| `instructions` | How many it ran |
| `registers` | `eax` to `esp`, `eip`, the segments `cs` to `gs`, `protected`, which is true in protected mode, and `flags`, each true or false |
| `printed` | What it printed |
| `files` | Files that it made, changed or deleted: `name`, `bytes` and `change` |

An `address` is an object with `segment`, `offset` and `linear`, the two as one number. In protected mode, `segment` is
the number that the program uses for it. `disasm --json` and `trace
--json` print one object per line, with `address`, `bytes` and `text`. `trace` adds `instruction`, how many ran
before it, and `registers`. `trace --requests --json` has `address`, `request`, `interrupt`, `number`, `description`, `worked` and `result`.

`cartridge --json` prints one object with the same facts as the text.

Problems go to standard error, with a non-zero exit code.
