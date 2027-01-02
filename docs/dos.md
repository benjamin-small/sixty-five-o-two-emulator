# Programs for DOS

The [web page](https://benjamin-small.github.io/sixty-five-o-two-emulator/#program=keepers-light) and `emu6502` can run
programs for MS-DOS, the system that most PCs had before Windows. Those are files that end in `.COM` or `.EXE`. With
`emu6502` you can stop one at any moment to see what it is doing.

So far it runs programs that **read and print text and use files**, and small games: there is a screen
with graphics, a keyboard and a timer. Sound and the larger games are [still to come](ROADMAP.md).

## Try one

Five of Microsoft's own tools [come with this project](../crates/roms/ms-dos). So do two programs of ours that are
written to be read: a [small tool](../roms/dos), and [Keeper's Light](../roms/keepers-light), a game.

```
$ emu6502 run crates/roms/ms-dos/SORT.EXE --input names.txt
apple
fig
pear
```

What comes after `--` goes to the program, as if you had typed it after its name in DOS:

```
$ emu6502 run crates/roms/dos/COUNT.EXE --folder . -- README.md
```

| Program | What it does |
|---|---|
| `KEEPER.EXE` | Ours. A game: light the way home for boats at night |
| `COUNT.EXE` | Ours. Counts the lines, words and bytes of a file |
| `CROSSING.COM` | Ours. Goes to protected mode and back, as large games did. [Its guide](../roms/crossing) shows that in the debugger |
| `SORT.EXE` | Sorts lines. `/R` turns the order around, and `/+3` starts at the third letter |
| `FIND.EXE` | Prints the lines with some text in them, as in `FIND "apple" FRUIT.TXT` |
| `DEBUG.COM` | A debugger from 1983, with a small assembler |
| `MASM.EXE` | Microsoft's assembler, from 1988 |
| `LINK.EXE` | Its linker, which makes a program from what MASM made |

## On the web page

Open the list of programs at the top left. The ones that come with the page are under **PC with DOS**.

For your own, use **Open a DOS program** and choose it along with every file it needs, or **Open its folder**. You can
also drop them on the page. If there are several programs, the page asks which to start. It says which files it left
out: DOS names have up to 8 letters, a dot and 3 more, and folders inside the folder don't work yet. Nothing is
sent anywhere.

- **Keys.** While the screen has the focus, the program gets them all, except a few that browsers need. **Shift+Tab** leaves
  the screen. On a phone there are keys to touch, or its own keyboard.
- **Speed.** Old games often count on a slow processor. If one runs too fast, choose an older PC. The page remembers that
  for each program.
- **Files.** They are listed under the screen, and those that the program made or changed are marked. It works on copies,
  which are gone once you start something else. So **download** a saved game to keep it, and choose it together with
  the program next time.
- **Words after the name.** Type them in the box beside `C:\>` and press **Run again**. `COUNT` needs a file's name there, for
  example. **Add files** gives it one.

When a program ends, its last screen stays, and the page says how it ended.

**Split** and **Inside** show what goes on in there, and [a guide further down](#debug-it-on-the-web-page) tries
them out. In the browser's developer console it is called `pc`, and [this is what it can do](../crates/wasm-pc/README.md).

## Your files are safe

A program gets a **copy** of the files in the folder you name with `--folder`, without the folders inside. It
can change or delete them, and yours stay as they were. Without `--folder` there are none.

To keep what it made, name another folder with `--save-changes`. That never replaces a
file that is already there. DOS only knows names such as `REPORT.TXT`: up to eight letters, and three
more after a dot. Files with other names are left out, and `emu6502` lists them.

## Write one

With MASM and LINK you can make DOS programs here. Save this as `hello.asm` in a folder
called `hello`:

```asm
        .MODEL SMALL
        .STACK 256
        .DATA
text    DB 'Hello from DOS', 13, 10, '$'
        .CODE
start:  mov     ax, @DATA
        mov     ds, ax
        mov     dx, OFFSET text
        mov     ah, 09h
        int     21h
        mov     ax, 4C00h
        int     21h
        END     start
```

Then assemble it, link it and run it:

```sh
emu6502 run crates/roms/ms-dos/MASM.EXE --folder hello --save-changes object -- 'hello;'
emu6502 run crates/roms/ms-dos/LINK.EXE --folder object --save-changes program -- 'hello;'
emu6502 run program/HELLO.EXE
```

The `;` tells both not to ask about the rest.

## See what it asks for

A program can't do much by itself. To open a file or print a letter, it asks DOS, with `INT 21h`. The number
in the register `AH` says what for. This lists only that:

```
$ emu6502 trace crates/roms/dos/COUNT.EXE --requests --folder . -- NOPE.TXT
0752:001A  DOS 3D      open a file: NOPE.TXT, to read  ->  failed: there is no such file
0752:0054  DOS 09      print text: "That file cannot be read.\r\n"  ->  done
0752:0059  DOS 4C      end the program: code 1  ->  the program ended with code 1
```

## Look inside a 32-bit game

Most large games from 1993 on are 32-bit programs. DOS can't run those by itself, so they bring a **DOS extender**, such as
DOS/4GW, which starts first and then loads the game. [Crossing](../roms/crossing) shows on a small scale what it does.

Give `emu6502` the game's whole folder. This is the free first episode of *DOOM*:

```sh
emu6502 screen DOOM.EXE --folder . --seconds 12 --png doom.png
```

In `debug`, you begin in the extender. `start` runs on to the game itself:

```
$ emu6502 debug DOOM.EXE --folder .
> start
| DOS/4GW Professional Protected Mode Run-time  Version 1.95
| Copyright (c) Rational Systems, Inc. 1990-1993
This is where the 32-bit program begins.
AX=0000 BX=0000 CX=0000 DX=0000 ESP=00214DF0 BP=0000 SI=0170 DI=0000
DS=0178 ES=0028 SS=0178 CS=0170 GS=0020 EIP=00188B48 --I------ protected
0170:00188B48  EB 78                JMP 00188BC2
```

It compares what is there with the file, and says so if it can't tell. From there on, `break dos 3d` stops when the game opens a
file. That happens in the extender, so you are also told which instruction of the game it is for, and `calls`
lists how the game got there.

## See its screen

A game draws, and `run` only shows what a program prints. `screen` runs one for some
seconds of its own time, presses keys on the way, and saves the picture:

```sh
emu6502 screen crates/roms/keepers-light/KEEPER.EXE --seconds 6 --keys "1:space,3:right" --png night.png
```

That presses the space bar after one second, which starts the game, and the right arrow after three. `2:left+space` would press two
keys at once. A key stays down for a tenth of a second. For a game with files of its own, add `--folder`. Without
`--png` it prints the text on the screen, if there is any. An unknown name for a key gets you a list of
all of them.

The screen has the modes with 40 or 80 columns of text, and these graphics:

| Mode | Dots | Colors | Of |
|---|---|---|---|
| 04h, 05h | 320 × 200 | 4 | CGA, 1981 |
| 06h | 640 × 200 | 2 | CGA |
| 0Dh, 0Eh | 320 or 640 × 200 | 16 | EGA, 1984 |
| 10h | 640 × 350 | 16 | EGA |
| 11h, 12h | 640 × 480 | 2 or 16 | VGA, 1987 |
| 13h | 320 × 200 | 256 | VGA. Most games use this one |

Programs can also set up the card by themselves, for more pages or lines than that.

## Look inside

`debug` stops before the first instruction and waits for you. [`count.asm`](../roms/dos/count.asm) is
the source of this one, if you want to follow along.

```
$ emu6502 debug crates/roms/dos/COUNT.EXE --folder crates/pc/tests/tools/files -- fruit.txt
> break dos 3d
Will stop before DOS 3D (open a file).
> continue
Breakpoint: the program asks for DOS 3D.
AX=3D00 BX=0000 CX=0000 DX=0006 SP=0100 BP=091C SI=008B DI=000F
DS=0763 ES=0763 SS=0793 CS=0752 IP=001A --I----P-
0752:001A  CD 21                INT 21  ; DOS 3D, open a file: fruit.txt, to read
> over
AX=0005 BX=0000 CX=0000 DX=0006 SP=0100 BP=091C SI=008B DI=000F
DS=0763 ES=0763 SS=0793 CS=0752 IP=001C --I----P-
0752:001C  72 31                JB 004F
```

DOS answered with 5 in `AX`. That is the file's number from now on, and `files` shows it. The next
instruction, `JB`, jumps to the error message if the carry flag is set. It isn't.

An address has two parts, such as `0752:001C`: a **segment**, which says where to count from in
steps of 16 bytes, and an **offset**. `ds:0289` counts from the segment in the register `DS`. The program keeps its
count of lines there, so wait for that to change:

```
> watch ds:0289
Will stop when 0763:0289 changes.
> continue
Breakpoint: 0763:0289 changed from 00 to 01 by
0752:008F  83 06 89 02 01       ADD WORD [0289],0001
AX=000A BX=0005 CX=0032 DX=0086 SP=00FE BP=091C SI=008E DI=000F
DS=0763 ES=0763 SS=0793 CS=0752 IP=0094 --I------
0752:0094  83 16 8B 02 00       ADC WORD [028B],0000
> back 1
AX=000A BX=0005 CX=0032 DX=0086 SP=00FE BP=091C SI=008E DI=000F
DS=0763 ES=0763 SS=0793 CS=0752 IP=008F --I--Z-P-
0752:008F  83 06 89 02 01       ADD WORD [0289],0001
```

`AL` is `0A`, the number of a new line. `back` undid the instruction, and it undoes changes to files as well.
`help` lists the other commands, and [the command line guide](cli.md#programs-for-dos) says more about some.

## Debug it on the web page

In Keeper's Light, a boat in the dark drifts onto the rocks. When the light finds it, it turns to the harbor. Let's
stop the game at that moment, and find out what told the boat.

![Inside, paused as the light finds a boat](dos-debugging.png)

**Inside** has the same panels and keys for a PC as for the other computers, and
[Debug a program](debugging.md) explains those. Three are new. **Requests** lists what a program asked of
DOS and the BIOS, **Files** has its files, and **Map** says what is where in memory.

### Stop when a boat turns

Each boat remembers for how long it still knows the way, as a count of turns. In the dark that is 0. Where is
it? [`KEEPER.MAP`](../crates/roms/keepers-light/KEEPER.MAP), which the linker made, has the line `00E4:15B0  boats`.
It counts from where the program starts, which **Map** says is `0752:0000`. And 0752 + 00E4 is 0836, so the
first boat is at `0836:15B0`. In [`boats.inc`](../roms/keepers-light/boats.inc) you can see that five other numbers come before that
count, of two bytes each. So it is at `0836:15BA`.

1. Open [Keeper's Light in Inside](https://benjamin-small.github.io/sixty-five-o-two-emulator/#view=inside&program=keepers-light).
   It plays by itself until you press a key. Leave it to that.
2. Open **Breakpoints**, type `0836:15BA`, choose **When it changes** and press **Add**.
   The game may pause at once, if the light is on that boat already.
3. Press **Restart**, to see it from the start. The breakpoint stays. Soon the game pauses again, and says at the bottom:

   ```
   Paused: 0836:15BA changed from 00 to 4B by MOV WORD [SI+000A],004B, at 0752:07AD.
   ```

4B is 75, so the boat will know the way for 75 turns from now on.

### Why did it?

1. Press **Back** twice. That undoes the `MOV`, and the instruction before it. Now this one is next:

   ```
   Next: JAE 07B2    carries on below, as CF = 1
   ```

   The arrow beside the code shows what it could have done: jump over the `MOV`. It only does that if the
   carry flag, **C**, is 0.
2. So who set the carry flag? The line above it is `CALL 0564`. Click it, and press Enter to go there.
   This is `is_lit`, from [`beam.inc`](../roms/keepers-light/beam.inc). It measures whether the boat is inside the
   beam, and answers with that flag: `STC` sets it, and `CLC` clears it.

So nothing tells the boat. In every turn it asks for itself whether it is in the light.

### Make them all blind

What if that `JAE` always jumped? That is `JMP`, and as both take two bytes, one can take the other's place.

1. In **Memory**, type `0752:07AB` and press Enter. The byte there is `73`, for `JAE`.
2. Click it, type `EB` and press Enter. The code now says `JMP 07B2`.
3. Remove the breakpoint, and press **Resume**.

Now the light passes over the boats, and none of them turns. They all end up on the rocks. **Restart** loads the
program again, and then they can see.

### What did it ask for?

Open **Requests**. Each line says what the program asked, which instruction did, and how it went. **Pause before** stops the
game just before it asks that again. You can also type `dos 3d` as a breakpoint, to wait for a program to open a file.

## What isn't there yet

- **Sound, a mouse and a joystick.** A program that looks for them finds none, and goes on. The speaker's timer
  works, but nobody hears it.
- **A list of a program's routines, a graph of one, its source, and names and comments of your own**, in the page's
  debugger. Inside has those for the C64 and the NES.
- **Pictures larger than 640 × 480**, which cards from 1990 on had. A program that asks for one is told no.
- **How fast the card is.** Drawing takes no longer than using any other memory.
- **32-bit programs on the page.** `emu6502` [runs them](#look-inside-a-32-bit-game), and the page refuses the ones it recognizes.
- **Every 32-bit program.** *DOOM* runs, and nobody has tried many others. Some need pictures larger than ours, or sound. One that switches tasks, or
  starts a virtual 8086, stops and says so.
- **Starting another program.** So `DEBUG` can assemble, run and look at small programs, but `DEBUG HELLO.EXE`
  stops. Use `emu6502 debug` for that.
- **Folders.** All files are in one, on drive C.
- **Programs for Windows.** They are refused by name.

If a program asks DOS for something that isn't there, it stops and you are told what it was. That
is deliberate: a made-up answer would go wrong somewhere else, much later.

## What the BIOS does

DOS is for files and text. For the screen, single keys and the time, programs ask the **BIOS**, which every PC has built in.
Ours does this much, and stops a program that asks for more:

| Request | What for |
|---|---|
| `INT 10h`, 00h | Choose a mode |
| `INT 10h`, 01h | Shape the cursor |
| `INT 10h`, 02h | Move the cursor |
| `INT 10h`, 03h | Where is the cursor? |
| `INT 10h`, 04h | Where is the light pen? |
| `INT 10h`, 05h | Show another page |
| `INT 10h`, 06h | Move text up |
| `INT 10h`, 07h | Move text down |
| `INT 10h`, 08h | Which character is at the cursor? |
| `INT 10h`, 09h | Put characters and their color at the cursor |
| `INT 10h`, 0Ah | Put characters at the cursor |
| `INT 10h`, 0Bh | Choose a color for the oldest graphics |
| `INT 10h`, 0Ch | Draw a dot |
| `INT 10h`, 0Dh | What color is a dot? |
| `INT 10h`, 0Eh | Print a character |
| `INT 10h`, 0Fh | Which mode is it? |
| `INT 10h`, 10h | Look at or change colors |
| `INT 10h`, 11h | Look at or change the shapes of letters |
| `INT 10h`, 12h | Ask about the card, or change its settings |
| `INT 10h`, 13h | Put text on the screen |
| `INT 10h`, 1Ah | Which card is it? |
| `INT 10h`, 4Fh | Larger pictures |
| `INT 10h`, FEh | Is the screen copied to a window? |
| `INT 10h`, FFh | Copy the screen to its window |
| `INT 11h` | What is connected? |
| `INT 12h` | How much memory is there? |
| `INT 15h`, 86h | Wait for a while |
| `INT 15h`, 88h | How much memory is above 1 MB? |
| `INT 16h`, 00h | Wait for a key |
| `INT 16h`, 01h | Is there a key? |
| `INT 16h`, 02h | Are Shift, Ctrl or Alt down? |
| `INT 16h`, 03h | How fast does a key repeat? |
| `INT 16h`, 05h | Add a key, as if someone pressed it |
| `INT 16h`, 10h | Wait for a key, of 101 |
| `INT 16h`, 11h | Is there a key, of 101? |
| `INT 16h`, 12h | Which Shift, Ctrl or Alt is down? |
| `INT 1Ah`, 00h | How long is it since midnight? |
| `INT 1Ah`, 01h | Set how long it is since midnight |
| `INT 1Ah`, 02h | What time is it? |
| `INT 1Ah`, 03h | Set the time |
| `INT 1Ah`, 04h | What day is it? |
| `INT 1Ah`, 05h | Set the date |
| `INT 67h`, DEh | Does another program hand out memory (VCPI)? |

To `INT 15h` with another number the answer is that it can't do that. `INT 33h` is for a mouse, and says that there is
none. `INT 67h` with DEh says no.
The BIOS keeps notes in memory from `0040:0000` on, where many programs look instead of asking: which
keys are down, the mode, where the cursor is, and the time.

## How it works

The PC has a 386, the processor of 1985, and 16 MB of memory. No copy of DOS or of a BIOS is needed, as
we wrote what programs need of them. The processor is checked against
[1.76 million recordings of a real 386](testing.md#the-full-suites), and Microsoft's tools, the BIOS and
the card against DOSBox. The date is always 1 January 1990 unless you say otherwise with `--date`, so that running
a program twice gives the same result.

The shapes of the letters are [Unscii 2.0](http://viznut.fi/unscii/) by viznut, whose 8 by 8 and 8 by 16 fonts are in the
public domain. It lacks four of a PC's 256 characters, which are ours. `scripts/make-font.sh` puts them together.

The [architecture guide](architecture.md#inside-the-pc) says how it is built. To use it from Rust, start with the
documentation of `crates/pc`:

```sh
cargo doc --open -p emu6502-pc
```
