# Design

## Context

The page explains some things today, in at least ten places:

| Where | What it says | Where else it is said |
|---|---|---|
| `Flags.svelte` | A line for each flag | `flags.rs`, in other words |
| `RegisterList.svelte` | A line for each register | The guide to debugging |
| `cartridge.ts` | What each board and arrangement of screens does | A table in `docs/cartridges.md`, which says more |
| `chips.ts`, `sid.ts`, `apu.ts` | Chip registers, waves, reasons for silence | `sid.rs` |
| `computers.ts` | Why the processor waits | The guide to sprites |
| `strip.ts` | Kinds of memory | The region names in `crates/c64` and `crates/nes` |
| `views.ts`, `shortcuts.ts` | What tabs and keys are for | `docs/debugging.md` |
| 43 `title` attributes | Mostly what a click does | |
| `ahead.ts` | What the next instruction will do | Nowhere. It is worked out |

Reading them side by side turned up mistakes:

- **D** says that sums work in decimal digits. On an NES they don't, as its processor can't do that.
- **C** doesn't mention comparing, which is what most programs use it for.
- The page leaves out that AxROM picks the screen and that MMC1 arranges them. The guide has both.
- The tab says "Memory", and the pane in it is called "Bytes".
- 4020 to 5FFF on an NES is "Nothing" on the page. The guide says that it belongs to the cartridge.
- "Sound and controllers" also covers 4014, which copies sprites.
- "Screen memory" is always 0400 to 07FF, even after a program has moved the screen.

## Goals / Non-Goals

**Goals**

- Whatever has a name on the page can say what it is, and what it is doing now.
- Each fact is written once, and anyone's app can use it.
- Someone new understands the first sentence. Someone who knows finds nothing wrong in the rest.
- Someone who knows it all is never held up.

**Non-goals**

- Replacing the guides, which explain how things work together, or lessons, which have you do things.
- Being a complete reference for either computer.

## Decisions

### The text is in a crate of its own, and the page fetches it separately

`crates/facts` has the text, in Markdown files, one for each subject: `instructions.md`, `flags.md`,
`c64-video.md` and so on. It also has the code to read one, find an entry, and measure an instruction. It
is `no_std`, and depends only on our `cpu` and `machine` crates. Everything in it is public.

Someone who uses the library asks by whatever they have:

| They have | They get |
|---|---|
| A name, such as `lda`, `flag/z` or `D011` | That entry |
| An instruction's bytes | The entries for the instruction and for how it names its operand |
| An address and a computer | The chip register there, or else the region |
| Some words | Every entry with those words, names first |

Which regions and registers there are, a computer says already. The crate only looks up what they are
called, so it knows no computer. Tests in it use both.

The text is a constant in the crate. A Rust app that uses it gets the text, and the linker leaves it out of
one that doesn't. The WebAssembly has only the reader, and JavaScript hands it the text. The page's build
takes the files from the crate, as it does with the games' source, and fetches them once it has
started.

The WebAssembly file is 797 KB today, or 330 KB compressed. The fifteen entries are 11.5 KB, or 4.6 KB
compressed. At that rate all of them are about 260 KB, or 100 KB compressed. Inside the WebAssembly,
that would be 30% more to download before the first picture.

*Turned down:*

- **Beside each chip.** It is tempting, as a new register would sit next to its text. But everyone who
  uses the C64 would carry text for people. `LDA` and the stack belong to both computers, and links would
  go from crate to crate. A test that fails for a register without text does the same job.
- **In `web/ui`.** Then Rust and the command line can't have it, which the architecture forbids.
- **JSON or a Rust table.** Nobody enjoys writing paragraphs in either, and nobody can read them on
  GitHub. Lessons are Markdown with small blocks too, so there is one way to write both.

### An entry

[The sample](sample.md) has fifteen. This is one of them, whole:

````markdown
## Z: the zero flag

```fact
id: flag/z
see: beq, flag/c, lda
check: with a = 05: CMP #$05 gives z = 1
check: with a = 05: CMP #$04 gives z = 0
check: with x = 01: DEX gives x = 00, z = 1
check: with a = 00, z = 0: STA $0200 gives z = 0
```

Answers one question about the last result: was it zero? 1 is yes, and 0 is no.

It reads backwards at first, as a result of 0 makes Z 1. Think of it as an answer, not as a copy.

Loading, counting, adding and comparing all give a new answer. Storing doesn't. Comparing is
subtracting and throwing the result away, so two bytes that are the same leave Z at 1.

`BEQ` jumps if it is 1, and `BNE` if it is 0.
````

- **The heading** is its name, and what that is short for.
- **The first paragraph** has to be enough by itself. It shows when you point.
- **The rest** is a few short paragraphs, for whoever asks.
- **A table of bits,** for a chip's register.
- **`see`** has other entries, and **`guide`** a part of a guide. A lesson can be named there too, once
  there are lessons.
- **`check`** and **`quicker`** are for the tests.

**The text is about how things always are.** It has no gaps to fill in, so it can be printed anywhere. What
is so right now is worked out from the machine and shown apart from it, under "Right now". For an
instruction those are the words that the page already has under the code. For any other than the
next one they say "if it ran now", as by then A and X can be different.

### Bytes, cycles and flags are measured

The opcode table knows how many bytes an instruction has, but not its cycles or flags. Writing those
down would be a second truth beside the emulator. So `measure` runs the instruction on a small machine
of its own, with different values, and sees what it took and which flags moved:

> 3 bytes. 4 cycles, or 5 into the next page. Can change N and Z.

The sample does this for all 256 opcodes. The processor itself is tested
cycle by cycle against a public set of 2,560,000 cases, so what is measured here is right if those pass.

### What shows, and when

One component listens for the whole page. An element only says what it is about, with `data-explain`. So a
pane can move, fold, or build its lines anew, and nothing has to be set up again.

| | |
|---|---|
| **Shows** | after half a second of rest. While one is showing, the next takes 0.2 s |
| **Goes** | 0.3 s after the pointer leaves, so there is time to move into the card. Never by itself |
| **Where** | beside a line in a list, and below anything else, or wherever there is room. It never covers what it is about, or leaves the window |
| **Pinning** | **More** or `?` opens the whole entry. It stays where it is, and stays up to date while you step. Pointing at something else still works, so two can be compared |
| **Links** | open in the same card, with **Back** |
| **Escape** | closes the card, and does nothing else. A second Escape does what it does today |
| **A click** | on the thing does what it always did, and hides the card |
| **While running** | the text shows, but no values, as nobody could read them |

It is drawn above everything, in the browser's top layer, so no pane cuts it off.

**By keyboard.** A button that gets focus from Tab shows its card after the same half second. In a list, such
as the code or the bytes, the arrow keys would show one after another, so there only `?` does. `?`
moves focus into the card, and Escape gives it back. A game that has focus gets the `?` itself, and so does a
box that someone types in.

**By touch.** Holding a finger for half a second opens the whole entry, across the bottom of a narrow window, or
across the top if the thing is low down. A tap does what it did. **Explain**, a button beside the
others, makes the next tap explain and not act.

**For screen readers.** What has focus is described by the card's first paragraph. A pinned card is a dialog
with a name, which doesn't stop anyone from using the rest of the page.

**For everyone else.** It has the page's own text size, grows with it, and scrolls if it is too tall. It
doesn't move or fade. With high contrast colors it keeps its border. This covers what [WCAG
1.4.13](https://www.w3.org/WAI/WCAG22/Understanding/content-on-hover-or-focus.html) asks: it can be
dismissed, pointed at, and stays. `?` works only with something focused, which is what [WCAG
2.1.4](https://www.w3.org/WAI/WCAG22/Understanding/character-key-shortcuts.html) asks of a key by itself.

**For experts.** Half a second is longer than a pointer passing by. A box in **Keys** turns pointing off for
good, and `?` remains.

**With `title`.** What has an explanation loses its `title`, or both would show. If that said what a
click does, the card says it at the bottom. Buttons such as **Pause** keep theirs until the last pull request.

*Turned down:* **a pane of its own** that always explains what you point at. It never covers anything, but it
needs room in a window that has none, and your eyes have to go there and back. With panes that
move, it could come later, from the same facts.

### Looking things up

- **On the page,** a tab beside Memory with a box to search in, and every entry by subject.
- **`emu6502 explain LDA`** prints the entry as text. It takes several words, an address with
  `--machine c64`, and `--json`:

  ```text
  $ emu6502 explain beq
  BEQ: branch if equal

  Jumps if Z is 1. If it is 0, the program carries on with the next line.
  ...
  2 bytes. 2 cycles, 3 if it jumps, 4 if that is into another page. Changes no flags.

  See also: flag/z, lda
  ```

- **`explain`** in the console and in `emu6502 debug`. There it knows the machine, so
  `explain $D011` also says what it holds, and `explain` alone is about the next instruction.

### Keeping it true

- **Nothing is missing.** Tests go through all 256 opcodes, every addressing mode, flag and register,
  every region and chip address of both computers, and every board. One without an entry fails. A new board
  can't go in without its text.
- **Examples are run.** Each `check` runs on the emulator. The sample has 27, and 3 comparisons of speed.
  What a line can't say has a test in code: that D011 does what each bit says, that there is memory
  behind the KERNAL, and that an MMC1 switches on the fifth bit.
- **Links lead somewhere,** in entries and to guides.
- **The first paragraph is short:** 130 characters at most.
- **Sources are named** at the top of each file. Two of them have to agree on whatever no test can show.

What a test can't check is whether it is well said. That takes a person who reads each pull request.

### What is written, and how much

| | Entries |
|---|---|
| **Processor:** 56 documented instructions, 20 others, 13 addressing modes, 8 flags, 6 registers, and 15 ideas such as pages, interrupts and hexadecimal | 118 |
| **Memory:** 24 regions, 14 boards with their 30 registers, and 16 ideas such as banks and mirrors | 84 |
| **C64 chips:** video 26 (47 addresses), sound 15 (29), timers 18 (32), the processor's port 2 | 61 |
| **NES chips:** picture 9, sound and controllers 17 | 26 |
| **The debugger's words** | 51 |
| **All** | **334** |

These are estimates. Registers that do the same for each sprite or voice share an entry, and so do those that
hold two halves of a number. The boards are the 6 there are and the 8 being built.

The fifteen come to 111 words each. Some will be shorter, so all of them are 30,000 to 37,000 words. The
writing is most of the work, and so is checking it.

### Sources

Everything is in our own words. No sentence comes from any of these:

- **The processor:** MOS Technology's *MCS6500 Programming Manual* and *Hardware Manual*, the
  [reference at pagetable.com](https://www.pagetable.com/c64ref/6502/), [masswerk's instruction
  set](https://www.masswerk.at/6502/6502_instruction_set.html), and the
  [public set of cases](https://github.com/SingleStepTests/65x02) that we test with.
- **Undocumented instructions:** [*No More Secrets*](https://csdb.dk/release/?id=258111) and the
  [NESdev wiki](https://www.nesdev.org/wiki/CPU_unofficial_opcodes).
- **The C64:** Commodore's *Programmer's Reference Guide*, the chips' data sheets, Christian
  Bauer's [article on the video chip](https://cebix.net/VIC-Article.txt), and the [memory map at
  pagetable.com](https://www.pagetable.com/c64ref/c64mem/).
- **The NES and its boards:** the [NESdev wiki](https://www.nesdev.org/wiki/PPU_registers).

Not AccuracyCoin, whose license doesn't allow it, and not the code of any emulator under the GPL.

### Next to lessons and guides

An entry says what a thing is, a guide how things work together, and a lesson has you do it. A lesson can
link to an entry, and doesn't repeat it. Comments in the Rust code stay, as they say how to use a
field. Where one explains the chip at length, that moves to the entry.

## The sample

The second commit has it working on the page. To try it, open Inside and pause.

**It has:** the fifteen entries, pointing, focus, `?`, pinning, links and Back, holding a finger, live
values, measured numbers, and the box in **Keys**.

**It doesn't have:** the crate, the command line, the list, or the **Explain** button. Its reader is
JavaScript, which the real one replaces. Instructions without an entry say that there is no text yet, and still show what they
would do. Anything else keeps its old tooltip. The Source and Routines panes explain nothing yet.

## Risks / Trade-offs

- **It is a lot of writing, and wrong facts are worse than none** → Five parts, each read by a person.
  Examples run.
- **It could get in the way** → Half a second, never over what you look at, one click or Escape, and a
  box to turn it off.
- **Text that few people read costs everyone** → It loads after the page has started, and the page
  works without it.
- **An entry and a guide could drift apart** → Tables of facts move out of the guides. What is left there
  is how things work together.
- **A pinned card covers a pane** → It can't be dragged yet. If people miss that, it can come with
  part 1.
