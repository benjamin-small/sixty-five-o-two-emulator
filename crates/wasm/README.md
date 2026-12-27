# emu6502-wasm

The emulated Commodore 64, for JavaScript. The web page is built on this and
uses nothing else, so you can build your own page with the same access.

```sh
wasm-pack build crates/wasm --target web
node --test crates/wasm/tests/api.test.mjs
```

```js
import init, { C64, programs } from "./pkg/emu6502_wasm.js";

await init();
const c64 = new C64();                    // with the bundled system software
c64.loadProgram(programs()[0].prg);       // or the bytes of any .prg file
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

The last three return `{ cycles, stop }`. They stop early at an address in
`breakpoints`, or if the processor locks up:

```js
const { address } = programs()[0].labels.find((label) => label.name === "draw_column");
c64.breakpoints = [address];
c64.run(1_000_000).stop;                  // "breakpoint"
```

`pkg/emu6502_wasm.d.ts` describes everything, for TypeScript and for reading.

## License

The code is MIT. The compiled package also contains the Open ROMs, which are
under the LGPL, version 3 or later; see
[`crates/roms/open-roms`](../roms/open-roms/SOURCE.md).
