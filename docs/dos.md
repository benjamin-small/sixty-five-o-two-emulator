# Programs for DOS

`emu6502` can run programs for MS-DOS, the system that most PCs had before Windows, and you can
stop one at any moment to see what it is doing. Those are files that end in `.COM` or `.EXE`.

So far it runs programs that **read and print text and use files**. Games need a screen, a
keyboard that is read as you press it, and sound. Those are [still to come](ROADMAP.md).

## Try one

Five of Microsoft's own tools [come with this project](../crates/roms/ms-dos), and a
[small program of ours](../roms/dos) that is written to be read.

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
| `COUNT.EXE` | Ours. Counts the lines, words and bytes of a file |
| `SORT.EXE` | Sorts lines. `/R` turns the order around, and `/+3` starts at the third letter |
| `FIND.EXE` | Prints the lines with some text in them, as in `FIND "apple" FRUIT.TXT` |
| `DEBUG.COM` | A debugger from 1983, with a small assembler |
| `MASM.EXE` | Microsoft's assembler, from 1988 |
| `LINK.EXE` | Its linker, which makes a program from what MASM made |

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

## What isn't there yet

- **A screen, a mouse, sound and a timer.** A program that asks the BIOS for one stops, and
  `emu6502` says what it asked for. One that writes to the screen's memory runs, but you won't see it.
- **32-bit programs**, such as most large games from 1993 on. They stop when they switch the processor to protected mode.
- **Starting another program.** So `DEBUG` can assemble, run and look at small programs, but `DEBUG HELLO.EXE`
  stops. Use `emu6502 debug` for that.
- **Folders.** All files are in one, on drive C.
- **Programs for Windows.** They are refused by name.

If a program asks DOS for something that isn't there, it stops and you are told what it was. That
is deliberate: a made-up answer would go wrong somewhere else, much later.

## How it works

The PC has a 386, the processor of 1985, and 8 MB of memory. No copy of DOS or of a BIOS is needed, as
we wrote what programs need of them. The processor is checked against
[1.76 million recordings of a real 386](testing.md#the-full-suites), and Microsoft's tools against
DOSBox. The date is always 1 January 1990 unless you say otherwise with `--date`, so that running
a program twice gives the same result.

The [architecture guide](architecture.md#inside-the-pc) says how it is built. To use it from Rust, start with the
documentation of `crates/pc`:

```sh
cargo doc --open -p emu6502-pc
```
