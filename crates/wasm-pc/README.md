# emu6502-wasm-pc

The PC that runs DOS programs, for JavaScript. The web page is made with it, and your page or script can use
it too. It is a package of its own, so that a page with only a C64 or an NES doesn't fetch a PC too. Those
are in [`emu6502-wasm`](../wasm/README.md).

Build it with [wasm-pack](https://github.com/rustwasm/wasm-pack) from the top of the repository:

```sh
wasm-pack build crates/wasm-pc --target web
```

## Run a program

```js
import init, { Pc } from "./pkg/emu6502_wasm_pc.js";

await init();
const pc = new Pc();
pc.addFile("LEVEL1.DAT", levelBytes);
pc.load("GAME.EXE", gameBytes, "what someone would type after its name");

function refresh() {
  const { stop } = pc.runFrame();
  // A program can change how many dots its screen has.
  const image = new ImageData(pc.wholePicture(), pc.width);
  canvas.width = pc.width;
  canvas.height = pc.height;
  context.putImageData(image, 0, 0);
  if (stop === "stopped") console.log(pc.stopped.message);
  else requestAnimationFrame(refresh);
}
refresh();
```

A screen was as wide as four thirds of its height, however many dots it had. So give the canvas that shape
too: `aspect-ratio: 4 / 3`.

Keys have names, which `keyNames()` lists: `pc.press("left")`, then `pc.release("left")`.

## Look and touch

What a C64 and an NES have as well has the same name and works the same: `run`, `stepInstruction`, `stepOver`,
`stepOut`, `runTo`, `back`, `breakpoints`, `calls`, `peek`, `poke`, `disassemble`, `lookAhead`, `change` and the rest.
Cycles are ticks here, and one tick is one instruction.

```js
pc.register("ax");                                   // one register, by any of its names
pc.setRegister("bl", 7);
pc.cpu;                                              // all of them
pc.change({ cpu: { eax: 5, flags: { carry: true } } });
pc.breakpoints = [{ when: "asked", interrupt: 0x21, number: 0x3d }]; // when it opens a file
requestName(0x21, 0x3d); // "DOS 3D (open a file)", to show someone what that waits for
pc.asked;                                            // what it asked of DOS and the BIOS, in words
pc.codeAround(0x7530, 5, 5);                         // the code there, and a good guess at what comes before
pc.recentInstructions(10);                           // what just ran, last one last
pc.files;                                            // its files, and which it changed
pc.readFile("GAME.SAV");
pc.missingHardware();                                // what it tried to use that isn't here
```

Addresses are plain numbers. Where a segment matters, it stands beside the address: an instruction that DOS
programmers call `0742:0100` has the address `0x7520` and the segment `0x742`.

`cyclesPerSecond` is the PC's speed, 20 million to start with. An IBM PC from 1981 is about 300,000, and games from then may
count on that.

`load` throws an `Error` that says why if a file can't run here, such as a program for Windows. [docs/dos.md](../../docs/dos.md)
says what can, and what isn't there yet.
