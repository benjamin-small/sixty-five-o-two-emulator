# The console

The web page has a console for looking inside the C64 or NES while it runs, and for
changing it. Press **Console** at the top of
[the page](https://benjamin-small.github.io/sixty-five-o-two-emulator/), in any
view. It is
[browser-terminal](https://www.npmjs.com/package/@benjamin-small/browser-terminal)
with commands for the emulator added.

Escape closes it. Everything is still there when you open it again.

## Try it on Pellet Eater

Choose it with the button at the top of the page that names what is running. Then
start a game: click the screen and press Space.

**Give yourself nine lives.** `lives` is the name the game's source gives to a
byte of memory. The game doesn't even pause.

```
poke lives 9
```

**Make the owls harmless.** `check_caught` is the routine that sees whether an
owl has you. `60` is the instruction RTS, "return", so now it returns before
looking. Put back `a5` to undo it.

```
poke check_caught 60
```

**Stop when something happens.** `bank_pellets` runs when the hamster reaches
its nest. This pauses the game there:

```
❯ break bank_pellets
Will pause at 09C1 (bank_pellets).
Paused at 09C1 (bank_pellets): LDX cheeks
```

Now look around. `stack` shows how it got there, `dis` shows what comes next,
and `step` runs one instruction. When you have seen enough:

```
delete bank_pellets
continue
```

**Find out what changes something.** Which code fills the hamster's cheeks?

```
❯ watch cheeks
Will pause when 000F (cheeks) changes from 02.
Paused: 000F (cheeks) changed from 02 to 03 by INC cheeks, at 0FE6 (in arrive).
```

So it is a routine called `arrive`. You can read it in
[the game's source](../roms/pellet-eater).

**Or ask first.** `uses` lists every instruction that names something, without running
any of them:

```
uses cheeks
```

And `source` shows what the programmer wrote there, comments and all:

```
source arrive
```

**See where the time goes.**

```
❯ hot | head 5
┌────────────────┬─────────┐
│ routine        │ percent │
├────────────────┼─────────┤
│ draw_column    │    22.8 │
│ show_actors    │    18.8 │
│ copy_behind    │    16.9 │
│ wait_for_frame │    16.5 │
│ copy_character │    11.8 │
└────────────────┴─────────┘
```

## Try it on Turnip Patrol

The page opens on this one. Choose it as before if something else is running.

**Hurry the fleet.** `fleet_speed` is how often it moves, up to `ff`. The next
fleet sets it again.

```
poke fleet_speed ff
```

**Never a dull moment.** `raid_wait` is how long the aliens wait between raids.
This makes it a fiftieth of a second:

```
poke raid_wait 1
```

**Catch a thief.** This pauses the game as a turnip comes out of the ground:

```
❯ break take_turnip
Will pause at 13DA (take_turnip).
Paused at 13DA (take_turnip): LDA #$00
```

**See an interrupt.** The sky and the soil have different colors because the video
chip interrupts the processor as the beam reaches the soil. `break soil_colors`
pauses there, and `stack` shows what the processor was in the middle of.

[The game's guide](../roms/turnip-patrol) explains how it draws so much at once.

## Try it on Deep Roots

This one is for the NES, and most of it is out of sight. `banks` shows which parts of
the cartridge are in view:

```
banks
```

**Catch it switching.** Leave the game to play by itself. This pauses when the mole
walks into another region:

```
break choose_bank
```

`out` finishes the switch, `switches` lists it, and `dis 8000` shows code that wasn't there
before.

**Catch a note.** `voices` lists what is playing. This pauses when the game is about to
start another:

```
break start_note
```

`out` finishes the job, and `writes` lists the numbers it gave the sound chip, in words.
[How the NES makes sound](sound.md) explains them, and [so does the C64's guide](sound-c64.md).

**Look for one bank only.** `8000` is a different place in each. This one waits for the
crystal caves:

```
break 3:8000
```

Several regions have a routine called `move`. A name means the one that is in view.

[The hardware inside a cartridge](cartridges.md) explains why it works like this.

## And on the rest

In BASIC, `watch curlin` runs your own program a line at a time.
[Its guide](basic.md) has more.

Broke something? The page's **Restart** button starts the game afresh. It keeps
your breakpoints.

**Pause only sometimes.** A condition goes in quotes, because the console has its
own use for `<`, `>` and `=`:

```
watch lives if 'lives < 2'
```

It compares a register, a flag or a byte with a hexadecimal number, using `=`,
`<>`, `<` or `>`.

**Go back.** Went too far? `back` undoes the last instruction and `back 100` the last
hundred. Everything is as it was then, so you can look around and go on from there.

**Go by routines.** Once paused, `over` runs a whole routine as one step, and
`out` finishes the one you are in. `calls` shows how it got there:

```
calls
```

Breakpoints set here are in the **Breakpoints** list in Split and Inside, and the
other way round. There you can also click beside a line of code.
[Finding a bug on the page](debugging.md) shows how.

## Commands

Several have a one-letter short form, shown in brackets.

| Command | What it does |
|---|---|
| `step [count]` (`s`) | Pause, then run one instruction or several |
| `tick [count]` (`t`) | Pause, then run one clock cycle or several, and list them |
| `frame [count]` | Pause, then run to the end of the picture, or of several |
| `over` (`o`) | Pause, then run one instruction, or a whole routine if it calls one |
| `out` | Pause, then run until the current routine returns |
| `until <address>` (`u`) | Pause, then run to an address |
| `back [count]` | Pause, then go back one instruction or several |
| `continue` (`c`) | Carry on. You can keep typing while it runs |
| `pause` | Pause |
| `speed [cycles]` | How fast it runs, in clock cycles a second. `speed real` is as fast as a real one |
| `jump <address>` (`j`) | Carry on from another address |
| `reset` | Press the computer's reset button. A C64 goes to its prompt, and an NES game starts over |
| `regs` (`r`) | Registers, flags and the next instruction |
| `next` (`n`) | What the next instruction will read, write and change, before it does |
| `explain [name]` | What an instruction, flag, register or word means, such as `explain z`, or what is at an address: `explain d011`. Without a name, the next instruction |
| `mem <address> [count]` (`m`) | Memory, 64 bytes unless you say |
| `dis [address] [count]` (`d`) | Assembly, 10 instructions unless you say |
| `source [address] [count]` | Lines of source around the one that made an instruction, for the page's own programs |
| `uses <address>` | What calls, jumps to, reads or writes something |
| `blocks [address]` | How a routine branches: what always runs together, and where it can go next. Without an address, the routine that is running |
| `stack` | What is on the stack, last thing pushed first |
| `calls` | The calls that led here, latest first |
| `hot` | Routines by their share of the time |
| `names [text]` | Routines and variables, or those with some text in their name |
| `name <address> [name]` | Name an address, or without a name, take away one of yours. `name` alone lists yours |
| `note <address> [words]` | Write a comment on an address, or without any words, take it away. `note` alone lists yours |
| `banks` | NES only: which bank of each of the cartridge's chips is where |
| `switches` | NES only: the latest times the cartridge changed what is where, latest first |
| `line` | C64 only: what the video chip did on each cycle of a line, and when the processor waited |
| `sprites` | C64 only: each time a sprite is shown in the picture, and where |
| `voices` | What each voice of the sound chip plays, or why it is silent |
| `writes` | What the sound chip was told, latest first |
| `set <name> <value>` | Change `a`, `x`, `y`, `sp` or `pc`, or a flag: `n`, `v`, `d`, `i`, `z`, `c` |
| `poke <address> <byte>...` | Change memory, one byte or several in a row |
| `break` (`b`) | List what will pause it |
| `break <address> [if '<condition>']` | Pause at an address |
| `break <address> <read, written or changed> [if '<condition>']` | Pause when that happens to a byte |
| `watch <address> [if '<condition>']` | Pause when a byte changes, and say what changed it |
| `off <address>`, `on <address>` | Stop pausing for an address for now, and start again |
| `delete <address>` | Stop pausing for an address |

`help` lists these and the console's own commands, and `help watch` explains
one.

- **Addresses and bytes** are hexadecimal, without a `$`: type `d020`, not
  `$d020`. To the console, `$` starts a variable. Counts are ordinary numbers.
- **Several addresses in a row** work for breakpoints: `watch 0400-07e7` pauses
  when anything on the screen changes.
- **One bank of a cartridge** goes before the address: `break 3:8123`.
- **`step` and `tick` with a count** stop early at a breakpoint.
- **Names** work wherever an address does, and Tab finishes them. The
  page's own programs come with names. For others, [give your own](debugging.md#write-down-what-you-find):
  `name 0813 draw_player`.
- **Results are tables**, so the console's filters work on them. For example,
  `names | filter {|n| $n.kind == 'variable'}` lists only the variables.
- **Changes don't pause the game.** Changing a value in one of the page's panels
  does.

The [command line tool](cli.md#debug) has most of the same commands in
`emu6502 debug`, and they mean the same there.
