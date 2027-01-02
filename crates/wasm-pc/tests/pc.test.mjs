// The PC's JavaScript API, tested from JavaScript. Build both files first:
//
//   wasm-pack build crates/wasm --target web
//   wasm-pack build crates/wasm-pc --target web
//   node --test crates/wasm-pc/tests/pc.test.mjs

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import * as others from "../../wasm/pkg/emu6502_wasm.js";
import { Pc, dosName, dosPrograms, initSync, is32Bit, keyForCharacter, keyNames, parseCondition, requestName } from "../pkg/emu6502_wasm_pc.js";

const pkg = new URL("../pkg/", import.meta.url);
initSync({ module: readFileSync(new URL("emu6502_wasm_pc_bg.wasm", pkg)) });
others.initSync({ module: readFileSync(new URL("../../wasm/pkg/emu6502_wasm_bg.wasm", import.meta.url)) });

const START = 0x7520; // 0742:0100

/** A PC running a `.COM` program. */
function running(...program) {
  const pc = new Pc();
  pc.load("TEST.COM", new Uint8Array(program));
  return pc;
}

const bundled = (name) => dosPrograms().find((program) => program.name === name);
const bytes = (text) => new TextEncoder().encode(text);

function keeper() {
  const pc = new Pc();
  pc.load("KEEPER.EXE", bundled("KEEPER.EXE").file);
  return pc;
}

// MOV AH,3C; XOR CX,CX; MOV DX,0120; INT 21: make NEW.TXT
// XCHG BX,AX; MOV AH,40; MOV CX,2; MOV DX,0120; INT 21: write two letters
// MOV AX,4C05; INT 21: end with code 5
const WRITER = [
  0xb4, 0x3c, 0x31, 0xc9, 0xba, 0x20, 0x01, 0xcd, 0x21, 0x93, 0xb4, 0x40, 0xb9, 0x02, 0x00, 0xba, 0x20, 0x01, 0xcd, 0x21,
  0xb8, 0x05, 0x4c, 0xcd, 0x21, 0, 0, 0, 0, 0, 0, 0, ...bytes("NEW.TXT\0"),
];

test("lists the bundled programs, and runs one", () => {
  const game = bundled("KEEPER.EXE");
  assert.equal(game.id, "keepers-light");
  assert.equal(game.title, "Keeper's Light");
  assert.ok(game.description.length > 10 && game.file.length > 1000);
  const pc = keeper();
  pc.run(pc.cyclesPerSecond);
  assert.deepEqual([pc.width, pc.height], [320, 200]);
  const colors = new Set();
  const picture = pc.wholePicture();
  for (let at = 0; at < picture.length; at += 4) colors.add(picture.slice(at, at + 3).join());
  assert.ok(colors.size > 10, `${colors.size} colors`);
});

test("the same lines work for three computers", () => {
  const c64 = new others.C64();
  const nes = new others.Nes(others.programs().find(({ computer }) => computer === "nes").file);
  for (const machine of [c64, nes, keeper()]) {
    const { cycles, stop } = machine.runFrame();
    assert.equal(stop, "frame");
    // A 50th to a 70th of a second, or less for the first.
    assert.ok(cycles > 0 && cycles <= machine.cyclesPerSecond / 49, `${cycles}`);
    const { width, height } = machine;
    assert.equal(machine.wholePicture().length, width * height * 4);
    assert.equal(machine.livePicture().length, width * height * 4);
    const at = machine.currentInstruction();
    machine.breakpoints = [at, { first: 0x100, last: 0x200, when: "written", condition: null, enabled: false }];
    assert.deepEqual(machine.breakpoints.map(({ first, last, when, hits }) => [first, last, when, hits]), [
      [at, at, "run", 0], [0x100, 0x200, "written", 0],
    ]);
    machine.breakpoints = [];
    const [line] = machine.disassemble(at, 1);
    assert.equal(line.address, at);
    assert.deepEqual([...machine.peekRange(at, line.bytes.length)], [...line.bytes]);
    // A picture can end partway through an instruction. Going back leads to where one begins.
    machine.stepInstruction();
    const before = machine.cpu;
    assert.equal(machine.stepInstruction().stop, "instruction");
    assert.equal(machine.canGoBack, true);
    assert.equal(machine.back(), 1);
    assert.deepEqual(machine.cpu, before);
    assert.equal(machine.stepOver(1_000_000).stop, "arrived");
    assert.equal(machine.runTo(machine.currentInstruction(), 1).cycles, 1);
    assert.equal(machine.goal.kind, "address");
    machine.forgetGoal();
    assert.equal(machine.goal, null);
    assert.ok(Array.isArray(machine.calls) && Array.isArray(machine.voices) && Array.isArray(machine.missingHardware()));
    assert.ok(machine.regions().every(({ name, start, end }) => name && start <= end));
    assert.equal(machine.soundRate, 0);
    assert.equal(machine.takeSamples().length, 0);
    machine.clone().free();
    machine.free();
  }
});

test("lists files, which changed, and what is in them", () => {
  const pc = new Pc();
  pc.addFile("notes.txt", bytes("one"));
  pc.addFile("other.txt", bytes("two"));
  pc.load("WRITER.COM", new Uint8Array(WRITER));
  const names = () => pc.files.map(({ name, length, is_changed, is_given }) => [name, length, is_changed, is_given]);
  assert.deepEqual(names(), [["NOTES.TXT", 3, false, true], ["OTHER.TXT", 3, false, true]]);
  const { stop } = pc.run(1000);
  assert.equal(stop, "stopped");
  assert.deepEqual(names().at(-1), ["NEW.TXT", 2, true, false]);
  assert.equal(new TextDecoder().decode(pc.readFile("new.txt")), "NE");
  assert.equal(pc.readFile("nothing.txt"), undefined);
  assert.equal(pc.files[2].modified.slice(0, 10), pc.now.slice(0, 10));
  // Starting another program keeps them.
  pc.load("TEST.COM", new Uint8Array([0xeb, 0xfe]));
  assert.equal(pc.files.length, 3);
  pc.removeFile("NEW.TXT");
  pc.removeFile("NOTES.TXT");
  assert.deepEqual(pc.files.map(({ name }) => name), ["OTHER.TXT"]);
  assert.deepEqual(pc.goneFiles, ["NOTES.TXT"]);
});

test("says why a program stopped, in words and by name", () => {
  const pc = running(...WRITER);
  assert.equal(pc.stopped, null);
  pc.run(1000);
  assert.deepEqual(pc.stopped, {
    reason: "finished", message: "the program ended with code 5", code: 5, address: null, segment: null, request: null,
  });
  // MOV AX,0; INT 67
  const other = running(0xb8, 0, 0, 0xcd, 0x67);
  other.run(1000);
  const { reason, message, address, segment, request } = other.stopped;
  assert.deepEqual([reason, address, segment], ["unknown_request", START + 3, 0x742]);
  assert.match(message, /INT 67/);
  assert.equal(request.interrupt, 0x67);
  // MOV EAX,CR0; INC AX; MOV CR0,EAX; INT 21, without a table for protected mode
  const big = running(0x0f, 0x20, 0xc0, 0x40, 0x0f, 0x22, 0xc0, 0xcd, 0x21);
  big.run(1000);
  assert.equal(big.stopped.reason, "shutdown");
});

test("lists what the program asked for", () => {
  const pc = running(...WRITER);
  pc.run(1000);
  assert.deepEqual(pc.asked.map(({ name, result }) => [name, result]), [
    ["DOS 3C", "handle 5"], ["DOS 40", "2 bytes"], ["DOS 4C", "the program ended with code 5"],
  ]);
  assert.match(pc.asked[0].description, /NEW\.TXT/);
  assert.deepEqual([pc.asked[0].from, pc.asked[0].from_segment, pc.asked[0].times], [START + 7, 0x742, 1]);
  pc.mostAsked = 1;
  assert.equal(pc.asked.length, 1);
});

test("pauses when it asks for something, and says for what", () => {
  const pc = running(...WRITER);
  pc.breakpoints = [{ when: "asked", interrupt: 0x21, number: 0x40 }];
  const { stop, hit } = pc.run(1000);
  assert.equal(stop, "breakpoint");
  assert.deepEqual([hit.breakpoint, hit.address, hit.request.name], [0, START + 18, "DOS 40"]);
  const [it] = pc.breakpoints;
  assert.deepEqual([it.when, it.interrupt, it.number, it.hits], ["asked", 0x21, 0x40, 1]);
  const ahead = pc.lookAhead();
  assert.match(ahead.request.description, /^write: .*NEW.TXT, 2 bytes$/);
  assert.equal(ahead.request.name, "DOS 40");
});

test("pauses when memory changes, with who did it", () => {
  const pc = running(0xc6, 0x06, 0x00, 0x03, 0x07, 0xeb, 0xfe); // MOV byte [0300],7
  pc.breakpoints = [{ address: 0x7720, when: "changed", condition: "ds = 742" }];
  const { hit } = pc.run(1000);
  assert.deepEqual([hit.address, hit.from, hit.to, hit.by], [0x7720, 0, 7, START]);
});

test("refuses breakpoints that make no sense, and keeps the old ones", () => {
  const pc = running(0xeb, 0xfe);
  pc.breakpoints = [START];
  for (const bad of [
    [{ when: "sometimes", address: 1 }], [{}], [{ first: 5, last: 4 }], [{ address: 1, wen: "run" }], 5,
    [{ address: 1, condition: "qx = 1" }], [{ when: "asked", interrupt: 999 }], [-1],
  ]) {
    assert.throws(() => (pc.breakpoints = bad), Error, JSON.stringify(bad));
  }
  assert.equal(pc.breakpoints.length, 1);
});

test("reads a condition as an object", () => {
  assert.deepEqual(parseCondition("ax = 1f"), { subject: "AX", comparison: "=", value: 0x1f, size: null });
  const names = [{ name: "lamps", address: 0x8000 }];
  assert.deepEqual(parseCondition("word Lamps > 10", names), { subject: 0x8000, comparison: ">", value: 0x10, size: 2 });
  assert.deepEqual(parseCondition("0742:0100 <> 5"), { subject: START, comparison: "<>", value: 5, size: 1 });
  assert.throws(() => parseCondition("qx = 1"), /qx/);
  const pc = running(0xeb, 0xfe);
  const condition = parseCondition("word 0742:0100 = 1");
  pc.breakpoints = [{ address: START, condition }];
  assert.deepEqual(pc.breakpoints[0].condition, condition);
});

test("registers are read and changed by name, and all together", () => {
  const pc = running(0xeb, 0xfe);
  pc.setRegister("eax", 0x12345678);
  pc.setRegister("al", 0xff);
  assert.equal(pc.register("AX"), 0x56ff);
  pc.setRegister("zf", 1);
  assert.equal(pc.cpu.flags.zero, true);
  pc.change({ cpu: { ebx: 7, flags: { carry: true }, segments: { es: { selector: 0xb800, base: 0xb8000 } } } });
  assert.deepEqual([pc.register("bx"), pc.register("cf"), pc.register("es")], [7, 1, 0xb800]);
  assert.throws(() => pc.register("qx"), /qx/);
  assert.throws(() => pc.change({ cpu: { eax: -1 } }), /cpu/);
  assert.throws(() => pc.change({ cpu: { ax: 1 } }), /no "ax"/);
  assert.throws(() => pc.change({ vic: {} }), /no "vic"/);
});

test("every part survives a round trip", () => {
  const pc = keeper();
  pc.press("left");
  pc.run(3_000_000);
  for (const name of PARTS) {
    const before = pc[name];
    pc.change({ [name]: before });
    assert.deepEqual(pc[name], before, name);
  }
  const copy = pc.clone();
  copy.run(1_000_000);
  pc.run(1_000_000);
  assert.deepEqual(pc.cpu, copy.cpu);
});
const PARTS = ["cpu", "video", "timer", "interrupts", "keyboard"];

const types = readFileSync(new URL("emu6502_wasm_pc.d.ts", pkg), "utf8");
/** The fields that the type definitions give something, without those it has from another. */
const fields = (name) => {
  const body = types.match(new RegExp(`interface ${name} (?:extends \\w+ )?\\{([^}]*)\\}`))[1];
  return [...body.matchAll(/^\s*(\w+)\??:/gm)].map((match) => match[1]).sort();
};

test("the processor's pages and tables can be read and changed", () => {
  const pc = running(...WRITER);
  assert.deepEqual(pc.cpu.pages, []);
  assert.equal(pc.cpu.segments.ds.rights, 0x93);
  const task = { selector: 0x28, base: 0x1000, limit: 0x67, rights: 0x8b };
  const pages = [{ linear: 0x3f0001, physical: 0x5000 }, { linear: 0x3f1047, physical: 0x6000 }];
  pc.change({ cpu: { task, pages } });
  assert.deepEqual([pc.cpu.task, pc.cpu.pages], [task, pages]);
});

test("the type definitions list every field", () => {
  const pc = running(...WRITER);
  pc.change({ cpu: { pages: [{ linear: 0x3f0001, physical: 0x5000 }] } });
  const ahead = pc.lookAhead();
  pc.breakpoints = [{ address: 1, condition: "ax = 1" }, { when: "asked" }];
  const { hit } = pc.run(1000);
  pc.breakpoints = [pc.breakpoints[0]];
  pc.run(1000);
  const shapes = {
    CpuState: pc.cpu, FlagsState: pc.cpu.flags, SegmentState: pc.cpu.segments.cs, TableState: pc.cpu.segment_table,
    PageState: pc.cpu.pages[0],
    VideoState: pc.video, ChosenState: pc.video.chosen, TimerState: pc.timer, ChannelState: pc.timer.channels[0],
    InterruptsState: pc.interrupts, KeyboardState: pc.keyboard,
    PcState: Object.fromEntries(PARTS.map((name) => [name, true])),
    Line: pc.disassemble(START, 1)[0], Ahead: ahead, RequestState: hit.request, Asked: pc.asked[0],
    DosFile: pc.files[0], Stopped: pc.stopped, Breakpoint: pc.breakpoints[0], Condition: pc.breakpoints[0].condition,
    Hit: hit, DosProgram: dosPrograms()[0],
  };
  for (const [name, value] of Object.entries(shapes)) assert.deepEqual(fields(name), Object.keys(value).sort(), name);
  const keys = types.split("type KeyName =")[1].split(/;\n/)[0].matchAll(/"((?:\\.|[^"\\])+)"/g);
  assert.deepEqual([...keys].map(([text]) => JSON.parse(text)).sort(), keyNames().sort());
  const calling = running(0xe8, 0, 0); // CALL to the next instruction
  calling.stepInstruction();
  assert.deepEqual(fields("Call"), Object.keys(calling.calls[0]).sort());
  assert.deepEqual([calling.calls[0].from, calling.calls[0].to, calling.calls[0].kind], [START, START + 3, "near"]);
  assert.equal(calling.calls[0].stack - calling.calls[0].frame, 2);
});

test("keys go down and up, and text is typed", () => {
  // MOV AH,0; INT 16; MOV [0300],AL; JMP back
  const pc = running(0xb4, 0x00, 0xcd, 0x16, 0xa2, 0x00, 0x03, 0xeb, 0xf7);
  // Someone may press a key at any time, so it only waits.
  assert.equal(pc.run(100_000).stop, "cycles");
  assert.ok(keyNames().includes("shift"));
  pc.press("shift");
  pc.press("a");
  pc.run(200_000);
  assert.equal(pc.peek(0x7720), 0x41);
  assert.deepEqual(pc.keyboard.held, ["shift", "a"]);
  pc.releaseAllKeys();
  assert.deepEqual(pc.keyboard.held, []);
  pc.typeText("xyz");
  pc.run(200_000);
  assert.equal(pc.peek(0x7720), 0x7a);
  assert.throws(() => pc.press("any key"), /any key/);
  assert.deepEqual(keyForCharacter("?"), { key: "/", shift: true });
  assert.equal(keyForCharacter("é"), undefined);
});

test("without anyone at the keys, a program that wants one says so", () => {
  const pc = running(0xb4, 0x08, 0xcd, 0x21); // MOV AH,8; INT 21
  pc.change({ keyboard: { is_live: false } });
  assert.equal(pc.run(100_000).stop, "waiting");
  pc.typeText("q");
  pc.runTo(START + 4, 1000);
  assert.equal(pc.register("al"), 0x71);
});

test("reads and writes memory, ports and the screen", () => {
  const pc = running(0xeb, 0xfe);
  pc.poke(0xb8000, 0x48);
  assert.equal(pc.peek(0xb8000), 0x48);
  assert.ok(pc.text()[0].startsWith("H"));
  pc.busWrite(0xf0000, 0);
  assert.equal(pc.peek(0xf0000), 0xcf); // the BIOS keeps what it has
  assert.equal(pc.busRead(0xf0000), 0xcf);
  pc.output(0x388, 4);
  assert.match(pc.missingHardware().join(), /sound card.*388/i);
  assert.equal(pc.input(0x388), 0xff);
  const size = [pc.width, pc.height];
  assert.deepEqual(size, [720, 400]);
  assert.equal(pc.peekRange(0x7ffffe, 4).length, 4);
});

test("the speed changes what a second is, not the time in the PC", () => {
  const pc = running(0xeb, 0xfe);
  pc.run(pc.cyclesPerSecond);
  assert.equal(pc.ticks, pc.cpu.ticks);
  const before = pc.now;
  pc.cyclesPerSecond = 300_000;
  assert.equal(pc.cyclesPerSecond, 300_000);
  assert.equal(pc.now, before);
  // The first is what is left of one that had begun.
  pc.runFrame();
  const { cycles } = pc.runFrame();
  assert.ok(Math.abs(cycles - 300_000 / 70) < 20, `${cycles}`);
});

test("stays in the picture's time", () => {
  const pc = keeper();
  pc.run(pc.cyclesPerSecond);
  let cycles = 0;
  for (let frame = 0; frame < 70; frame++) cycles += pc.runFrame().cycles;
  assert.ok(Math.abs(cycles / pc.cyclesPerSecond - 1) < 0.01, `${cycles}`);
});

test("goes back past a file and a picture", () => {
  const pc = running(...WRITER);
  const moments = [];
  while (pc.stopped === null) {
    moments.push([pc.cpu, pc.files, pc.asked]);
    pc.stepInstruction();
  }
  assert.equal(pc.back(1000), moments.length - 1);
  assert.deepEqual([pc.cpu, pc.files, pc.asked], moments[0]);
  assert.equal(pc.back(), 0);
  pc.mostCopies = 0;
  pc.run(3);
  assert.equal(pc.canGoBack, false);
});

test("changing anything counts when going back", () => {
  const pc = running(0x40, 0x40, 0x40, 0xeb, 0xfe); // INC AX three times
  pc.setRegister("ax", 0);
  pc.stepInstruction();
  pc.setRegister("ax", 0x100);
  pc.stepInstruction();
  pc.stepInstruction();
  pc.back();
  assert.equal(pc.register("ax"), 0x101);
});

test("says what a file is that it can't run, and keeps the one it has", () => {
  const pc = running(0xeb, 0xfe);
  const windows = new Uint8Array(0x100);
  windows.set(bytes("MZ"));
  windows[0x3c] = 0x80;
  windows.set(bytes("PE"), 0x80);
  assert.throws(() => pc.load("GAME.EXE", windows), /needs Windows/);
  assert.throws(() => pc.load("EMPTY.COM", new Uint8Array()), /empty/);
  assert.throws(() => pc.load("a long name.exe", bytes("x")), /a long name\.exe/);
  assert.throws(() => pc.addFile("a long name.txt", bytes("x")), /a long name\.txt/);
  assert.equal(pc.currentInstruction(), START);
  assert.equal(pc.run(10).stop, "cycles");
  assert.equal(dosName("level1.dat"), "LEVEL1.DAT");
  assert.equal(dosName("level one.dat"), undefined);
  const extended = new Uint8Array(256);
  extended.set(bytes("MZ"));
  extended[0x3c] = 0x80;
  extended.set(bytes("LE"), 0x80);
  assert.deepEqual([is32Bit(extended), is32Bit(bundled("KEEPER.EXE").file)], [true, false]);
});

test("gives a program its arguments, and says what it printed", () => {
  const pc = new Pc();
  pc.addFile("text.txt", bytes("one two\r\nthree\r\n"));
  const { start, segment, length } = pc.load("COUNT.EXE", bundled("COUNT.EXE").file, "text.txt");
  assert.ok(start >= segment * 16 && length > 0);
  pc.run(1_000_000);
  assert.equal(pc.stopped.reason, "finished");
  assert.match(pc.printed, /3/);
  assert.match(pc.text().join("\n"), /3/);
});

test("says which instructions just ran, and after going back too", () => {
  const pc = running(...WRITER);
  assert.deepEqual(pc.recentInstructions(3), []);
  for (let step = 0; step < 3; step++) pc.stepInstruction();
  const ran = pc.recentInstructions(2);
  assert.deepEqual(ran.map(({ address }) => address), [START + 2, START + 4]);
  assert.deepEqual(ran[1], pc.disassemble(START + 4, 1)[0]);
  pc.back();
  assert.deepEqual(pc.recentInstructions(9).map(({ address }) => address), [START, START + 2]);
});

test("code is read in the segment that it runs in", () => {
  const pc = running(0xe9, 0x00, 0x00, 0x90); // JMP to the next one
  const [jump, nop] = pc.disassemble(START, 2);
  assert.deepEqual([jump.segment, jump.text], [0x742, "JMP 0103"]);
  assert.equal(nop.address, START + 3);
  assert.equal(pc.disassemble(START, 1, 0x752)[0].text, "JMP 0003");
  assert.equal(pc.disassemble(0xf0021, 1)[0].segment, 0xf002);
});

test("reads the code around a place", () => {
  // MOV AX,1234; JMP 0100; and a byte that looks like the start of a longer one before INC AX
  const pc = running(0xb8, 0x34, 0x12, 0xeb, 0xfb, 0xea, 0x40, 0xc3);
  const lines = pc.codeAround(START + 3, 1, 3, undefined, [START, START + 6]);
  assert.deepEqual(lines.map(({ address, text, is_code }) => [address - START, text, is_code]), [
    [0, "MOV AX,1234", true], [3, "JMP 0100", true], [5, "", false], [6, "INC AX", true],
  ]);
  assert.deepEqual(lines.map(({ target }) => target), [null, START, null, null]);
  assert.deepEqual([...lines[2].bytes], [0xea]);
  assert.deepEqual(pc.codeAround(2 ** 32 - 1, 5, 5), []);
  assert.deepEqual(fields("CodeLine").sort(), [...Object.keys(lines[0]).filter((name) => !["address", "segment", "bytes", "text"].includes(name))].sort());
  // CALL 0752:0000; and a jump too far for any.
  const far = running(0x9a, 0x00, 0x00, 0x52, 0x07, 0x66, 0xe9, 0x00, 0x00, 0x01, 0x00);
  assert.deepEqual(far.codeAround(START, 0, 2).map(({ target, target_segment }) => [target, target_segment]), [[0x7520, 0x752], [null, null]]);
  assert.deepEqual(pc.codeAround(START, 2 ** 32 - 1, 0, 0x742).length > 50, true);
});

test("no single edit can crash the PC", () => {
  const values = [null, undefined, "x", -1, 1.5, NaN, 2 ** 40, [], {}, true];
  const edit = (object, path) => {
    for (const key of Object.keys(object)) {
      for (const value of values) {
        const change = [...path, key].reduceRight((inner, name) => ({ [name]: inner }), value);
        const pc = keeper();
        try {
          pc.change(change);
        } catch (error) {
          assert.ok(error instanceof Error && !(error instanceof WebAssembly.RuntimeError), `${path}.${key}: ${error}`);
        }
        pc.run(20_000);
        pc.wholePicture();
        pc.free();
      }
    }
  };
  const pc = keeper();
  for (const name of PARTS) edit(pc[name], [name]);
  edit(pc.video.chosen, ["video", "chosen"]);
});

test("runs far faster than it has to", () => {
  const pc = keeper();
  // Those that run CI can't keep up with a 486, and nor do they have to. This is a 386's speed.
  if (process.env.CI) pc.cyclesPerSecond = 5_000_000;
  const started = performance.now();
  for (let frame = 0; frame < 70; frame++) {
    pc.runFrame();
    pc.wholePicture();
  }
  const seconds = (performance.now() - started) / 1000;
  assert.ok(seconds < 1, `a second of its time took ${seconds}`);
});

test("names what a breakpoint for requests waits for", () => {
  assert.equal(requestName(0x21, 0x3d), "DOS 3D (open a file)");
  assert.equal(requestName(0x21), "anything it asks of DOS");
  assert.match(requestName(0x10), /^INT 10 \(/);
  assert.equal(requestName(), "anything it asks of DOS or the BIOS");
});
