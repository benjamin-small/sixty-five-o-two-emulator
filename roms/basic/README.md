# BASIC

This is BASIC for the Commodore 64, adapted from the 6502 BASIC that Microsoft
wrote from 1976 to 1978. Versions of it were in the Apple II, the Commodore PET and
later the C64, so for many people it was the first thing they saw on a computer.
[docs/basic.md](../../docs/basic.md) shows how to use it.

Microsoft published [its source](https://github.com/microsoft/BASIC-M6502) in 2025,
under the MIT license that is [here too](LICENSE). We started from commit
`7460af2c03ae19c0e60ff327489229d2005b9357`. Microsoft didn't make this version and
doesn't endorse it.

It is an ordinary C64 program, [`basic.prg`](../../crates/roms/basic/basic.prg).

## Reading the source

It is about 5,500 lines of 6502 assembly, and most of the comments are Microsoft's
own. THEIRS ARE IN CAPITALS, as computers then often had no others. Ours are
like this sentence. Names are short because their assembler only read six letters.

[`explanation.txt`](explanation.txt) is Microsoft's own tour, from the top of the
original file. It starts with a list of the bugs they fixed. Then this order works
well:

| File | What to look for |
|---|---|
| `zero_page.inc` | Everything BASIC remembers. `chrget`, at the end, is a routine that changes itself as it runs |
| `words.s` | Every word of the language, and a table of where each one's code is |
| `ready.s` | Reading a line, and `crunch`, which shrinks each word to one byte |
| `statements.s` | `newstt` runs one statement after another. `for`, `goto` and the rest follow |
| `print.s`, `input.s` | Talking to people |
| `formulas.s` | `frmevl` works out `2+3*4` in the right order, using the stack |
| `variables.s` | Finding a variable, or making one |
| `strings.s` | Text, and `garba2`, which makes room by finding text that nothing uses any more |
| `storage.s`, `memory.s` | Making room; `PEEK`, `POKE` and `WAIT` |
| `arithmetic.s`, `numbers.s`, `functions.s` | Numbers with a fraction, on a processor that can only add and subtract whole ones up to 255 |
| `begin.s` | Starting up |
| `c64.s` | What we added |

`macros.inc` explains the shorthand, such as `ldwd` to load two bytes at once.

To watch any of this happen, open BASIC on the web page, type `break frmevl` in the
console, and enter a sum.

## From Microsoft's file to these

The original is one file for an assembler of the time, and could build BASIC for six
machines. We converted it to `ca65`, kept only the Commodore parts, and split it by
subject. Before changing anything else, we built both and got the same 8,769 bytes.
The [design notes](../../openspec/changes/archive/2027-01-02-add-basic/design.md) have the details.

## What we changed

It was written for the PET. Each change has a comment starting `C64:`.

| Where | Change |
|---|---|
| `system.inc` | The C64's addresses for the clock, the cursor, input and output |
| `zero_page.inc` | Starts at `$06`, which puts most things where C64 programs expect them. The jump for `USR` moved to `$0310` |
| `main.s` | A load address, and a jump to the start-up code |
| `words.s`, `print.s`, `input.s`, `c64.s` | `LOAD`, `SAVE`, `VERIFY`, `OPEN` and `CLOSE` say there are no drives. So does using a file. `SYS`, which was in the PET's ROMs, is ours. It takes A, X, Y and the flags from 780 to 783, and leaves them there |
| `strings.s`, `ready.s` | `VAL` puts a zero after its text for a moment. If the number was too big, it stayed there and cut off the program's line |
| `statements.s` | STOP. The C64 only says whether the key is down |
| `ready.s`, `statements.s` | The π key, which our system software gives another number |
| `memory.s` | `PEEK` can look at BASIC itself. The original hid it. STOP gets out of `WAIT` |
| `functions.s` | `RND(0)` reads the C64's timers |
| `arithmetic.s` | `WAIT 6502,1` is a joke that Microsoft hid in the code. It wrote on the PET's screen, which is where BASIC is on this C64, so it now writes on the C64's |
| `begin.s` | It is told how much memory there is. The original tried each byte, which would have overwritten BASIC |
| `begin.s`, `c64.s` | Our opening message, and the program that is there to try |
| `c64.s` | STOP with RESTORE comes back to `READY.`, as does a `BRK` in machine code |

Commodore made its own C64 version of these parts, which is still copyrighted. We
haven't used it, or taken it apart to see how it works.

## Building it

`./scripts/build-games.sh` assembles it with the games. The tests type at it and read
the screen: `cargo test -p emu6502-roms --test basic`.
