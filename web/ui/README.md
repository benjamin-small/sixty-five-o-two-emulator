# The web page

A Svelte page around the emulated C64, NES and PC, online at
<https://benjamin-small.github.io/sixty-five-o-two-emulator/>. It has no server:
everything runs in the browser, and files people open stay there.

## Run it

You need Rust, [Node.js](https://nodejs.org) 24 or newer,
[pnpm](https://pnpm.io) and
[wasm-pack](https://github.com/wasm-bindgen/wasm-pack).

```sh
rustup target add wasm32-unknown-unknown
cd web/ui
pnpm run api        # build the emulator; again after changing any Rust
pnpm install
pnpm dev
```

## Check it

```sh
pnpm check          # types
pnpm test           # logic, without a browser
pnpm exec playwright install chromium firefox webkit    # once
pnpm test:browser   # the real page, in three browsers
```

## Find your way around

| Where | What |
|---|---|
| `src/lib/machine.svelte.ts` | The running C64 or NES, and everything about how it runs. Start here. |
| `src/lib/runner.svelte.ts` | What any computer needs to run, pause, step and go back |
| `src/lib/desk.svelte.ts` | Which computer is on, and starting DOS programs |
| `src/lib/pc.svelte.ts` | The running PC with its files and speeds |
| `src/lib/pc-input.ts` | Keys and touches into a PC's keys |
| `src/lib/dos-files.ts`, `dos-programs.ts` | What the files that someone chose are, and the DOS programs that come with the page |
| `src/lib/computers.ts` | What differs between the C64 and the NES |
| `src/lib/clock.ts` | How many cycles are due |
| `src/lib/sound.svelte.ts` | Whether someone wants sound, and what to send to the speakers |
| `src/lib/speakers.ts`, `speakers.worklet.ts` | The speakers, and the small program that feeds them beside the page |
| `src/lib/sound-queue.ts`, `sound-clock.ts` | What is waiting to be played, how it fades, and keeping two clocks together |
| `src/lib/sound-chip.ts` | What the sound chip plays and was told, in words. `apu.ts` has the NES's, `sid.ts` the C64's, and `notes.ts` what they share |
| `src/lib/waves.ts`, `envelope.ts` | Lining up waves, and the curve of a C64's note |
| `src/lib/input.ts` | Keys and touches into a joystick, C64 keys and an NES controller |
| `src/lib/shortcuts.ts` | The debugger's keys, and what each does. Add one here. |
| `src/lib/touch-typing.ts` | What someone typed on a phone, from what its keyboard did to a text box |
| `src/lib/views.ts` | Which panels each view has, and where. Add a view here. |
| `src/lib/arrange.ts` | What a view becomes when someone resizes, folds or moves its panes |
| `src/lib/arrangements.ts` | How someone has arranged each view, in the browser's storage |
| `src/lib/page.svelte.ts` | The view, and the bytes and line of code someone is looking at |
| `src/lib/breakpoints.ts` | Breakpoints, and why it paused, in words |
| `src/lib/console.ts` | The console's commands. Add one here. |
| `src/lib/tutor.svelte.ts` | The open lesson and its step, getting ready for one, and what was finished |
| `src/lib/things.ts` | What a lesson can point to. Add one here. |
| `src/lib/names.ts` | Addresses into names, and back, and the variables. In a cartridge, names depend on the bank. |
| `src/lib/listing.ts` | All of memory as lines of code and rows of data |
| `src/lib/trail.ts` | The calls that led here, and the latest instructions |
| `src/lib/chips.ts` | What the chips are doing, in words |
| `src/lib/cartridge.ts` | Which banks of a cartridge are in view, and which shapes are in use |
| `src/lib/saves.ts` | What a cartridge's battery would keep, in the browser's storage |
| `src/lib/profile.ts` | Which routines are busiest |
| `src/lib/stack.ts` | What is on the stack |
| `src/lib/glow.ts` | What lights up in the memory strip and map |
| `src/components` | One file for each part of the page |
| `src/app.css` | Colors and sizes, light and dark |
| `browser-tests` | Tests that drive the page as a person would |

Panels read from `Machine` and keep no emulator state of their own.

## Views

Play, Split and Inside show the same running machine. The address says which one is
open, and which bundled program, so a link can open anywhere:
`#view=inside&program=pellet-eater`.

To change something, click a register, a flag or a byte. The machine pauses, and
carries on from your change when you press Resume. By keyboard, Tab to the
bytes, move with the arrow keys, and type the new value.

To pause at a line, click beside it. By keyboard, Tab to the code, move with the
arrow keys and press B. **Keys** lists the rest, some of which work even while
playing. By touch, choose the line and press **Pause here**. The
code stays where you scrolled to until you press **Follow** or it pauses.
**Back** goes to before the last instruction, as often as you like.
**Breakpoints** lists them all, and adds ones that wait for a byte or a condition.

[Finding a bug on the page](../../docs/debugging.md) goes through one from start to
finish. `browser-tests/guide.spec.ts` does what it says, so change both together.

Panes can be resized, folded and moved, by mouse, touch and keyboard. The browser keeps that for each
view. A link that says where to look can add `&panes=usual`, which shows the usual panes and leaves someone's own
alone. To bring a panel to the front from code, call `page.show`, which finds it wherever it is.

To add a panel, write a component that takes `machine`, add its name to
`PanelName`, place it in a view, and draw it in `App.svelte`. A card with `tabs`
shows one of its panels at a time. Give every panel a name in `TABS`. Someone who has arranged their panes
finds a new one beside those it usually shares tabs with. If only one of the
computers has it, say so in `ONLY_ON`. If it shows a lot
to read, have it follow `machine.steady`, which changes at a readable pace.

## Lessons

**Learn** lists them, and [Writing a lesson](../../docs/lessons.md) says how to change or add one. They are part of the
emulator, so run `pnpm run api` after that.

The address has the lesson and the step: `#view=split&program=turnip-patrol&lesson=stop-a-game&step=3`. Opening it gets the game
ready for that step. Going to the step before only shows its text, and leaves the game as it is.

If you change what a button or a pane is called, a test fails until `things.ts` and the lessons say the same.

## DOS programs

The PC is a download of its own, which `fetchPc` gets when someone picks a DOS program. A browser test makes sure of
that. The list of programs has to be there before, so `dos-programs.ts` repeats what the PC knows, and a test
compares them.

Each program gets a new `PcMachine`, and the old one is freed. The C64 or NES waits meanwhile. A PC has only the Play view, with
`PcScreen` and `Files` in place of the 6502's panels.

`browser-tests/pc.spec.ts` has its tests, and `pc-helpers.ts` some tiny DOS programs for them. The speed test runs the PC as it starts on
the page, and with a 386's speed on the computers that run CI.

## Sound

It is off on every visit. **Sound off**, beside Restart, turns it on. Below real speed everything sounds lower by as
much, and below a tenth of it there is nothing to hear. Steps are silent.

On each refresh `Machine` says how fast it is going, and `Sound` answers with how many samples to make. They go to
`speakers.worklet.ts`, which runs in the browser's sound thread and keeps 50 ms waiting. A sound is heard
about 75 ms after its cause, of which the browser takes about 20. It must stay a file of its own,
imported with `?worker&url`, as the page's rules refuse scripts from anywhere else.

The Sound panel gets its waves from `wavesAhead`, which plays a copy of the chip a little further. So it needs
neither sound nor a running game. `lineUp` in `src/lib/waves.ts` starts each picture at the same point of the wave.
`SoundChip.svelte` is the panel on both computers. A C64 adds `NoteCurve` and `SoundFilter`.

`browser-tests/speakers.ts` puts a recorder in front of the speakers, and lets nobody hear the tests.

## The console

[The console's guide](../../docs/console.md) covers using it. Each command is one
entry in `commands` in `src/lib/console.ts`. If `emu6502 debug` has it too, add
it to `crates/cli/tests/debug-session.txt`, or `debug-session-nes.txt` if only an NES has it. Both are tested against those.

It is a separate download, fetched when someone first opens it.

In the browser's developer console, `c64` is the running machine, or `nes` or [`pc`](../../crates/wasm-pc/README.md) while that
runs. Try
`c64.busWrite(0xD020, 2)` for a red border, or see
[what it can do](../../crates/wasm/README.md).

## Publishing

`.github/workflows/pages.yml` builds and publishes the page each time `main`
changes.
