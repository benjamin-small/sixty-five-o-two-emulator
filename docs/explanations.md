# Writing an explanation

Point at a flag on the page, and it says what the flag is for. `emu6502 explain z` says the same,
and so does `explain z` in the page's console. The words come from one place:
[`crates/facts/text`](../crates/facts/text), Markdown files with one entry for each thing. To fix or
add one, edit a file there. There is no code to write.

The entries are about the processor, what is at each address of both computers, every register of
their chips, the boards in NES cartridges, and the debugger's own words.

## One entry

````markdown
## Z: the zero flag

```fact
id: flag/z
see: beq, flag/c, lda
check: with a = 05: CMP #$05 gives z = 1
check: with x = 01: DEX gives x = 00, z = 1
```

Answers one question about the last result: was it zero? 1 is yes, and 0 is no.

It reads backwards at first, as a result of 0 makes Z 1. Think of it as an answer, not as a copy.
````

The heading is the name, and what it is short for if it is short for something. The first paragraph
shows when someone points. It has to be enough by itself, in 130 characters at most. The rest shows
when they ask for more. In all of it, `` `code` `` and `*titles*` are the only marks.

These lines go in the block:

| Line | What it is for |
|---|---|
| `id:` | What other entries call it. Instructions have just their name, such as `lda`. Others say what kind of thing they are: `flag/z`, `mode/absolute-x`, `idea/page` |
| `see:` | What to read next, by `id`, most useful first |
| `check:` | An instruction to run, and what has to come of it |
| `quicker:` | Two instructions, such as `LDA $10 than LDA $1000`. The first has to take one cycle less |
| `guide:` | A part of a guide in this folder: `debugging.md#who-called-it` |
| `at:` | Where in a computer it is, if it is somewhere. There can be several |

`at:` has a computer, `c64`, `nes` or `flat`, and then the name of one of its regions, as `regions()` in the
library and the page's Memory panel have it. For part of a region, addresses follow:

```
at: c64 KERNAL ROM
at: c64 Video chip, D011-D3FF by 40
at: nes MMC3, 8000-9FFE by 2
```

The second is one register that shows up again every 40 bytes, in hexadecimal. In the third,
the name of a board stands for what a program tells it, by storing there. Where several
entries fit an address, the one about the fewest addresses is shown.

If an entry is about several registers that do the same, give each a line of its own, as `mmc2/shapes` does. Then
each says what it holds.

A register of a chip can also have a table of what its bits do, after the first paragraph, with the highest
bits first:

```
| Bits | Name | What they do |
|---|---|---|
| 7 | Line, ninth bit | ... |
| 0-2 | Scroll | ... |
```

## Let the emulator say it

Never write down how many bytes or cycles an instruction takes, or which flags it changes. The
library finds those out by running it, and shows them beside your words.

For anything else that can be tried, add a `check:`. Before `gives` is what there is to begin with,
then an instruction. After it is what must be so:

```
check: with 0200 = 40, a = 00: BIT $0200 gives v = 1
```

Registers are `a`, `x`, `y`, `sp` and `pc`, flags are `n`, `v`, `d`, `i`, `z` and `c`, and four digits
are an address. Whatever you don't mention is 0. The instruction itself is at 0300.

## Say it plainly

- Begin with what it is for, not with what it is called.
- Write for someone who has never seen a processor from the inside. Someone who has should find
  nothing wrong.
- If something has a name people will meet elsewhere, use it, and say what it means.
- Use your own words. Never copy a sentence from a manual or a website.
- Name what you went by under `Sources:` at the top of the file. If no `check:` can show
  something, two sources should agree on it.

## Then

```sh
cargo test -p emu6502-facts
cargo run -p emu6502-cli -- explain z
```

The tests run every `check:`, follow every link, and measure the first paragraphs. They also fail if an
instruction, a flag, a register, a way to name an address, a region of a computer, a register of one of its chips or
a cartridge's board has no entry, or if a table of bits leaves out one that does something or lists one that doesn't.

## On the page

An element with `data-explain` has a card. Its value is an entry's `id`, or a word such as `byte` for what
depends on where it is: [`explaining.svelte.ts`](../web/ui/src/lib/explaining.svelte.ts) has them all. If a click
does something, `data-does` says what, at the bottom of the card.

A `title` is only for the name of a button that is a picture, or for words that may be cut off. Nobody can
get to one by keyboard or by touch, so `pnpm test` in `web/ui` fails if one explains something. It also fails if a tab or
a step has no entry.
