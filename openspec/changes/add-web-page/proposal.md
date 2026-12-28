# Proposal

## Why

Everything so far runs from a command line. The project's goal is a page
anyone can open, land on a game already running, and slow down until they are
watching the processor think. The C64 and Pellet Eater are ready for it. This
change builds the page and puts it online.

## What Changes

- Add a **JavaScript version of the library**, compiled to WebAssembly, with the
  same access Rust code has.
- Add the **web page**, written in Svelte. It opens with Pellet Eater playing
  itself, at real speed, with the processor's insides changing live around it.
- Three **views** of the same running machine: Play, Split and Inside. Switching
  never restarts the game.
- A **speed control** from one clock cycle a second to real time, with buttons to
  pause and to step by cycle, instruction or frame.
- **Change it while it's paused:** click a register, flag or byte of memory.
- **Load your own** `.prg` program or C64 ROM files. They never leave the browser.
- Add a **console** at the bottom of the page, using
  [browser-terminal](https://github.com/poietic-tech/browser-terminal), with the
  same commands as `emu6502 debug`.
- Publish to `https://benjamin-small.github.io/sixty-five-o-two-emulator/` each
  time `main` changes.

Out of scope: the alien shooter, BASIC, sprites, bitmap graphics, sound,
lessons, stepping backwards, writing assembly in the page, and saving between
visits.

### The three views

**Play**, where everyone starts. The screen is the biggest thing on the page.

```
 6502   [Pellet Eater v]                       [ Play | Split | Inside ]
          +--------------------------------------------+
          |                                            |
          |               the C64's screen             |
          |                                            |
          +--------------------------------------------+
            Arrow keys or WASD to move. Space to start.
 A 3F  X 07  Y 12  SP F4  PC 0E41   N V B D I Z C   draw_column
 [ memory, one thin strip, lighting up where it is used               ]
 [Pause] [Cycle] [Instruction] [Frame]    1 cycle/s ---------o real time
```

**Split.** Play and watch together.

```
 +---------------------------+  +- Processor --------------------------+
 |                           |  | A 3F  X 07  Y 12  SP F4  PC 0E41      |
 |     the C64's screen      |  | N V B D I Z C    cycle 3 of 4         |
 |                           |  +- Code -------------------------------+
 |                           |  |   draw_column:                       |
 +---------------------------+  | > 0E41  LDA (from),y                 |
 +- Memory ------------------+  |   0E43  STA (strip),y                |
 |  all 64K, one dot a byte  |  +- Busiest routines -------------------+
 |                           |  | draw_column    31%  =========        |
 +---------------------------+  +--------------------------------------+
```

**Inside.** The processor fills the page and the screen moves to a corner. Adds
the bus, one row per clock cycle, and the stack.

On a phone the panels stack under the screen, with touch controls for the game.

### What the console is for

It is a second way to do what the panels do, plus things they can't. A few
examples:

```
> break bank_pellets          stop when pellets are brought home
> mem lives 1                 look at a variable by name
> poke lives 9                and change it
> hot | head 5                the five routines using the most time
> regs | to-json              copy out the registers
> watch lives                 stop at whatever takes a life
> poke check_caught 60        put a return there: owls can't catch you
```

It acts on the machine in the page, so a change made there shows in the panels
at once. It stays closed until someone opens it, and is not downloaded until
then. This is a suggestion: it is the last part built, so its commands can
change, or it can be dropped, without affecting the rest.

## Capabilities

### New Capabilities

- `javascript-api`: running, inspecting and changing the C64 from JavaScript.
- `web-page`: what people see and can do on the page.
- `web-console`: the page's command prompt.

### Modified Capabilities

None. The page needs nothing new from the library.

## Impact

- New: `crates/wasm`, `web/ui`, a workflow that publishes the page, and a CI job
  that tests it. **Approving this includes turning on GitHub Pages for the
  repository.**
- New tools for people changing the page: Node.js, pnpm and wasm-pack, as in
  fs-emulator. The library and command line tool still need only Rust.
- The page's dependencies are Svelte and, for the console, browser-terminal
  (Apache 2.0) and xterm.js (MIT). It asks no other site for anything, fonts
  included.
- Depends on `add-c64-core`, which is in pull requests 2 and 3. The page goes
  online once those and pull request 1 are merged.
