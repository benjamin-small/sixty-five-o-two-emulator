# Tasks

Each step starts with a failing test. Each part is one pull request, with its own docs. Part 1 took from the
sample what held up.

## 1. The processor, and the card

- [x] 1.1 `crates/facts`: read entries from text, all of it public. Tested with small files, and with mistakes that must name their line
- [x] 1.2 Find an entry by name, by instruction and by words
- [x] 1.3 `measure`: bytes, cycles and flags of every opcode, compared with the public cases that the processor is tested with
- [x] 1.4 Run `check` and `quicker` lines, check links, and fail for an opcode, addressing mode, flag or register without an entry
- [x] 1.5 The 118 entries, a file at a time, with sources
- [x] 1.6 `emu6502 explain`, with `--json`, and in `debug`
- [x] 1.7 The JavaScript API, tested in Node.js. The size of the WebAssembly file before and after, written down here: from 797 KB
  to 882 KB, or 329 KB to 366 KB compressed. The text isn't in it
- [x] 1.8 The card: pointing, focus, `?`, pinning, Escape, holding a finger, **Explain**, and the box in **Keys**
- [x] 1.9 Browser tests by mouse, keyboard and touch, in all three browsers, at phone size, with 200% text, high contrast, and panes moved to other places
- [x] 1.10 `explain` in the console, checked by the sessions that it shares with `debug`
- [x] 1.11 The words in `Flags.svelte` and `RegisterList.svelte` go
- [x] 1.12 Docs: `docs/explanations.md` on writing one, plus architecture, command line, console, JavaScript and testing
- [x] 1.13 The validation commands in `AGENTS.md`

**Try it:** pause a game, and point at everything in the code and the registers.

## 2. Memory, banks and boards

- [x] 2.1 Find an entry by address, with registers that repeat and memory that is switched away
- [x] 2.2 The entries: 85, and one for D011 to go with those to come. A region or a board without one fails
- [x] 2.3 The words for each board in `cartridge.ts` go, the short labels in `strip.ts` lead to entries, and the table in
  `docs/cartridges.md` goes
- [x] 2.4 The names of regions that say too little: 4020 to 5FFF, and 4000 to 401F
- [x] 2.5 The searchable list, as a tab
- [x] 2.6 The validation commands in `AGENTS.md`

**Try it:** open Deep Roots, and point at the banks. Then search for "pointer".

## 3. The C64's chips

- [x] 3.1 The 68 entries, with bits, and what each holds now. An address of a chip without one fails
- [x] 3.2 Chips, Sound, Sprites and Line explain what they show. `chips.ts` and `sid.ts` only say how things are now
- [x] 3.3 The validation commands in `AGENTS.md`

**Try it:** find a line that stores in D418, and point at the address.

## 4. The NES's chips

- [x] 4.1 The 35 entries, with bits. Registers that can't be read say what was last stored in them
- [x] 4.2 Chips, Tiles and Sound explain what they show. `chips.ts` and `apu.ts` only say how things are now
- [x] 4.3 The validation commands in `AGENTS.md`

**Try it:** point at 2001 in Night Train's code.

## 5. The debugger's own words

- [ ] 5.1 The 45 entries, for tabs, controls and the words in them
- [ ] 5.2 The last `title` attributes that explain something go. A test keeps new ones out
- [ ] 5.3 The Source and Routines panes explain what they show
- [ ] 5.4 The validation commands in `AGENTS.md`

**Try it:** open the page as if you had never seen it, and find something that doesn't explain itself.
