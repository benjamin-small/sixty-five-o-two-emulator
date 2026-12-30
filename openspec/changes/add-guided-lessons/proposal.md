# Proposal

## Why

Someone who lands on the page finds a running game and a debugger, and no idea what to do with
either. The guides in `docs` answer that, but they are on another site, they can't see what you did,
and a wrong turn leaves you on your own.

A lesson is a guide that sits beside the machine. It asks you to do one thing, sees that you did it,
and then says what you just saw. It is also the best reason to look at the internals, which are the
part of this project that is unlike other emulators.

## What Changes

- **Lessons on the page.** Each has up to eight short steps. In every step you do something to the
  running machine, and see it happen. You can wander off, break things and reload, and the lesson
  can always put you back.
- **Five lessons to begin with,** in this order. Each takes five to ten minutes:

  | | Lesson | For | Afterwards you can |
  |---|---|---|---|
  | 1 | **Stop a running game** (Turnip Patrol) | Anyone | Slow it down, stop at a place you choose, run one instruction or one tick of the clock, and undo it |
  | 2 | **Change what a game remembers** (Pellet Eater) | Anyone | Find a variable, see what changes it, and change it yourself |
  | 3 | **Make one decision** (Pellet Eater) | Anyone who did 1 | Follow a program as it loads, tests and branches, and make it go the other way |
  | 4 | **There and back** (Pellet Eater) | Anyone who did 3 | Say who called a routine, go in, over and out of one, and stop one from doing its job |
  | 5 | **Swap the world** (Deep Roots) | Anyone who did 1. Easier after 3 | Say what a cartridge's banks are, catch one being switched, and choose another |

- **A lesson is one text file** that reads well on GitHub. Writing one takes no Svelte and no
  JavaScript, and a new page in `docs` says how.
- **The rules are in the library,** in a small new crate, so any other app can offer the same
  lessons or its own.
- **Tests play every lesson** on the real programs, so a rebuilt game can't quietly break one.
- The console gains `speed` and `frame`, and `emu6502 debug` gains `frame`, as lessons need them.

It comes as four pull requests. The first changes nothing people see. The second puts lesson 1 on
the page, and has to wait until the new layout of the debugger is in.

[The design](design.md#a-whole-lesson) has lesson 1 written out in full.

### Later

In about this order, each as a change of its own:

1. **Find a bug.** The steps in [the debugging guide](../../../docs/debugging.md), as a lesson.
2. **Nothing calls it.** The interrupt that gives Turnip Patrol its sky and its soil.
3. **A sprite takes its time,** and **Twelve from six.** From [the guide to
   sprites](../../../docs/sprites.md).
4. **Play a note.** From [the guide to the C64's sound](../../../docs/sound-c64.md), typed in BASIC.
5. **A chip that counts lines.** Night Train's cartridge.
6. **Write your own program,** once there is an assembler in the page.

Also later: lessons in a terminal, opening a lesson file of your own on the page, questions to
answer before you look, and other languages.

### Out of scope

- How the debugger is laid out. Lessons name what they need, in [a short
  list](design.md#what-lessons-need-from-the-page).
- Accounts, scores, or anything that leaves the browser.
- Replacing the guides. They explain, and lessons do.

## For you to decide

1. **The tone.** Lesson 1 is written out in the design. The rest would sound like that.
   *Recommended: as it is there.*
2. **The first five.** The cartridge is in, as it shows hardware at work like nothing else here. The
   bug hunt isn't, as its guide already works, and it uses nearly every panel that is about to move.
   *Recommended: these five.*
3. **How people find them.** A **Learn** button at the top of the page, and nothing that pops up.
   The page still opens on a running game. *Recommended: that.*
4. **Moving steps out of the guides.** When a lesson covers the steps of a guide, the guide drops
   them and links to the lesson, so that no text is in two places. Someone reading on GitHub then
   follows the link. In this change it only happens to one section, about banks in Deep Roots.
   *Recommended: yes, one guide at a time.*

## Capabilities

### New Capabilities

- `lessons`: what a lesson is, how a step knows it was done, and what any app can do with one.
- `web-lessons`: taking a lesson on the page.

### Modified Capabilities

- `javascript-api`: lessons, for JavaScript.
- `web-console`: `speed` and `frame`.
- `cli`: `debug` gains `frame`.

## Impact

- New: `crates/lessons`, `no_std` with no dependencies but `crates/machine`. The lessons are files
  in it.
- `web/ui`: a place for the lesson's text, and the names of things on the page that lessons can
  point to.
- `docs/lessons.md` is new. `docs/cartridges.md` loses the steps that lesson 5 takes over.
- The page's address can name a lesson and a step. Addresses people have already shared work as
  before.
- No game changes, and no new dependencies.
