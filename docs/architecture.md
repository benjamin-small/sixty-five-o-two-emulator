# Architecture

This project is a 6502 emulator **library** with apps built on top of it. The
web page is the app that matters most, but nothing in the library knows it
exists. Beside the 6502 there is now also a [PC](#inside-the-pc).

```
web/ui (Svelte)     crates/cli        later: Mac/Windows window
      |                 |                      |
crates/wasm             |                      |
      +-----------------+----------------------+
                        |
          crates/c64    crates/nes   one computer each, with its own chips
                 |          |        (crates/roms: the bundled ROMs and games)
                 +----+-----+
                      |
                crates/machine       Machine trait, activity and sound recording, flat-RAM machine
                      |
                crates/cpu           6502 and disassembler, knows only a Bus
```

Each layer depends only on the ones below it. The C64 and the NES know nothing of
each other. `crates/facts` stands beside them: it knows only the processor, and only
`crates/cli` and `crates/wasm` use it. `crates/lessons` does too: it knows only `crates/machine`, and only
`crates/wasm` uses it so far.

The PC shares nothing with the computers above but the apps:

```
     web/ui        crates/cli
        |              |
  crates/wasm-pc       |
        +----------+---+
                   |
               crates/pc             memory, BIOS, DOS, files, and a debugger of its own
                   |
               crates/x86            386 and disassembler, knows only a Bus
```

## Inside the C64

Each tick runs the parts in the same order: the video chip, the two timer
chips, the processor's IRQ, NMI and RDY lines, then the processor. The video
chip draws 8 pixels per tick, so a paused machine shows a half-drawn picture.

The C64 needs no ROMs of its own. An app hands them to `C64::new`: the free ones
from `crates/roms`, or files the user supplied. They are in a crate of their own
because they have a different license.

Every chip is a public field: `c64.vic`, `c64.cia1`, `c64.cia2`, `c64.port` for
the memory banking, `c64.sid` for sound, `c64.keyboard` and the two joysticks.

The sound chip runs on every cycle, whether or not anyone listens, as programs can read
what its third voice is doing. Its filter doesn't, as no program can tell. See
[Sound](#sound).

## Inside the NES

Each tick runs the sound chip, then two dots of the video chip, then the processor,
then the third dot. The video chip has a bus of its own, which the processor reaches only
through its registers. The sound chip remembers the latest writes to it in
`nes.apu.writes`, each with the instruction that made it, if one did. A C64's does in `c64.sid.writes`.

A cartridge is a part of the machine, not a file it loads. `nes.cartridge` holds
its chips and a `Board`, which decides which part of which chip answers at each
address, on both buses. `Board` is an enum with one variant for each kind, and each holds
that board's registers. To add one, add a variant, and the compiler lists the places
that need to know about it.

A `Window` says what is in view somewhere: the addresses, the chip, and which bank of it. Every
app draws and names banks from the windows, so none of them needs to know how any
board works. On the MMC5, sprites and the background can see different shapes, so there are
`picture_windows()` for sprites and `background_windows()` for the other. The latest changes are in `nes.cartridge.switches`, each with the instruction that
made it. [The guide to cartridges](cartridges.md) explains all of this from the start.

As one address can lead to several places, the `Machine` trait has `bank_at(address)`.
It is `None` where nothing switches, as everywhere on a C64. Breakpoints can name a bank, and names
and listings follow whichever is showing.

## Inside the PC

A PC has a 386, 16 MB of memory, a VGA card, a keyboard, a timer and DOS. It has no sound yet. [Programs for DOS](dos.md) says what works.

**One table** says what each opcode of the 386 is. Decoding makes an `Instruction`, which both the
processor and the disassembler use. The PC remembers the instructions it has decoded, and checks each
time that their bytes are still the same, so that a program can change its own code. Flags are worked out when
someone looks, with `cpu.flags()`.

**The 386 has protected mode**, with segments from a program's own tables, rings and pages. `cpu.segments` shows what each segment
register holds: where its segment starts, how far it goes, and who may use it. The checks are in `protected.rs` and `pages.rs`, apart from
the instructions. The PC around it can't run programs in that mode yet, so it stops at the switch.

**DOS is ours**, in Rust. A program asks for something with `INT 21h`, which goes to the address that
an entry in memory gives. That leads to a small area where a BIOS would be. When the processor gets there, the PC does what
was asked, and the program goes on. As it has an address, a program can put a routine of its
own in front of it, and many do. A request that isn't there stops the program and is named, as a wrong
answer would only show up much later. `Request` has the names, and how it went.

**The BIOS is ours too**, and works the same way. It keeps its notes at segment 40h, where programs look for
them. After a timer interrupt it calls `INT 1Ch`, where a program may have put a routine of its own.

**The video card is its registers.** `pc.video` has four planes of 64 KB and the registers that a program can set. What the
screen shows is worked out from those by `pc.picture()`, only when someone asks. So a program that sets up a mode of its own, for
more pages or lines, needs nothing special.

**Chips interrupt between instructions.** `pc.interrupts` decides which is heard first. Reads and writes go
through a `Board`, which sends each to memory, the card or a port.

**Waiting jumps ahead.** When the processor halts, or a program waits in the BIOS for a key, time goes to the next
interrupt in one step: `Event::Idle`.

**Keys come in two ways.** `press` and `release` are for real keys: the program is interrupted, and games read the
numbers themselves. `type_text` is for an app that only has characters, such as a pipe.

**Files are a copy.** `pc.drive` has the files that an app put there, and what the program did to them stays
in it. The app decides what to do with those.

**Copies are cheap.** Memory is in pages of 4 KB, which copies of a PC share until one of them writes to
it. Files are shared in the same way. So going back undoes changes to files too.

**Its debugger is its own**, in `crates/pc`, with the same words as the one below. `crates/machine` is
made for a 6502: 64K of memory, single clock cycles, and banks. Making it work for both would have
changed nearly every public type, and made it harder to read. What must be the same is what people
see, so tests run matching programs on both and compare why they pause. A PC's debugger can also stop when a program asks DOS for something.

## Sound

A machine never plays anything. It has a `Sound`, from `crates/machine`, which an app
switches on, and which then makes samples for the app to take: `nes.sound.samples`. On every
cycle the machine tells it how high each voice's wave is and how its wiring
mixes them. The app says how many samples it wants for each second of the machine's own time, so
a slower machine sounds lower.

A machine changes over a million times a second, and speakers want about 48,000 numbers. Taking
the nearest one adds notes that were never played. So each change becomes a short
smooth curve, in whole numbers, from a table that the compiler works out.

The page keeps about a twentieth of a second of sound waiting for the speakers, in a small program
that browsers run apart from the page, so that a late refresh isn't heard. The page's clock and the
sound card's never quite agree. So the page looks at how much is waiting, and asks for up to
0.5% more or fewer samples. Whenever the machine stops, the sound fades out in 5 ms.

`Sound` belongs to whoever is listening. Muting a voice changes nothing in the machine, and
going back leaves the samples alone. `Machine::voices` names the voices, and `Sound` has room for
eight, so a machine with another sound chip needs only the chip.

The C64's chip mixes its own voices, and can send some of them through a filter that takes away
high or low notes. What comes out depends on which voices are muted. So the filter's memory
is in `Sound` too, as `chip_filter`, or muting a voice would change the machine. Real filters differ from one
C64 to the next. Ours follows `sid::FILTER_EDGES`, a short table that is easy to change.

To draw waves, `Machine::levels_ahead` lets a copy of the sound chip play on for a while and says how
high each wave would be. So a wave can be drawn while the machine is paused, with sound off, and
without changing anything. On the NES, `nes.apu.note(voice)` says what a voice plays, or why it is
silent. The panel, the console and `emu6502 debug` all get their answers from it.

## The debugger

`Debugger`, in `crates/machine`, runs any machine for you and pauses for a
reason: at an instruction, when a byte is read, written or changed, or once a
step is finished. The page, its console and `emu6502 debug` all use it, so they
all pause by the same rules. The machine itself knows nothing about it.

It keeps a list of the calls and interrupts that haven't returned yet. The stack
can't provide that, as it holds bytes with no note of who put them there. It is
how a step over a routine knows when that routine is done, even in BASIC, which
leaves things on the stack for its caller. Run the machine in some other way,
and the debugger doesn't hear of the calls made meanwhile.

It also keeps a map of which bytes are code. Nothing in memory says so: a table
of numbers read as instructions looks like odd code. The map starts from places
known to be code, such as where interrupts go and whatever has already run, and
follows every jump, call and branch from there. The rest is data. For our own
programs, the assembler says which names are code and which are data, and tests
compare the map with the assembler's own answers.

The same map says what uses an address: `CodeMap::uses` lists the instructions that name
it, and whether each calls, jumps, reads or writes. It goes by what an instruction says, so
one that adds X counts for the address before that, and one that goes through a pointer
isn't there. A breakpoint finds those.

It also says how a routine branches. `CodeMap::blocks` divides one into instructions that
always run one after the other, with where the processor can go after each and why. A
routine starts at a name, wherever something calls, or where there is code that nothing
leads to, and going to another one is told apart from staying in this one. Tests run all six of our programs and hold every step the
processor takes against these blocks. How to draw them is up to an app.

`Notes`, beside the debugger, holds names that people give to addresses and comments on them, and reads and
writes them as text. It knows nothing of the map. An app passes on the names that are code as `CodeMap::known_places`: they are
code for certain, but unlike those in `known`, no routine has to start there, so naming a line in the middle of one doesn't cut it in
two. The web page keeps that same text in the browser, under a number worked out from the bytes of the file that it is about.

`crates/roms` also has the source of our programs, and which line made which bytes. The build
script gets that from the assembler, and tests check that every instruction has a line. The
page fetches the same files by itself when someone looks, so they aren't in the WebAssembly.

To say what the next instruction will do, `look_ahead` copies the machine and runs the
copy to the end of that instruction. So what it says can't differ from what then happens,
even when a chip interrupts or holds the processor up. Apps put it in words themselves.

To go back, `History` keeps copies of the machine as it runs: one for each second,
and one after each key or change from outside. The same start always gives the
same result, so running the last copy from before a moment gets to exactly that
moment. An app says when it has changed the machine, as that wouldn't happen
again by itself. Copies leave out the activity counts, which are most of a
machine's size, and collect no sound. The oldest go once there are 120, or however many an app allows.

## The explanations

`crates/facts` has what there is to say about each instruction, flag and register, each region of
memory, each register of both computers' chips and each cartridge's board, in Markdown files with one entry for each thing. The page, its console and `emu6502 explain` all read the
same entries. [Writing an explanation](explanations.md) shows what one looks like.

Bytes, cycles and flags aren't in them. `measure` runs the instruction on a small machine of
its own, with different values, and sees what it takes. So an explanation can't disagree with
the emulator, and the emulator is tested against a real chip.

The crate depends only on the processor and knows no computer. An entry says where it is by the name of a
region, which every machine already has, and `Facts::at` finds it from such a name and an address. The app says
which region answers now, so memory that a program has switched away is never explained by mistake.
Tests in the crate go through both computers and every board, and fail if something in them has no entry.
`Board::register_at` says what a cartridge's board was last told, for showing beside its entry.
`Machine::register_at` does so for the chips of both computers, and also what reading gives. Those can be different
things: reading D012 on a C64 gives the line being drawn, and storing there sets the one to interrupt at. Some of an
NES's registers have nothing to read, and the chip doesn't keep the byte either. `Nes::last_stores` has the last one
for each. And where a chip answers with only some bits, `Register::bits` takes the others from what was stored, not
from what happens to be on the wires.

The command line carries the text with it. The WebAssembly doesn't: the page fetches it as files of
their own once it has started, and hands it to `Facts`. An app can add entries of its own the
same way.

## The lessons

`crates/lessons` has our lessons, in Markdown files that read well by themselves. [Writing a lesson](lessons.md) shows
what one looks like. The crate reads them and judges steps. It knows nothing of the C64, the NES or our games.

An `Attempt` is someone's try at one step. An app has it look at the machine as the step begins, and after everything
the app runs or changes. It says whether all of the step's checks are true. They are about the machine and not about clicks, so a new layout can't break a lesson,
and the console counts as much as a button.

Two things only the app knows: whether the machine is running and how fast, and where a name in the program is. It passes
those in. To tell a person's change from the program's, `Attempt` compares memory and the clock. If a byte is different and
no time has passed, someone outside did that.

To get ready for a step, the app starts the program again and does the steps before it. As the same start always gives the
same result, there is nothing to save, and it works after a game is built again.

## The web page

`crates/wasm` turns the C64 and the NES into JavaScript classes. Most methods are the same in
both, from one macro. It copies each chip's state
out as a plain object and puts changes back. If the library gains a field that
JavaScript can't see, the build fails.

`crates/wasm-pc` does the same for the PC. It is a file of its own, which the page fetches only once someone
picks a DOS program, so that everyone else waits no longer than before. What both need to turn
Rust into JavaScript is in `crates/js`.

The page in `web/ui` uses only those classes. One object, `Machine` in
`src/lib/machine.svelte.ts`, owns the running C64 or NES, and another, `PcMachine` in `src/lib/pc.svelte.ts`,
a PC. What any computer needs is in `Runner`, which both build on. On each screen refresh it
works out how many cycles are due from the time that has passed, runs them, and
tells the panels to redraw. `Desk` in `src/lib/desk.svelte.ts` says which one is on. While a PC is, the
C64 or NES waits with its memory as it was. Panels read from it and keep no machine state of
their own, so a new panel or view can't get out of step.

A PC and the others differ in what an address looks like, which registers there are, and where code can be
found. So each machine has `panels`, with an answer to each question that a panel asks: `src/lib/panels.ts` says what
those are, `panels-6502.ts` answers for the C64 and NES, and `panels-pc.ts` for a PC. That is why the same component shows
either. Nothing in a PC's memory says where an instruction starts, so its code is a window around one place,
from `codeAround`, which gets better as more of the program runs.

What differs between the C64 and the NES is described once, in `src/lib/computers.ts`. A panel that
only one of them has, such as Cartridge, is marked in `src/lib/views.ts`, and the other's views
leave it out.

The page has three views: Play, Split and Inside. Each is only a description, in
`src/lib/views.ts`, of rows and columns and which panels go in them. Split and Inside are
one window: how large a pane is depends only on the window, never on what it shows, so
nothing moves when the machine pauses. Where there isn't room, `stacked` puts the
same panels in one column. `Page` in `src/lib/page.svelte.ts`
holds what someone has chosen to look at, and keeps the address in step, so
that `#view=inside&program=pellet-eater` opens there. Changing the view never
touches the machine.

In Split and Inside, people can resize, fold and move the panes. What they make is a tree
of the same kind as the view's own. `src/lib/arrange.ts` turns one tree into another, and knows nothing about
the browser. A tree always holds every panel once, those of the other computer too, so nothing gets
lost and `page.show` can bring any panel to the front, wherever it is. `src/lib/arrangements.ts` keeps
the trees in the browser.

Anything on the page that can be explained has a `data-explain` attribute that says what it is
about, such as `flag/z`. One component, `Explain.svelte`, listens for the whole page and shows the
card. So a pane can move, fold or build its lines anew, and nothing has to be set up again.

A lesson has a pane that is there only while one is open. `Tutor` in `src/lib/tutor.svelte.ts` knows the lesson and the step.
`Machine` tells it after everything that happens, with `onHappening`. What a lesson can point to is listed once, in
`src/lib/things.ts`. `Mark.svelte` draws a frame around it, over the page and not in it, so nothing makes room or cuts it off.

Things that move, such as the memory map, redraw on every
refresh. Panels meant for reading change at most four times a second at full
speed, and at once when paused.

The console is a drawer under any view. Its commands, in `src/lib/console.ts`,
are plain functions that use `Machine` as the panels do and return tables.

A step over or out of a routine can take long, or never finish. `Machine` runs a
little of it at once, which is enough for most. The rest runs as the page
refreshes, so that the page never freezes and Pause always works.

## Rules

**Open to apps.** Everything inside is readable and changeable between clock
cycles: registers, flags, memory, the instruction in progress, bus and
interrupt lines, and each chip's registers and counters. If a debugger might
want it, it is public and documented. Our own apps get no private access.

**The library never reaches out.** The library crates don't open files, read
the clock, start threads or call the browser. Apps do that and pass the data
in. The crates are `no_std`, so the compiler enforces this. It limits what the
library can do on its own, not what apps can see or touch.

**Usability over speed.** Prefer plain structs and clear names to clever
optimization. The one speed requirement is comfortably holding real time in
the browser.

**Deterministic.** The same start state, inputs and edits always give the same
result.

**One tick is one clock cycle**, on the C64, the NES and the flat machine. On a PC, one tick is one
instruction, or one round of one that repeats. A 386 works on several at once, so its exact timing can't
be told apart that way, and hardly any program depends on it. Its clock follows from the ticks and
`ticks_per_second`, which an app can change.

**Looking is safe, changing is deliberate.** `peek` and `poke` reach memory
directly, without the side effects real reads and writes have on some chips.
`bus_read` and `bus_write` are there when an app wants those side effects.

**One opcode table.** Each processor and its disassembler read the same table, so
they cannot disagree.

**Apps get equal access.** The WebAssembly and command line layers pass the
whole interface through. JavaScript and scripts can do what Rust code can.
