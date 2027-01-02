# Design

## Context

Microsoft's source, at commit `7460af2c03ae19c0e60ff327489229d2005b9357`, is one
file of 6,954 lines for an assembler that ran on the
DEC PDP-10. Switches in it choose between six machines. One is Commodore's PET,
whose system calls the C64 kept, mostly at the same addresses.

A throwaway converter and assembler, written for this proposal, built the PET
version with C64 addresses and ran it on our emulator with the bundled system
ROMs. The findings below come from that. It has not been run in VICE.

| Measured | |
|---|---|
| Size, with full error messages and the fixes below | 8,856 bytes |
| Free for programs, starting at `$0801` | 30,044 bytes |
| `FOR I=1 TO 1000:NEXT` | 62 sixtieths of a second |
| 3,000 rounds of building up a string | finished, with its memory reclaimed |

## Goals / Non-Goals

**Goals:**

- Someone who knows C64 BASIC can type what they know and it works, within the
  limits the proposal lists.
- The source can be read, and its names show in the Code panel and the console.
- What we changed is easy to tell from what Microsoft wrote.

**Non-Goals:**

- Matching Commodore's BASIC in every detail. Ours keeps the older version's
  habits, such as a space before line numbers in `LIST`, and ending a program
  when someone answers `INPUT` with an empty line.
- Building BASIC for the PET or the other machines.

## Decisions

**Load it as a program, just below `$A000`.** The system software only works with
its own BASIC in the ROM at `$A000`, so ours can't take its place. At the top of
ordinary memory, it leaves `$0801` upward for programs, as on a real C64, so
addresses in old books still hold. Putting BASIC at the bottom instead would move
every program. Splitting off 4K to `$C000` would free more room, but that is where
people traditionally put machine code of their own.

**Keep the C64's familiar addresses.** Starting its variables at `$06` puts them
where C64 programs expect them from `$14` up, such as the start of the program at
`$2B`, and ends them at `$8F`, just before the system software's own. The words of
the language also have the same codes in memory as on a C64, so a later change
could open BASIC programs from files.

**Rewrite the source once, by script, then edit it by hand.** The script turns
PDP-10 syntax into `ca65`'s and drops the parts for other machines. The result is
committed and becomes the source. Two other ways were considered:

- *Keep Microsoft's file and convert it on every build.* It stays pristine, but
  readers would face octal numbers and `LDAI`, and we would maintain an assembler.
- *Use an existing port.* The popular one, `mist64/msbasic`, has no license, so we
  don't use or copy from it.

To check the rewrite, the original and the converted source are each built with the
same settings, before any fixes, and must match byte for byte. This was done once:
both gave the same 8,769 bytes, set up as for the PET but loaded at `$7D9D` and with
long error messages. Their SHA-256 is
`b3a765269d74ca0459195585549abe3dfb28df0d285cd184e5da4cdd53c382af`. The commit that
adds `roms/basic` holds that version, so the ones after it show only our changes. From
then on, CI checks the built file against our source as
it does for the games.

**Mark every change.** Our changes and additions carry a comment starting `C64:`,
and `roms/basic/README.md` lists them. Commodore's own versions of the missing parts
are still copyrighted, so ours are written from the documented system calls, without
consulting Commodore's code or disassemblies of it.

**What has to change from the PET:**

| Part | Why |
|---|---|
| Clock, cursor and status addresses; the timer behind `RND(0)` | They moved |
| STOP key | The PET's system call jumped into BASIC; the C64's only answers yes or no |
| `SYS` | It was in the PET's system software. Ours uses 780 to 783 for the registers, as C64 programs expect |
| `LOAD`, `SAVE`, `VERIFY`, `OPEN`, `CLOSE` | The same, and we have no drives. They keep their place in the language but report that they aren't available |
| Finding the end of memory | The PET version writes to memory until it stops answering, which would overwrite BASIC itself |
| STOP and RESTORE together, and `BRK` | The system software would switch to its own unfinished BASIC. Ours takes both over and returns to `READY.` with the program intact |
| `VAL` | A number too big left a zero in memory after its text. That cut off a line of the program, or changed BASIC's first byte |
| `WAIT` | STOP didn't get out of it, and a phone has no RESTORE |
| `WAIT 6502,1` | See below |

**Keep the hidden joke, but move it.** `WAIT 6502,1` writes `MICROSOFT!` at the top
of the PET's screen, at `$8000`. Here that address is in the middle of BASIC, which
would be destroyed. Pointed at `$0400`, it lands on the C64's screen.

**Spell errors out.** The source can say `?SN ERROR` or `?SYNTAX ERROR`. The long
form costs a few hundred bytes and is much kinder to learners.

**Open with something to run.** An empty prompt gives a newcomer nothing to do. BASIC
copies a two-line program into memory as it starts, and its opening message says to
type `RUN`, how to stop, and that `NEW` clears it. The program draws an endless maze,
after a well-known C64 one-liner, so the processor panels have something to show.

**Name it plainly.** The picker calls it BASIC and says it is adapted from Microsoft's
1978 source. The license covers the code, not the name, so nothing may suggest that
Microsoft made or endorses this version. The opening message keeps Microsoft's
copyright line and says the version is adapted.

**Programs say which controls they want.** `Program` gets a public `controls` field,
joystick or keyboard. Every app needs this, not only the page. People can still
switch, as now.

**Typing on a phone uses the phone's own keyboard.** When keys act as the C64
keyboard, the touch controls become a button that brings up the phone's keyboard,
beside Run/Stop and the cursor keys, which phones lack. The characters join the same
queue as typed keys, which sends them on one at a time. Drawing a C64 keyboard on
screen would be more authentic, but its keys would be tiny.

**Keep the C64 prompt in the picker.** People who load their own ROMs use it. It moves
below BASIC, and its description points there.

## Risks / Trade-offs

- **Phone keyboards** differ in how they report typing, with suggestions and
  corrections. Tests in simulated phones won't settle it → turn corrections off, read
  the text that arrives rather than key names, and ask someone to try a real phone.
- **A long source to review** → the byte-for-byte check covers the conversion, so
  reviewers can concentrate on the changes marked `C64:`.
- **People will lose programs**, as nothing is saved → the guide and the message from
  `SAVE` say so. Keeping programs in the browser is the most useful next step.
- **System calls with small differences** from Commodore's may show up in unusual
  programs → list any that are found in `docs/basic.md`.
- **Old bugs** in the 1978 code come along → fix those that crash, leave the rest, and
  list them.
