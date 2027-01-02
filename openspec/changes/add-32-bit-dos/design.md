# Design

## Context

Parts 1 and 2 left room for this. A `Segment` already has a base and a limit, which real mode works out from the selector. The processor already has the
registers for the tables, and CR0 to CR3. It stops when a program sets CR0's lowest bit.

An extender is a program in real mode that sets up those tables, switches, loads the 32-bit game above 1 MB, and jumps to it. The game asks
DOS for things with `INT 21h` as ever. The extender catches that, switches back to real mode, asks DOS there, and returns to the game.
The same happens for the timer and the keyboard. So **our DOS and BIOS never see protected mode**, and keep working as they are.

## What was tried first

A throwaway copy of `crates/x86` and `crates/pc` got protected mode, rings, gates, error codes and pages: about 600 lines.

**It runs 32-bit code right.** Part 1's game-like load (drawing tiles and sprites, moving 400 units, finding paths, unpacking) was
compiled again as 32-bit code. It gives the same answer as the 16-bit version, with and without pages, and in ring 3.

**It is fast enough.** Millions of instructions a second, with a breakpoint set and copies kept for going back, on an M5 Max:

| | 16-bit, as it is now | 16-bit, in the copy | 32-bit | with pages | with pages, ring 3 |
|---|---|---|---|---|---|
| Chromium | 58 | 51 | 53 | 49 | 49 |
| Firefox | 44 | 42 | 44 | 41 | 41 |
| Safari's engine | 36 | 33 | 34 to 35 | 30 | 30 |
| Native | 82 | 76 | 78 | 73 | 72 |

The PC runs 20 million a second by default, so the slowest case has a third of its time left. Everything gets 5 to 12% slower, 16-bit programs too, as
each access now asks whether the segment allows it. Nothing was tuned.

**The processor that was then built is as fast.** The same measurement on 2027-01-02. The PC's own part is still the copy's, as the real one stops at the switch:

| | 16-bit, before | 16-bit, in the real PC | 32-bit | with pages | with pages, ring 3 |
|---|---|---|---|---|---|
| Chromium | 57 | 51 | 54 | 49 | 49 |
| Firefox | 43 | 42 | 43 | 38 | 38 |
| Safari's engine | 36 | 33 | 34 | 32 | 32 |
| Native | 79 | 77 | 79 | 73 | 74 |

The one attempt at getting 16-bit speed back was to keep the code for pages out of the instructions that don't need it. It got back the native speed and made the web
file 130 KB smaller, but browsers stayed the same.

**An extender works.** A small one of our own, 1,460 bytes, enters protected mode, writes above 1 MB, takes the timer's interrupt there and passes it
on to the BIOS, prints through DOS, repairs a page fault, moves to ring 3, and is caught using a forbidden instruction. It changed
mode 18 times. **DOSBox prints the same, line for line.**

**Real mode is unharmed.** Every case of the recordings from a real 386 still passes.

**16 MB is cheap.** A copy for going back takes 33 µs instead of 21, four times a second.

## What real programs did

On 2027-01-02 two real extenders ran in the same copy. Five small changes to the PC were enough. None was to the processor.

***DOOM* 1.9, the free first episode, plays.** DOS/4GW Professional 1.95, which is inside `DOOM.EXE`, loads it. It shows its title and plays its demo, and with keys
someone can start a game and walk around. It ran for 40 seconds of the PC's time without a stop or a fault. It looks right, and its pictures haven't been compared with DOSBox's.

**DOS/32A 9.1.2 works too.** Three of its own tools print the same as in DOSBox and end with the same codes, except for a warning that there is no mouse. *DOOM* also runs with it in place of DOS/4GW.

**It is fast enough with everything on.** This is *DOOM*'s demo at 20 million instructions a second, with a breakpoint, copies for going back, and 70 pictures a second. There are 14.3 ms for each:

| | Average for a picture | The slowest of 100 |
|---|---|---|
| Chromium | 6.6 ms | 7.9 ms |
| Firefox | 8.4 ms | 12 ms |
| Safari's engine | 9.9 ms | 11 ms |

While it starts, a few pictures take longer than they have, up to 32 ms.

**Going back is exact.** After 20 seconds of *DOOM*, going back 1, 1,000, a million and 30 million steps took under 0.1 seconds each, and running forward gave the same PC again.

### What had to change in the PC

| What they do | What ours did | What it needs to do |
|---|---|---|
| DOS/4GW looks for two interrupts with the same address, to find one that is free | Each has its own, so the search never ended. **Today's version runs *DOOM* forever without a word** | Interrupts that nothing uses share one address, as on a real PC |
| DOS/32A makes DOS request FFh, which asks whether another extender is there | Stopped | Answer as DOS does: nobody |
| Both ask with `INT 67h`, DEh, whether VCPI is there | Stopped | Say no |
| Both ask how much memory is above 1 MB, with `INT 15h`, 88h | Said none | Say how much |
| Both switch address line 20 on | Ignored it | Switch it |

`DOOM.EXE` also has its 32-bit part behind two others, where `is_32_bit` doesn't look. So the page wouldn't know it as a 32-bit program.

### What they didn't use

Neither used pages, another ring than 0, a switch of tasks, virtual 8086 mode, DPMI from outside, XMS, or the BIOS's copy above 1 MB. *DOOM* does look for a mouse, and tries the clock that
runs on a battery (ports 70h and 71h). It goes on without them.

**What that doesn't show.** *Warcraft II* has another version of DOS/4GW, by what people report 1.97, and that one wasn't tried. Panels weren't part of the speed test, nor was a phone.

## Goals / Non-Goals

**Goals:** programs that bring DOS/4GW, or run with DOS/32A, as they are. One debugger for both modes.

**Non-Goals:** other operating systems. Every check that a 386 makes, where no DOS program depends on it. Exact timing.

## Decisions

### Run the extender that the game brings

*Considered: our own in Rust.* DOS extenders look for a helper called DPMI first, and we could be that helper, as we are DOS. The processor would need less, and every request
would have a name. But DPMI has about 50 functions, with rules about stacks, callbacks and a pretended interrupt flag. An extender still sets up tables of its own beside it, so
protected mode would be needed anyway. And someone who wants to see how DOS games worked would find our code where DOS/4GW's should be.

Running the real one needs only what a 386 does, which Intel wrote down. It also works for extenders that we have never heard of. If one turns out to
insist on DPMI, that can still be added beside this.

### What the processor gets

- **Selectors.** In protected mode, a number put in a segment register picks an entry from a table in memory: the GDT or LDT. The entry gives base, limit
  and rights, which stay in `cpu.segments` until the next load, as on the chip. So an app that looks there sees what the processor uses.
- **Rings.** A far call, return or interrupt can change the ring, and takes the inner ring's stack from the task's entry (TSS).
- **Gates** for interrupts and calls, of 16 and 32 bits.
- **Errors with codes**, and three new ones: 10 for a bad task, 11 for a segment that isn't there, and 14 for a page that isn't there.
  `Fault` becomes an enum that carries the code, with `number()` and `code()`.
- **Pages.** CR3 leads to two levels of tables. *DOOM* didn't need them. DOS/4GW's manual describes a linear space in pages for other set-ups, and every later system uses them, so they stay in.
  The processor remembers 256 translations, which is public too, and forgets them when CR3 changes, as the real one does.
- **Ports and the interrupt flag** are refused to rings that may not use them.
- **The size of code and stack** comes from the segment. Before, a prefix was the only way to 32 bits.

Two things stop the program and are named: switching tasks, and virtual 8086 mode. `Stop::ProtectedMode` is replaced by `Stop::Task` and `Stop::Virtual`.

### An address knows its base

`segment * 16 + offset` is wrong in protected mode, and the table that says what is right can change later. So `Address` keeps what was true when it was noted:

```rust
pub struct Address {
    pub segment: u16, // or a selector
    pub offset: u32,
    pub base: u32,    // where the segment began
    pub is_wide: bool, // whether it was a 32-bit segment
}
```

`linear()` is `base + offset`, always. `Address::real(segment, offset)` makes one as before. A call that was made in real mode still shows its right place
once the program is in protected mode. `is_wide` came while building it: it says how code there is decoded, how many digits an offset has, and
where it starts over.

Offsets are shown with four digits, and with eight where the segment is 32-bit: `0742:0100` and `0170:00401A2C`.

### Linear addresses for people, physical ones for chips

With pages, the address that a program uses can lead to another place in memory. `pc.peek`, breakpoints and every panel use what the **program** uses, as
`pc.memory` still has the other. `pc.physical(address)` tells where one leads, or nothing if its page isn't there. Without pages both are the same, so nothing changes for 16-bit programs.

A breakpoint on memory follows the linear address, even if the program moves the page.

### Memory above 1 MB

16 MB: *Warcraft II* asks for at least 8, and DOS takes part of it. *DOOM* took 8 MB for itself. `INT 15h`, 88h, says how much there is. Having the BIOS copy to and from there (87h) is left out, as neither extender asked for it. Address line 20 is switched at ports 92h and 60h/64h, the two ways that PCs have.

### Who asked for it

Every DOS request now comes from the extender's own code in real mode, which says nothing about the game. The record of calls knows better: it has the game's `INT 21h`, which hasn't returned yet.
`Asked` gets `for_program` for that address, and lists show it.

### Where the game begins

A 32-bit `.EXE` says in its header where it starts. The extender loads that somewhere, runs a while, and jumps there. Otherwise someone who opens a game in the debugger would begin in DOS/4GW.

With both extenders, the first 32-bit instruction that ran was that start: in *DOOM*, it is a jump over the text `WATCOM C/C++32 Run-Time`, as in the file. So the debugger pauses at the first jump to a 32-bit
segment, and compares the bytes with the file's where it can. Places that the extender adjusted don't count, and in a packed program there is nothing to compare. If the bytes differ, it says that it isn't sure.

### Checking it against something else

The recordings from a real 386 that we use have **only real mode**. Their author plans protected mode, without a date. So there are three other checks:

1. **Intel's 386 manual**, for a table of tests: each rule, a program that breaks it, and the error with its code.
2. **DOSBox**, for programs of our own that print what happened, as with parts 1 and 2. It may be less strict than a chip, so where it differs from the
   manual, the manual wins and the test says so.
3. **test386.asm**, a test program for protected mode. It is GPL, so CI downloads and builds it, and it is never committed. Its authors say that it is incomplete.

**What came of it, on 2027-01-02.** test386.asm found one mistake: `ENTER` has to fail if the room that it makes ends on a page that
can't be written. All else passed the first time. The prototype's runs of *DOOM*, with both extenders, were repeated on the new processor: 15 seconds each, with the same
steps, the same changes of mode and the same pictures.

None of these is a real chip. `docs/testing.md` will say that plainly.

### What building the PC added

- **An address knows whether its segment is 32-bit.** The same bytes are other instructions then, so an address alone has to be enough to list code.
- **Translating can be looked at.** `Cpu::physical`, `Cpu::descriptor` and `Cpu::gate` answer without marking anything as used. `Bus::uses` tells an app which
  addresses a program uses before pages change them, which watching a byte needs. What the processor reads to find a page has no such address, and says so.
- **An interrupt in 32-bit code isn't over because the stack is back where it was.** DOS/4GW takes the return address off the program's stack, keeps it and puts
  it back at the end. Going by the stack alone, a request looked finished three instructions in, and nobody could say who asked. So such a call is over when its own code runs again.
- ***DOOM*'s title is compared with its own data**, dot for dot. That is better than DOSBox's picture, as nothing that could share our mistakes draws it.

### Crossing

Protected mode is hard to picture, and a game's extender is a bad first look at it. *Crossing* does it in about 200 lines: it makes a table with a few
entries, switches, writes above 1 MB, lets the timer tick, asks DOS for something, and comes back. It prints each step, and the page's guide stops at them.

Microsoft's assembler from 1988 that we build with doesn't know the 386's instructions. So Crossing is assembled with Clang, which GitHub's Linux machines should have already. The built file is committed, as for the others.

## What has to be downloaded

Nothing here goes into the repository. Sizes were looked up on 2027-01-01.

| What | Why | From | Size | License |
|---|---|---|---|---|
| *DOOM* 1.9, free first episode | A real 32-bit game with a real extender | gamers.org, an id Software archive | 2.5 MB | No license text. Its installer says `PLEASE DISTRIBUTE!!!`, and its title that it is free of charge |
| DOS/32A 9.1.2 | A second extender, made to replace DOS/4GW | FreeDOS's package archive | 0.4 MB | Open, much like Apache 1.1 |
| test386.asm | Tests for protected mode | GitHub | 0.5 MB | GPL 3 |
| NASM | Builds test386.asm, in a container | Debian | 0.4 MB | BSD |

All four were approved and downloaded on 2027-01-02. CI fetches the same files, by these SHA-256 sums:

- `doom19s.zip`: `cacf0142b31ca1af00796b4a0339e07992ac5f21bc3f81e7532fe1b5e1b486e6`
- `dos32a.zip`: `f9094975c61d03a5c3fffc778f49f46995d4a9ade0ec0c9b2e9750f987198f86`
- `test386.asm` at commit `cfd052d1e64d5375dea5a681c1eadeed64ceda2c`: `7e6658d5f3013a9b481fa12f7d497ec5db45e8015beabab41b6f7e46613e85aa`

NASM comes from whatever Debian has when the container starts.

## Risks / Trade-offs

- **Another version of DOS/4GW needs more.** 1.95 works, and *Warcraft II* may have 1.97. → Someone with the game can try it early. If it can't be made to work, DOS/32A can take its place in many
  games, *Warcraft II* among them by what players report. It did in *DOOM*.
- **The checks are weaker than for real mode.** A mistake could hide until a game trips over it. → Three sources instead of one, and each stop names the instruction and the error.
- **16-bit programs get up to 12% slower in the copy.** → The slowest browser still runs them at one and a half times the PC's speed. One attempt got it back natively, and not in browsers.
- **The change to `Address` touches much code.** → It comes first in pull request 2, by itself, with every existing test passing.
- **A game needs a mouse or sound after all.** → It stops or goes on without, and what it asked for is the list for part 4.

## Open Questions

None that hold up the start.
