# emu6502-wasm

The emulated Commodore 64 and NES, for JavaScript. The web page is built on this, so you
can build your own page with the same access. The PC that runs DOS programs is a
[package of its own](../wasm-pc/README.md).

```sh
wasm-pack build crates/wasm --target web
node --test crates/wasm/tests/api.test.mjs crates/wasm/tests/nes.test.mjs
```

```js
import init, { C64, programs } from "./pkg/emu6502_wasm.js";

await init();
const c64 = new C64();                    // with the bundled system software
c64.loadProgram(programs()[0].file);       // or the bytes of any .prg file
c64.run(c64.cyclesPerSecond);             // a second of its time

const picture = new ImageData(c64.wholePicture(), c64.width);
canvas.getContext("2d").putImageData(picture, 0, 0);
```

Call `c64.free()` when you are done with a machine.

## Looking and touching

Each chip is a property: `cpu`, `vic`, `cia1`, `cia2`, `sid`, `port`, and also
`ram`, `keyboard`, `joystick2` and so on. Reading one gives a plain object, a
copy, with the same field names as in Rust. `change` puts values back, and
leaves out whatever you don't mention:

```js
c64.cpu.flags.carry;
c64.change({ cpu: { a: 5, flags: { carry: true } }, vic: { line: 100 } });
```

A name or value that makes no sense throws an `Error` that says which, and
nothing changes. You can do this between any two clock cycles.

`peek` and `poke` reach memory directly. `busRead` and `busWrite` do what the
processor would, side effects included.

## Running

| Call | Runs |
|---|---|
| `tick()` | one clock cycle, and says what happened on the bus |
| `run(cycles)` | that many |
| `stepInstruction()` | to the end of the instruction |
| `runFrame()` | until the picture is finished |
| `stepOver(cycles)` | one instruction, or a whole routine if it is a call |
| `stepOut(cycles)` | until the current routine returns. `undefined` if nothing called it |
| `runTo(address, cycles)` | until the instruction there is next |

All but `tick` return `{ cycles, stop }`. The last three run for at most that many
cycles. If `stop` is then `"cycles"`, call `run` to go on, or `forgetGoal()` to
give up. `goal` says what it is still heading for, and `calls` which calls led
here.

## Going back

`back()` goes back to where the last instruction began, and `back(count)` to
several before that. It returns how many it went back, which is 0 at the start.
Everything is as it was then, down to the pixels.

```js
c64.stepInstruction();
c64.cpu;                 // too far?
c64.back();
```

The same start always gives the same result, so this runs the C64 again from a
copy it kept earlier. It keeps one for each second, and one after each key and
each change you make. `mostCopies` is how many it keeps, 120 to begin with,
at about 0.2 MB each on a C64, and 0.1 MB on an NES. With 0 there is no going back. `cyclesPerCopy` is how far
apart they are, `copies` when each was made, and `canGoBack` whether there is
anything to go back to.

Whatever came after that moment is forgotten, keys included.

## Sound

A machine never plays anything itself. It makes samples, which are how far a speaker's cone
should be from its middle at each moment, and you send those to the speakers:

```js
import { Nes } from "./pkg/emu6502_wasm.js";

const nes = new Nes(file);
nes.soundRate = 48_000;                   // samples a second. 0, to begin with, makes none
nes.run(nes.cyclesPerSecond / 10);
const samples = nes.takeSamples();        // 4,800 of them, from -1 to 1, in a Float32Array
nes.voices[2].name;                       // "Triangle"
nes.mute(2, true);                        // and now it isn't heard
```

The rate is for each second of the machine's time. If you run it at half speed, ask for
twice as many: the speakers then always have enough, and everything sounds an octave lower.
Take them often, as only the latest 96,000 are kept.

This is about listening, and the machine doesn't notice any of it. The sound chip itself is
`nes.apu`, with the latest writes to it in `nes.apu.writes`. A write made by hand has `null` as its
`instruction`. On a C64 it is `c64.sid`, with its writes in `c64.sid.writes` and the counters of its
three voices in `c64.sid.voices`.

```js
nes.notes[2];                             // { hertz: 98.1, volume: 15, silent: null, ... }
nes.muted;                                // [false, false, true, false, false]
nes.wavesAhead(16, 1864)[2];              // the triangle's next 60th of a second, every 16 cycles
```

`notes` has the four voices that play notes, and `silent` says why one doesn't. A cartridge with an MMC5 adds
three voices to `voices`, `muted` and `wavesAhead`, and `cartridgeNotes` has the two that play notes. `wavesAhead` is for drawing.
A copy of the chip plays on, so it works while paused and with `soundRate` at 0.

All of this works on a `C64` too. Its notes rise and fade, and its chip has a filter:

```js
c64.notes[0];                             // { hertz: 440, level: 136, stage: "Decay", holds_at: 136, ... }
c64.sid.writes.at(-1);                    // { address: 0xd404, value: 33, instruction: 0xc026, ... }
c64.filterEdge;                           // 6012, in waves a second
c64.filterPasses(12_000);                 // how much of that pitch gets through, from 0. The chip never lets all of it, 1
```

## Breakpoints

Set `breakpoints` to a list of addresses, and running stops early before the
instruction at one:

```js
const { address } = programs()[0].labels.find((label) => label.name === "draw_column");
c64.breakpoints = [address];
c64.run(1_000_000).stop;                  // "breakpoint"
```

Use an object to wait for something else, over several addresses, or under a
condition:

```js
c64.breakpoints = [
  { address: 0xd020, when: "written" },
  { first: 0x0400, last: 0x07e7, when: "changed", condition: "x = 5" },
];
c64.run(1_000_000).hit;   // { breakpoint, address, from, to, by }
```

`by` is the address of the instruction that did it, `"interrupt"`, or
`"hardware"` if a chip did. Reading `breakpoints` gives a copy, with how often
each has stopped the C64 in `hits`. To change one, set the whole list again.
`parseCondition(text, labels)` reads a condition with names in it.

## Names and comments

`readNotes(text)` reads a file of names and comments, one to a line, as the web
page saves them. `writeNotes(notes)` makes the text of one. `checkName(name)`
says why someone can't use a name, if they can't.

```js
readNotes("0049 raider_spot 12 ; which turnip each is after");
// [{ address: 0x49, name: "raider_spot", code: false, size: 12, comment: "which turnip each is after" }]
```

## Code and data

Memory doesn't say which bytes are instructions. `findCode()` works it out by
following the program: from `knownCode`, which you can set, from `ranCode`, which
fills in as the C64 runs, and from where interrupts go. It never follows into
`knownData`, which you can set too.

```js
const [game] = programs();
c64.loadProgram(game.file);
c64.knownCode = game.labels.filter((label) => label.code).map((label) => label.address);
c64.findCode()[0x0810];   // 1: an instruction starts here. 2: the rest of one. 0: data.
```

After that, `uses(address)` lists the instructions that call it, jump there, or read or
write it, and `uses(first, last)` does for several addresses. An instruction that gets
there through a pointer isn't among them. A breakpoint catches those.

```js
c64.uses(0xd020);   // [{ by: 0x14f6, address: 0xd020, kind: "write" }, …]
```

`blocks(start)` divides the routine that starts somewhere into instructions that always run
one after the other, and says where the processor can go after each. That is what the page
draws its graphs from. `routineAt(address)` says where the routine that an address is in starts.

```js
c64.blocks(c64.routineAt(0x10f8))[0].ways;
// [{ to: 0x10fc, kind: "taken", leaves: false }, { to: 0x10f7, kind: "notTaken", leaves: false }]
```

## What it all means

`Facts` has what there is to say about each instruction, flag and register, what is at each address, and
the boards in cartridges. The text isn't in the
WebAssembly. It is in [`crates/facts/text`](../facts/text), so fetch those files when you need them:

```js
import { describeNow, Facts, measure } from "./pkg/emu6502_wasm.js";

const facts = new Facts(text);            // the files, one after another
facts.entry("flag/z").short;              // "Answers one question about the last result: …"
facts.search("carry")[0].id;              // "flag/c"
facts.describe("lda");                    // all of it, as lines of plain text
facts.forOpcode(0xbd);                    // the entries for LDA, and for ways like $1234,X

describeNow("flag/z", c64.cpu);           // "Z is 1, so BEQ would jump"
measure(0xbd).cost;                       // "3 bytes. 4 cycles, or 5 into the next page."
```

To explain an address, say which region of which computer it is in now:

```js
const { name } = c64.regions().find(({ start, end }) => start <= 0xd011 && 0xd011 <= end);
facts.at("c64", name, 0xd011).id;         // "c64/d011"
facts.describeValue("c64/d011", 0x1b);    // each of its bits, and what they hold
facts.at("nes", nes.boardName, 0xe000);   // what a store there tells the cartridge
nes.boardRegister(0xe000);                // the byte it was last told, if it keeps one
c64.registerAt(0xd418);                   // { reads: null, answers: 0, stored: 15 }, as a program can't read that one
c64.registerAt(0xd012);                   // { reads: 0x8f, answers: 0xff, stored: 0xfa }: this line, and where to interrupt
nes.registerAt(0x2001);                   // { reads: null, answers: 0, stored: 0x1e }: the background and the sprites are on
nes.registerAt(0x4017).answers;           // 0x1f: the other bits are what was left on the wires
```

`facts.part` does the same, but only finds what is about less than the whole region.

`measure` runs the instruction to find out, and `forms("lda")` does that for every way to
write one. The words can have `` `code` `` in them, and `spans` takes them apart for showing.
You can add [entries of your own](../../docs/explanations.md) to the text.

## Lessons

`lessons()` has ours as plain objects, and `readLesson(text)` reads one of [your own](../../docs/lessons.md). Show the
words however you like. An `Attempt` is someone's try at a step, and `judge` says whether it is done:

```js
import { Attempt, lessons } from "./pkg/emu6502_wasm.js";

const step = lessons()[0].steps[1];       // "Stop it"
step.task;                                // paragraphs, each a list of pieces: words, bold, code or link
step.commands;                            // ["pause"], which does it

const attempt = new Attempt(step.done);
const now = { running: false, speed: 985248, realSpeed: 985248 };   // only you know these
const find = (name) => null;              // where a name in the program is, if you have any
c64.judge(attempt, now, find);            // true
```

Call `judge` as the step begins, and after everything you run or change. What it looks at is public too, such as
`attempt.steps` and `attempt.done`.

## The NES

An `Nes` has the same methods, and is made from a cartridge's file:

```js
import { Nes, programs } from "./pkg/emu6502_wasm.js";

const { file } = programs().find((program) => program.id === "deep-roots");
const nes = new Nes(file);                // or the bytes of any .nes file
nes.change({ controller1: { buttons: { start: true } } });
nes.runFrame();
```

Its chips are `ppu`, `apu`, `copier`, `controller1` and `controller2`. A file that
isn't a cartridge, or has a board that isn't emulated, throws an `Error` that says so.

A cartridge can have more in it than the processor can see at once, and a chip that
chooses which part is showing. These say what it is doing:

| | Gives |
|---|---|
| `programWindows()` | what the processor sees: which bank of which chip, at each address |
| `pictureWindows()` | the same for the video chip. On the MMC5, what sprites see |
| `backgroundWindows()` | the same for the background, which only the MMC5 can make different |
| `switches` | the latest changes, each with the instruction that made it |
| `board`, `boardName`, `mapper` | the chip that does it, and its registers |
| `bankAt(address)` | the bank showing there, or `undefined` if nothing ever switches |
| `showBank(bank)` | puts a bank in view, and gives its first address |
| `chipSizes`, `cartridge` | how big its chips are, and everything in them |
| `peekChip(chip, offset, length)` | some bytes of one, in view or not |

`peekPictureRange` reads the video chip's own memory. If the cartridge has a battery,
`savedMemory()` gives what it keeps, for `restoreMemory` next time.

A breakpoint can wait for one bank: `{ address: 0x8123, bank: 3 }`.

`pkg/emu6502_wasm.d.ts` describes everything, for TypeScript and for reading.

## License

The code is MIT. The compiled package also contains the Open ROMs, which are
under the LGPL, version 3 or later; see
[`crates/roms/open-roms`](../roms/open-roms/SOURCE.md).
