# Proposal

## Why

The page is full of words that only make sense once you know them: `STA`, `Z`, `D011`, bank 3. A few
have a tooltip, of half a sentence. Those are written into the page, so the command line can't show
them. They never appear on a phone, or for someone who uses the keyboard, and some are wrong.

People come here to learn. Whatever they look at should be able to say what it is, and what it is
doing at this moment.

## What Changes

- **Point at nearly anything and it explains itself:** an instruction, what it works on, a flag, a
  register, an address, a chip's register and each of its bits, a bank, a board. First come a sentence
  or two and what is true right now: "Z is 0, so BNE would jump". **More** has the rest, stays open, and
  follows along as you step.
- **By keyboard and touch too.** `?` explains the chosen line, or whatever has focus. On a phone, hold
  a finger on something, or press **Explain** and tap.
- **One set of facts.** It is a set of text files that read well on GitHub, in a small new crate. The
  page, the command line, the console, lessons and other people's apps all use it. The words that
  are spread over the page today move there.
- **A way to look things up:** a searchable list on the page, `emu6502 explain LDA`, and
  `explain` in the console and in `emu6502 debug`.
- **Numbers aren't typed.** Bytes, cycles and flags come from running each instruction. The text can
  have examples in it, and a test runs them.
- **It can be turned off,** in **Keys**. `?` still works then.

[Fifteen entries](sample.md) are written out in full. They show on the page in a sample, which is the
second commit on this branch.

### In what order

About 335 entries, and 30,000 to 37,000 words. That is a small book, so it comes in five pull
requests, and each is useful without the next:

| | What | Entries |
|---|---|---|
| 1 | The crate, the card on the page, `emu6502 explain`, and **the processor**: instructions, addressing modes, flags, registers, cycles, interrupts | 118 |
| 2 | **Memory, banks and boards** of both computers, and the searchable list | 84 |
| 3 | **The C64's chips:** video, sound, timers, controllers | 61 |
| 4 | **The NES's chips:** picture, sound, controllers | 26 |
| 5 | **The debugger's own words,** such as *breakpoint* and *step over*, and the last of the old tooltips | 51 |

### Out of scope

- The KERNAL's routines and what BASIC keeps in the zero page. Both would fit later.
- Explaining what a particular game does. That is what lessons and the source are for.
- Other languages. The files could be translated one day, as nothing else holds text.

## For you to decide

1. **The writing.** Read [the fifteen](sample.md), or point at them in the sample. The other 320 would
   sound like that. *Recommended: as it is there.*
2. **How much shows when you point.** A sentence or two, what is so right now, and a register's
   bits. The rest is one key or click away. The other way is to show it all at once, which hides half of the
   code each time. *Recommended: the short one.*
3. **On a phone.** Holding a finger on something is quick, but nobody finds it by themselves. An
   **Explain** button is easy to find, but takes two taps. *Recommended: both.* The sample has only the
   first.

## Capabilities

### New Capabilities

- `explanations`: what an entry is, how to find one, and how it is kept true.

### Modified Capabilities

- `web-debugger`: explaining what someone points at, and looking things up.
- `cli`: `explain`.
- `web-console`: `explain`.
- `javascript-api`: entries, for JavaScript.

## Impact

- New: `crates/facts`, `no_std`, with no dependencies but our own crates. The text is in it.
- **The WebAssembly file gains only code, not text.** The page fetches the text by itself, once it has
  started. All of it would be about 260 KB, or 100 KB compressed.
- `web/ui`: words leave `Flags.svelte`, `RegisterList.svelte`, `cartridge.ts`, `chips.ts` and others.
  Elements say what they are about, and one component does the rest.
- `docs/cartridges.md` loses its table of boards, which would otherwise be in two places.
- One new key, `?`. No other key changes, and no new dependencies.
