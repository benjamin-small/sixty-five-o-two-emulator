# BASIC

BASIC is a language for writing your own programs, and for years it was how most
people met one. This version is adapted from the one Microsoft wrote for the 6502 in
the 1970s, which became the C64's.

[Open it on the web page](https://benjamin-small.github.io/sixty-five-o-two-emulator/#view=play&program=basic).
There is already a short program in memory. Type `RUN` and press Return to see it.
Escape stops it. On a phone, touch the screen to type, and use the Run/Stop button.

## Your first program

Type a line without a number and it happens at once:

```
PRINT 2+2
```

Give lines numbers and they become a program. First clear the one that's there with
`NEW`, then type this:

```basic
10 FOR I=1 TO 10
20 PRINT I;"TIMES 7 IS";I*7
30 NEXT I
```

`RUN` runs it and `LIST` shows it. To change a line, type it again, or move up to it
with the cursor keys, change it and press Return. To remove one, type only its
number.

## More to try

A guessing game:

```basic
10 N=INT(RND(0)*100)+1
20 INPUT "YOUR GUESS";G
30 IF G<N THEN PRINT "TOO LOW":GOTO 20
40 IF G>N THEN PRINT "TOO HIGH":GOTO 20
50 PRINT "THAT'S IT!"
```

A wave:

```basic
10 FOR X=0 TO 12 STEP .3
20 PRINT TAB(18+SIN(X)*15);"*"
30 NEXT
```

This one changes the color of the border by putting numbers straight into the video
chip:

```basic
10 FOR C=0 TO 15
20 POKE 53280,C
30 FOR W=1 TO 200:NEXT W
40 NEXT C
```

This one plays a scale. The sound chip is at 54272, and its last register is the volume. 5 says how
fast a note fades, 0 and 1 how high it is, and 4 starts it. Press **Sound off** first, which turns
sound on:

```basic
10 S=54272:POKE S+24,15:POKE S+5,9
20 FOR N=1 TO 8:READ H
30 P=H*17:POKE S,P-INT(P/256)*256
40 POKE S+1,P/256
50 POKE S+4,32:POKE S+4,33
60 FOR W=1 TO 300:NEXT W,N
70 DATA 262,294,330,349,392,440,494,523
```

Change the 33 to 17 for a softer sound, or 129 for noise. The 32 lets go of the note before.
[How the C64 makes sound](sound-c64.md) says what else you can try.

And this looks at BASIC's own memory. Your program is kept at 2049, and you will find
your own text in it, with a single number standing for each word of the language:

```basic
10 REM CAN YOU FIND ME?
20 FOR A=2049 TO 2075
30 PRINT PEEK(A);
40 NEXT
```

## Watch it think

This is where running BASIC on an emulator pays off.

- **Slow it down.** Choose Split, run a program, and drag the speed down. The code
  panel uses Microsoft's own names for the routines.
- **See a sum worked out.** Open the console and type `break frmevl`. Then enter
  `PRINT 2+3*4`. It pauses as BASIC starts on the formula.
- **Run your program a line at a time.** Type `watch curlin` in the console. BASIC
  keeps the number of the current line there, so this pauses each time it moves to
  another. `continue` carries on.
- **Read how it works.** The [source](../roms/basic) has a guide.

## What's different from a C64

- **Nothing is saved.** There are no disk or tape drives, so `SAVE` and `LOAD` say
  they aren't available. Your program is lost when you close the page, restart, or
  choose something else. Copy it down first.
- **Less room.** There are about 29,000 bytes for programs. A C64 has 38,911. BASIC is
  in ordinary memory here, below `$A000`, and not in a ROM. That also means a careless
  `POKE` from 31744 to 40959 can break it. Restart puts it right.
- **Small differences in what it prints.** `LIST` and `BREAK IN` put a space before the
  line number.

These are in the original too, and we left them:

- Pressing Return at an `INPUT` without typing anything stops the program. `CONT` goes
  back to the question.
- The last digit can be off by one after a few sums, as numbers are kept to about nine
  digits. `PRINT ATN(1)*4` ends in 6, but pi ends in 5.
- Pressing Return on a line that says `READY.` gives `?OUT OF DATA ERROR`. BASIC takes
  it for `READ Y`.
- `DEF` only works in a program.
