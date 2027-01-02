// The JavaScript API, tested from JavaScript. Build it first:
//
//   wasm-pack build crates/wasm --target web
//   node --test crates/wasm/tests/api.test.mjs

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { C64, checkName, initSync, keyForCharacter, palette, parseCondition, programs, readNotes, writeNotes } from "../pkg/emu6502_wasm.js";

const pkg = new URL("../pkg/", import.meta.url);
const { memory } = initSync({ module: readFileSync(new URL("emu6502_wasm_bg.wasm", pkg)) });

const NO_ROMS = { kernal: null, basic: null, characters: null };
const CYCLES_PER_FRAME = 63 * 312;

/** A C64 with no system software, running a program at $C000. */
function running(...program) {
  const c64 = new C64(NO_ROMS);
  c64.loadProgram(new Uint8Array([0x00, 0xc0, ...program]));
  return c64;
}

/** One of the bundled programs, by its id. */
function bundled(id) {
  return programs().find((program) => program.id === id);
}

/** Everything about a machine, for comparing. */
function everything(c64) {
  const parts = {};
  for (const name of PARTS) parts[name] = c64[name];
  return parts;
}
const PARTS = [
  "cpu", "ram", "color_memory", "port", "vic", "sid", "cia1", "cia2",
  "keyboard", "joystick1", "joystick2", "roms", "instruction", "sound", "activity",
];

test("starts up to the prompt with the bundled ROMs", () => {
  const c64 = new C64();
  assert.equal(c64.waitForPrompt(), true);
  assert.ok(c64.text().some((row) => row.startsWith("READY.")));
});

test("lists the bundled programs with their labels, and runs one", () => {
  const game = bundled("pellet-eater");
  assert.equal(game.name, "Pellet Eater");
  assert.ok(game.suggestions.includes("poke lives 9"));
  assert.equal(game.controls, "joystick");
  assert.equal(bundled("basic").controls, "keyboard");
  const lives = game.labels.find((label) => label.name === "lives").address;

  const c64 = new C64();
  assert.equal(c64.loadProgram(game.file), 0x0810);
  for (let i = 0; i < 100; i++) c64.runFrame();
  assert.equal(c64.peek(lives), 3);
});

test("shows the same sprite twice in a picture, as Koi Pond does", () => {
  const c64 = new C64();
  c64.loadProgram(bundled("koi-pond").file);
  for (let i = 0; i < 100; i++) c64.runFrame();
  const koi = c64.spritesInPicture().filter(({ number }) => number >= 2);
  assert.equal(koi.length, 12);
  for (let number = 2; number < 8; number++) {
    const [upper, lower] = koi.filter((it) => it.number === number);
    assert.ok(upper.behind && lower.behind);
    assert.ok(upper.line + 21 < lower.line);
  }
});

test("reads a chip as a plain object with Rust's names", () => {
  const timer = new C64().cia1.timer_a;
  assert.equal(Object.getPrototypeOf(timer), Object.prototype);
  assert.deepEqual(Object.keys(timer), [
    "counter", "latch", "control", "feeding", "counting", "loading",
    "was_one_shot", "toggle", "pulse",
  ]);
});

test("every part survives a round trip", () => {
  const c64 = new C64();
  c64.loadProgram(bundled("pellet-eater").file);
  c64.run(1_234_567);
  const before = everything(c64);
  for (const name of PARTS) c64.change({ [name]: before[name] });
  assert.deepEqual(everything(c64), before);
});

test("the type definitions list every field", () => {
  const types = readFileSync(new URL("emu6502_wasm.d.ts", pkg), "utf8");
  const fields = (name) => {
    const body = types.match(new RegExp(`interface ${name} \\{([^}]*)\\}`))[1];
    return [...body.matchAll(/^\s*(\w+)\??:/gm)].map((match) => match[1]).sort();
  };
  const c64 = running(0xea);
  const cycle = c64.tick();
  const { cpu, port, vic, sid, cia1, keyboard, joystick1, roms, sound, activity } = c64;
  const shapes = {
    CpuState: cpu, FlagsState: cpu.flags, CurrentState: cpu.current, OpcodeState: cpu.current.opcode,
    PortState: port, VicState: vic, CellState: vic.drawing, SidState: sid,
    SidVoiceState: sid.voices[0], EnvelopeState: sid.voices[0].envelope,
    SidNoteState: c64.notes[0], RegisterWrite: humming().sid.writes[0],
    SoundState: sound, ChipFilterState: sound.chip_filter,
    CiaState: cia1, TimerState: cia1.timer_a, ClockState: cia1.clock, TimeState: cia1.clock.time,
    SpriteState: vic.sprites[0], LineCycle: vic.line_cycles[0], VideoRead: vic.line_cycles[0].first,
    SpriteShown: withSprites().vic.last_sprites_shown[0], KeyboardState: keyboard, JoystickState: joystick1, RomFiles: roms,
    ActivityState: activity, BusCycle: cycle,
    Line: c64.disassemble(0xc000, 1)[0], Ahead: c64.lookAhead(),
    C64State: Object.fromEntries(PARTS.map((name) => [name, true])),
  };
  for (const [name, value] of Object.entries(shapes)) {
    assert.deepEqual(fields(name), Object.keys(value).sort(), name);
  }
});

test("no two type definitions share a name", () => {
  const types = readFileSync(new URL("emu6502_wasm.d.ts", pkg), "utf8");
  const names = [...types.matchAll(/^export (?:interface|type|class) (\w+)/gm)].map((match) => match[1]);
  assert.deepEqual(names.filter((name, at) => names.indexOf(name) !== at), []);
});

test("changes a register partway through an instruction", () => {
  const c64 = running(0x8d, 0x00, 0x20); // STA $2000
  c64.tick();
  c64.tick();
  c64.change({ cpu: { a: 5 } });
  c64.stepInstruction();
  assert.equal(c64.peek(0x2000), 5);
});

test("changes nested values and leaves the rest alone", () => {
  const c64 = new C64();
  const before = c64.cpu;
  c64.change({ cpu: { flags: { carry: true } }, cia2: { timer_b: { counter: 1234 } } });
  assert.deepEqual(c64.cpu, { ...before, flags: { ...before.flags, carry: true } });
  assert.equal(c64.cia2.timer_b.counter, 1234);
  c64.change({ cia1: { clock: { frozen: { tenths: 1, seconds: 2, minutes: 3, hours: 4 } } } });
  assert.equal(c64.cia1.clock.frozen.minutes, 3);
  c64.change({ cia1: { clock: { frozen: null } } });
  assert.equal(c64.cia1.clock.frozen, null);
});

test("says what the next instruction will do", () => {
  const c64 = running(0xa9, 0x05, 0x10, 0x02); // LDA #$05, then BPL
  const { instruction, interrupt, cycles, cpu, takes_branch } = c64.lookAhead();
  assert.deepEqual([instruction.text, interrupt, takes_branch], ["LDA #$05", null, null]);
  assert.deepEqual(cycles.map(({ address, value, purpose }) => [address, value, purpose]), [
    [0xc000, 0xa9, "fetch opcode"], [0xc001, 0x05, "read value"],
  ]);
  assert.deepEqual([cpu.a, c64.cpu.a], [5, 0]);

  c64.stepInstruction();
  assert.deepEqual(c64.cpu, cpu);
  assert.equal(c64.lookAhead().takes_branch, true);
  c64.tick();
  assert.equal(c64.lookAhead().cycles.length, 2, "what is left of it");
});

test("the current opcode can be swapped by its byte", () => {
  const c64 = new C64();
  c64.change({ cpu: { current: { opcode: { byte: 0xa9 } } } });
  assert.deepEqual(c64.cpu.current.opcode, {
    byte: 0xa9, mnemonic: "LDA", mode: "Immediate", undocumented: false,
  });
});

test("a change that makes no sense is refused whole", () => {
  const c64 = new C64();
  assert.throws(() => c64.change({ cpu: { a: 1, q: 2 } }), /cpu has no "q"/);
  assert.throws(() => c64.change({ gpu: {} }), /the C64 has no "gpu"/);
  assert.throws(() => c64.change({ cpu: { a: 1 }, vic: { line: -1 } }), /vic: .*-1/);
  assert.throws(() => c64.change({ cpu: { x: 256 } }), /cpu: .*256/);
  assert.throws(() => c64.change({ ram: new Uint8Array(5) }), /ram: .*65536/);
  assert.throws(() => c64.change({ activity: { reads: new Uint32Array(5) } }), /activity: .*65536/);
  assert.throws(() => c64.change({ vic: { picture: new Uint8Array(5) } }), /vic: .*104448/);
  assert.throws(() => c64.change({ cpu: 7 }), /cpu: expected an object/);
  assert.throws(() => c64.change(7), /expected an object/);
  assert.equal(c64.cpu.a, 0);
});

test("looking changes nothing", () => {
  const c64 = new C64();
  c64.loadProgram(bundled("pellet-eater").file);
  c64.run(500_000);
  const before = everything(c64);
  for (let address = 0; address < 0x10000; address++) c64.peek(address);
  c64.peekRange(0, 0x10000);
  c64.disassemble(0, 500);
  c64.text();
  c64.livePicture();
  c64.wholePicture();
  c64.regions();
  c64.recentCycles(100);
  c64.currentInstruction();
  c64.nextAccess();
  c64.lookAhead();
  c64.missingHardware();
  assert.deepEqual(everything(c64), before);
});

test("memory: poke is direct, bus access has side effects", () => {
  const c64 = running(0xea);
  c64.poke(0x2000, 7);
  assert.deepEqual([...c64.peekRange(0x1fff, 3)], [0, 7, 0]);
  assert.deepEqual([...c64.peekRange(0xffff, 2)], [c64.peek(0xffff), c64.peek(0)]);
  c64.busWrite(0xd020, 1);
  assert.equal(c64.busRead(0xd020) & 0x0f, 1);
  assert.equal(c64.vic.registers[0x20], 1);

  c64.writeRam(0xd020, new Uint8Array([9])); // underneath the chip
  assert.equal(c64.ram[0xd020], 9);
  assert.equal(c64.peek(0xd020) & 0x0f, 1);
  assert.throws(() => c64.writeRam(0xffff, new Uint8Array(2)), /past the end of memory/);
});

test("runs for a number of cycles", () => {
  const c64 = running(0x4c, 0x00, 0xc0);
  assert.deepEqual(c64.run(1000), { cycles: 1000, stop: "cycles" });
  assert.equal(c64.cpu.cycles, 1000);
  assert.deepEqual(c64.run(0), { cycles: 0, stop: "cycles" });
});

test("stops at a breakpoint, before its first instruction", () => {
  const game = bundled("pellet-eater");
  const { address } = game.labels.find((label) => label.name === "draw_column");
  const c64 = new C64();
  c64.loadProgram(game.file);
  c64.breakpoints = new Uint16Array([address]);
  assert.deepEqual(c64.breakpoints, [
    { first: address, last: address, when: "run", bank: null, condition: null, enabled: true, hits: 0 },
  ]);
  const result = c64.run(1_000_000);
  assert.equal(result.stop, "breakpoint");
  assert.deepEqual(result.hit, { breakpoint: 0, address, from: null, to: null, by: null });
  assert.equal(c64.breakpoints[0].hits, 1);
  assert.ok(result.cycles < 1_000_000);
  assert.equal(c64.cpu.pc, address);
  assert.equal(c64.nextInstruction(), address);
  // Running again moves on from it.
  assert.ok(c64.run(1_000_000).cycles > 1);
});

test("steps by instruction and by frame", () => {
  const c64 = running(0xee, 0x00, 0x20, 0x4c, 0x00, 0xc0); // INC $2000, JMP
  assert.deepEqual(c64.stepInstruction(), { cycles: 6, stop: "instruction" });
  assert.equal(c64.runFrame().stop, "frame");
  assert.deepEqual(c64.runFrame(), { cycles: CYCLES_PER_FRAME, stop: "frame" });
  c64.breakpoints = new Uint16Array([0xc000]);
  assert.equal(c64.runFrame().stop, "breakpoint");
});

// $C000: INC $2000, JSR $C009, JMP $C000. At $C009: LDX $2000, RTS.
const CALLING = [0xee, 0, 0x20, 0x20, 9, 0xc0, 0x4c, 0, 0xc0, 0xae, 0, 0x20, 0x60];

test("pauses when a byte is read, written or changed", () => {
  const c64 = running(...CALLING);
  c64.poke(0x2000, 5);
  c64.breakpoints = [{ address: 0x2000, when: "changed" }, { first: 0x1f00, last: 0x20ff, when: "read", enabled: false }];
  assert.deepEqual(c64.run(100), {
    cycles: 6, stop: "breakpoint", hit: { breakpoint: 0, address: 0x2000, from: 5, to: 6, by: 0xc000 },
  });
  c64.breakpoints = c64.breakpoints.map((it) => ({ ...it, enabled: !it.enabled }));
  assert.deepEqual(c64.run(100).hit, { breakpoint: 1, address: 0x2000, from: 6, to: 6, by: 0xc009 });
});

test("pauses only if a condition holds", () => {
  const c64 = running(...CALLING);
  c64.breakpoints = [{ address: 0xc00c, condition: "x = a" }];
  const condition = { subject: "x", comparison: "=", value: 10 };
  assert.deepEqual(c64.breakpoints[0].condition, condition);
  assert.equal(c64.run(10_000).stop, "breakpoint");
  assert.equal(c64.cpu.x, 10);

  assert.deepEqual(parseCondition("X = A"), condition);
  const lives = { subject: 10, comparison: "<", value: 2 };
  assert.deepEqual(parseCondition("lives < 2", [{ name: "lives", address: 10 }]), lives);
  assert.throws(() => parseCondition("lives < 2"), /'lives' is not a register, a flag or an address/);
});

test("a place inside a routine doesn't start one", () => {
  const c64 = running(...CALLING);
  c64.findCode();
  const routines = c64.routines();
  c64.knownPlaces = [0xc006];
  c64.findCode();
  assert.deepEqual(c64.routines(), routines);
  assert.deepEqual([...c64.knownPlaces], [0xc006]);
});

test("reads and writes names and comments", () => {
  const text = "0049 raider_spot 12 ; which turnip\n10F3 move_raider code\n3:8123 ; the last one\n";
  const notes = readNotes(text);
  assert.deepEqual(notes, [
    { address: 0x49, name: "raider_spot", code: false, size: 12, comment: "which turnip" },
    { address: 0x10f3, name: "move_raider", code: true, comment: "" },
    { address: 0x8123, bank: 3, name: "", comment: "the last one" },
  ]);
  assert.equal(writeNotes(notes), text);
  // The names of a program are the same, without comments.
  const { labels } = programs()[0];
  assert.deepEqual(readNotes(writeNotes(labels)).map(({ comment, ...label }) => label), labels.map(plain));
  assert.throws(() => readNotes("0049 raider spot"), /^Error: line 1: 'spot' should be code/);

  assert.equal(checkName("raider_spot"), undefined);
  assert.equal(checkName("2nd"), "'2nd' has to start with a letter or an underscore");
});

/** A variable says that it isn't code. */
const plain = (label) => (label.size === undefined ? label : { ...label, code: false });

test("a breakpoint that makes no sense changes nothing", () => {
  const c64 = running(...CALLING);
  c64.breakpoints = [0xc000];
  const before = c64.breakpoints;
  for (const wrong of [
    [70_000], [{ when: "run" }], [{ address: 1, when: "eaten" }], [{ address: 1, wen: "read" }],
    [{ first: 5, last: 4 }], [{ address: 1, condition: "x" }], [0xc003, "c006"], 7,
  ]) {
    assert.throws(() => (c64.breakpoints = wrong), Error, JSON.stringify(wrong));
    assert.deepEqual(c64.breakpoints, before);
  }
});

test("steps over and out of routines, and lists the calls", () => {
  const c64 = running(...CALLING);
  assert.equal(c64.stepOut(100), undefined, "nothing called this");
  assert.equal(c64.runTo(0xc003, 100).stop, "arrived");
  assert.deepEqual(c64.stepOver(100), { cycles: 16, stop: "arrived" });
  assert.equal(c64.nextInstruction(), 0xc006);

  c64.runTo(0xc00c, 100);
  assert.deepEqual(c64.calls, [{ from: 0xc003, to: 0xc009, sp: c64.calls[0].sp, kind: "subroutine" }]);
  assert.equal(c64.stepOut(100).stop, "arrived");
  assert.equal(c64.nextInstruction(), 0xc006);
  assert.deepEqual(c64.calls, []);
});

test("a step that takes long can go on, or be given up", () => {
  const c64 = running(...CALLING);
  c64.runTo(0xc003, 100);
  assert.equal(c64.stepOver(4).stop, "cycles");
  assert.deepEqual(c64.goal, { kind: "over", address: 0xc006 });
  assert.equal(c64.run(100).stop, "arrived");
  assert.equal(c64.goal, null);

  c64.runTo(0xd000, 4);
  assert.deepEqual(c64.goal, { kind: "address", address: 0xd000 });
  c64.forgetGoal();
  assert.equal(c64.goal, null);
  assert.deepEqual(c64.run(100), { cycles: 100, stop: "cycles" });
});

test("a copy has its own breakpoints and calls", () => {
  const c64 = running(...CALLING);
  c64.breakpoints = [0xc009];
  c64.run(100);
  const copy = c64.clone();
  c64.breakpoints = [];
  assert.equal(copy.breakpoints.length, 1);
  assert.deepEqual(copy.calls, c64.calls);
  copy.stepOut(100);
  assert.equal(copy.nextInstruction(), 0xc006);
  assert.equal(c64.calls.length, 1);
});

/** All of it but the counts, which going back leaves alone. */
const moment = (c64) => {
  const { activity, ...rest } = everything(c64);
  return { ...rest, recent: activity.recent, calls: c64.calls };
};

test("goes back one instruction at a time, and several at once", () => {
  const c64 = running(...CALLING);
  assert.equal(c64.canGoBack, false);
  assert.equal(c64.back(), 0);
  const moments = [moment(c64)];
  for (let step = 0; step < 20; step++) {
    assert.equal(c64.canGoBack, step > 0);
    c64.stepInstruction();
    moments.push(moment(c64));
  }
  const reads = c64.reads();
  assert.equal(c64.back(), 1);
  assert.deepEqual(moment(c64), moments[19]);
  assert.equal(c64.back(9), 9);
  assert.deepEqual(moment(c64), moments[10]);
  assert.deepEqual(c64.reads(), reads);
  c64.stepInstruction();
  assert.deepEqual(moment(c64), moments[11]);
  assert.equal(c64.back(1000), 11);
  assert.deepEqual(moment(c64), moments[0]);
  assert.equal(c64.canGoBack, false);
});

test("goes back past keys and changes, however they were made", () => {
  const c64 = running(...CALLING);
  for (const touch of [
    () => c64.press("A"),
    () => c64.release("A"),
    () => c64.change({ joystick2: { fire: true } }),
    () => c64.poke(0x2000, 7),
    () => c64.busWrite(0xd020, 2),
    () => c64.writeRam(0x2001, new Uint8Array([1, 2])),
    () => c64.jumpTo(0xc000),
    () => c64.busRead(0xdc0d),
    () => c64.releaseAllKeys(),
    () => c64.reset(),
  ]) {
    c64.stepInstruction();
    const before = moment(c64);
    c64.stepInstruction();
    touch();
    const after = moment(c64);
    c64.stepInstruction();
    c64.stepInstruction();
    const end = moment(c64);
    assert.equal(c64.back(2), 2);
    assert.deepEqual(moment(c64), after, String(touch));
    assert.equal(c64.back(), 1);
    assert.deepEqual(moment(c64), before, String(touch));
    c64.stepInstruction();
    touch();
    c64.stepInstruction();
    c64.stepInstruction();
    assert.deepEqual(moment(c64), end, String(touch));
  }
});

test("shows the picture of the moment it went back to", () => {
  const c64 = new C64();
  c64.loadProgram(bundled("pellet-eater").file);
  c64.run(1_500_000);
  c64.runFrame();
  c64.stepInstruction();
  const [live, whole] = [c64.livePicture(), c64.wholePicture()];
  for (let step = 0; step < 3; step++) c64.stepInstruction();
  assert.equal(c64.back(3), 3);
  assert.deepEqual(c64.livePicture(), live);
  assert.deepEqual(c64.wholePicture(), whole);
  // Without a whole picture on the way there, it is the picture as it is.
  c64.press("A");
  c64.run(100);
  c64.back();
  assert.deepEqual(c64.wholePicture(), c64.livePicture());
});

test("keeps as many copies as asked, or none", () => {
  const c64 = running(...CALLING);
  assert.equal(c64.mostCopies, 120);
  assert.equal(c64.cyclesPerCopy, c64.cyclesPerSecond);
  c64.mostCopies = 3;
  c64.cyclesPerCopy = 1000;
  c64.run(10_000);
  const { copies } = c64;
  assert.equal(copies.length, 3);
  assert.equal(copies[2] - copies[1], 1000);
  c64.mostCopies = 0;
  assert.equal(c64.canGoBack, false);
  c64.run(5000);
  assert.equal(c64.back(), 0);
  assert.equal(c64.copies.length, 0);
});

test("copies stay within their limit of memory", () => {
  const c64 = running(...CALLING);
  c64.cyclesPerCopy = 5000;
  const before = memory.buffer.byteLength;
  c64.run(200 * 5000);
  const full = memory.buffer.byteLength;
  assert.equal(c64.copies.length, 120);
  assert.ok(full - before < 30_000_000, `${full - before} bytes`);
  for (let key = 0; key < 500; key++) {
    if (key % 2) c64.release("A");
    else c64.press("A");
    c64.run(100);
  }
  assert.equal(c64.copies.length, 120);
  assert.equal(memory.buffer.byteLength, full);
});

test("starting something new forgets the past, and so does a copy", () => {
  const c64 = running(...CALLING);
  c64.run(100);
  const copy = c64.clone();
  assert.equal(copy.canGoBack, false);
  copy.stepInstruction();
  copy.stepInstruction();
  assert.ok(copy.back(100) <= 2);
  c64.loadProgram(bundled("pellet-eater").file);
  assert.equal(c64.canGoBack, false);
});

test("tells code from data, and learns from what runs", () => {
  // JSR C009; JMP (C007); C006: data; C007: an address; C009: RTS; C00A: INX; JMP to the start.
  const c64 = running(0x20, 0x09, 0xc0, 0x6c, 0x07, 0xc0, 0xff, 0x0a, 0xc0, 0x60, 0xe8, 0x4c, 0x00, 0xc0);
  assert.deepEqual([...c64.knownCode], [0xc000]);
  const found = () => [...c64.findCode().slice(0xc000, 0xc00e)];
  assert.deepEqual(found(), [1, 2, 2, 1, 2, 2, 0, 0, 0, 1, 0, 0, 0, 0]);
  assert.equal(c64.findCode().length, 0x10000);
  c64.run(200);
  assert.deepEqual(found(), [1, 2, 2, 1, 2, 2, 0, 0, 0, 1, 1, 1, 2, 2]);
  assert.deepEqual([...c64.ranCode], [0xc000, 0xc003, 0xc009, 0xc00a, 0xc00b]);

  c64.jumpTo(0xc000);
  c64.knownCode = [0xc000];
  c64.ranCode = [];
  assert.deepEqual(found(), [1, 2, 2, 1, 2, 2, 0, 0, 0, 1, 0, 0, 0, 0]);
  c64.knownCode = new Set([0xc00a]);
  c64.ranCode = [0xc006];
  assert.deepEqual(found().slice(6), [1, 2, 2, 1, 1, 1, 2, 2]);
  c64.ranCode = [];
  c64.knownData = [0xc00b];
  assert.deepEqual([...c64.knownData], [0xc00b]);
  assert.deepEqual(found().slice(9), [1, 1, 0, 0, 0]);
  assert.throws(() => (c64.knownCode = [0x10000]), /addresses from 0 to 65535/);
  assert.throws(() => (c64.ranCode = 5), /list of addresses/);
  assert.deepEqual([...c64.knownCode], [0xc00a]);
});

test("lists what uses an address", () => {
  // C000: JSR C00C; STA D020; INC D020; JMP C000; C00C: BNE C00C; LDA (FB),Y; RTS.
  const c64 = running(
    0x20, 0x0c, 0xc0, 0x8d, 0x20, 0xd0, 0xee, 0x20, 0xd0, 0x4c, 0x00, 0xc0, 0xd0, 0xfe, 0xb1, 0xfb, 0x60,
  );
  c64.findCode();
  assert.deepEqual(c64.uses(0xc00c), [
    { by: 0xc000, address: 0xc00c, kind: "call" },
    { by: 0xc00c, address: 0xc00c, kind: "branch" },
  ]);
  const mine = (uses) => uses.filter((it) => it.by >= 0xc000 && it.by < 0xc100);
  assert.deepEqual(mine(c64.uses(0xd020)).map((it) => it.kind), ["write", "change"]);
  assert.deepEqual(mine(c64.uses(0xc000)).map((it) => it.kind), ["jump"]);
  assert.deepEqual(mine(c64.uses(0xfa, 0xfb)), [{ by: 0xc00e, address: 0xfb, kind: "read" }]);
  // Without an address, all of them.
  assert.equal(mine(c64.uses()).length, 6);
});

test("divides a routine into blocks, and says how they join", () => {
  // C000: LDX #03; C002: DEX; BNE C002; BEQ C00B; JSR C00B; C00A: RTS; C00B: INC D020; JMP (0314)
  const c64 = running(
    0xa2, 0x03, 0xca, 0xd0, 0xfd, 0xf0, 0x04, 0x20, 0x0b, 0xc0, 0x60, 0xee, 0x20, 0xd0, 0x6c, 0x14, 0x03,
  );
  c64.findCode();
  const found = c64.blocks(0xc000);
  assert.deepEqual(found.map(({ start, lines }) => [start, lines.map((line) => line.text)]), [
    [0xc000, ["LDX #$03"]],
    [0xc002, ["DEX", "BNE $C002"]],
    [0xc005, ["BEQ $C00B"]],
    [0xc007, ["JSR $C00B", "RTS"]],
  ]);
  assert.deepEqual(found.map(({ ways }) => ways), [
    [{ to: 0xc002, kind: "on", leaves: false }],
    [{ to: 0xc002, kind: "taken", leaves: false }, { to: 0xc005, kind: "notTaken", leaves: false }],
    [{ to: 0xc00b, kind: "taken", leaves: true }, { to: 0xc007, kind: "notTaken", leaves: false }],
    [],
  ]);
  // The same lines as `disassemble` gives
  assert.deepEqual(found[1].lines[1], c64.disassemble(0xc003, 1)[0]);
  // No more than asked for, and something for any address
  assert.equal(c64.blocks(0xc000, 2).length, 2);
  assert.ok(c64.blocks(0x0400).length > 0);
  assert.ok([...c64.routines()].includes(0xc00b));
  assert.equal(c64.routineAt(0xc00e), 0xc00b);
});

test("gives the C64's colors", () => {
  assert.equal(palette().length, 16);
  assert.deepEqual([...palette()[1]], [255, 255, 255]);
});

test("says which of a program's names are code", () => {
  const game = bundled("pellet-eater");
  const isCode = (name) => game.labels.find((label) => label.name === name).code;
  assert.deepEqual(["draw_column", "lives", "pictures"].map(isCode), [true, false, false]);
});

test("says when the processor has locked up", () => {
  const c64 = running(0x02);
  assert.equal(c64.run(100).stop, "jammed");
  assert.equal(c64.stepInstruction().stop, "jammed");
  c64.jumpTo(0xc001);
  assert.equal(c64.cpu.pc, 0xc001);
  assert.equal(c64.nextInstruction(), 0xc001);
});

test("a cycle says what happened on the bus", () => {
  const c64 = running(0xa9, 0x05);
  assert.deepEqual(c64.nextAccess(), { address: 0xc000, write: null });
  assert.deepEqual(c64.tick(), {
    cycle: 0, address: 0xc000, value: 0xa9, is_write: false, stage: "FetchOpcode",
    stalled: false, is_opcode_fetch: true, other: null, purpose: "fetch opcode",
  });
  const second = c64.tick();
  assert.equal(second.purpose, "read value");
  assert.deepEqual(c64.recentCycles(1), [second]);
  assert.equal(c64.recentCycles(50).length, 2);
});

test("knows where the current instruction began", () => {
  const c64 = running(0xee, 0x00, 0x20, 0xea);
  assert.equal(c64.currentInstruction(), 0xc000);
  for (let cycle = 1; cycle < 6; cycle++) {
    c64.tick();
    assert.equal(c64.currentInstruction(), 0xc000, `after cycle ${cycle}`);
  }
  c64.tick();
  assert.equal(c64.currentInstruction(), 0xc003);
});

test("disassembles, wrapping at the end of memory", () => {
  const c64 = running(0xb1, 0x10, 0xd0, 0xfc, 0xa7, 0x10);
  const lines = c64.disassemble(0xc000, 3);
  assert.deepEqual(lines.map((line) => line.text), ["LDA ($10),Y", "BNE $C000", "LAX $10"]);
  assert.deepEqual([...lines[0].bytes], [0xb1, 0x10]);
  assert.deepEqual(lines.map((line) => line.address), [0xc000, 0xc002, 0xc004]);
  assert.deepEqual(lines.map((line) => line.undocumented), [false, false, true]);
  assert.equal(c64.disassemble(0xffff, 2).length, 2);
});

test("counts activity, which can be cleared", () => {
  const c64 = running(0xee, 0x00, 0x20, 0x4c, 0x00, 0xc0);
  c64.run(9 * 100);
  assert.equal(c64.reads()[0x2000], 100);
  assert.equal(c64.writes()[0x2000], 200);
  assert.equal(c64.fetches()[0xc000], 100);
  c64.clearCounts();
  assert.equal(c64.fetches()[0xc000], 0);
  assert.equal(c64.recentCycles(5).length, 5);
});

test("the last whole frame has none of the current one in it", () => {
  const c64 = running(0xee, 0x20, 0xd0, 0x4c, 0x00, 0xc0); // changes the border all the time
  c64.runFrame();
  c64.runFrame();
  const whole = c64.wholePicture();
  assert.ok(whole instanceof Uint8ClampedArray);
  assert.equal(whole.length, c64.width * c64.height * 4);
  assert.deepEqual(c64.livePicture(), whole);

  c64.run(150 * 63 + 30);
  assert.equal(c64.vic.line, 150);
  assert.deepEqual(c64.wholePicture(), whole);
  assert.notDeepEqual(c64.livePicture(), whole);
  assert.deepEqual(c64.beam(), { x: (c64.vic.cycle - 14) * 8, y: 150 - 16 });

  c64.runFrame();
  assert.notDeepEqual(c64.wholePicture(), whole);
});

test("the start-up screen counts as a whole frame", () => {
  const c64 = new C64();
  c64.loadProgram(bundled("pellet-eater").file);
  const colors = new Set(new Uint32Array(c64.wholePicture().buffer));
  assert.ok(colors.size > 1);
});

test("keys and joysticks reach the program", () => {
  const c64 = new C64();
  c64.waitForPrompt();
  c64.press("A");
  for (let i = 0; i < 4; i++) c64.runFrame();
  c64.release("A");
  for (let i = 0; i < 4; i++) c64.runFrame();
  assert.ok(c64.text().some((row) => row.startsWith("A ")));
  c64.press("LeftShift");
  c64.press("Space");
  c64.releaseAllKeys();
  assert.deepEqual([...c64.keyboard.columns], [0, 0, 0, 0, 0, 0, 0, 0]);
  assert.throws(() => c64.press("Escape"), /no key called "Escape"/);

  c64.change({ joystick2: { fire: true } });
  assert.equal(c64.busRead(0xdc00) & 0x10, 0);
});

test("finds the key for a character", () => {
  assert.deepEqual(keyForCharacter('"'), { key: "Two", shift: true });
  assert.deepEqual(keyForCharacter("a"), { key: "A", shift: false });
  assert.equal(keyForCharacter("é"), undefined);
  assert.equal(keyForCharacter(""), undefined);
});

test("nothing is missing, sound included", () => {
  const c64 = running(0xa9, 0x11, 0x8d, 0x15, 0xd0, 0x8d, 0x04, 0xd4); // sprites, then a note
  c64.run(27);
  assert.equal(c64.peek(0xd015), 0x11);
  assert.equal(c64.sid.voices[0].envelope.held, true);
  assert.deepEqual(c64.missingHardware(), []);
});

/** A C64 going round in a circle, with 440 waves a second on its first voice. */
function humming() {
  const c64 = running(0x4c, 0x00, 0xc0);
  for (const [register, value] of [[0x18, 15], [0x00, 0x44], [0x01, 0x1d], [0x06, 0xf0], [0x04, 0x21]]) {
    c64.busWrite(0xd400 + register, value);
  }
  return c64;
}

test("a C64's sound is taken as an NES's is", () => {
  const c64 = humming();
  assert.deepEqual(c64.voices.map((voice) => voice.name), ["Voice 1", "Voice 2", "Voice 3"]);
  c64.runFrame();
  assert.equal(c64.takeSamples().length, 0);
  c64.soundRate = 48_000;
  c64.runFrame();
  c64.takeSamples();
  c64.runFrame();
  const samples = c64.takeSamples();
  assert.ok(Math.abs(samples.length - 48_000 / 50.125) <= 2, `${samples.length}`);
  assert.ok(samples.every((sample) => sample >= -1 && sample <= 1));
  assert.ok(samples.some((sample) => sample > 0.05));
  assert.equal(c64.takeSamples().length, 0);

  assert.throws(() => c64.mute(3, true), /no voice 3/);
  c64.mute(0, true);
  assert.deepEqual(c64.muted, [true, false, false]);
  for (let frame = 0; frame < 20; frame++) c64.runFrame();
  c64.takeSamples();
  c64.runFrame();
  assert.ok(c64.takeSamples().every((sample) => Math.abs(sample) < 0.001));
});

test("shows a C64's waves with sound off, and stays where it is", () => {
  const c64 = humming();
  for (let frame = 0; frame < 5; frame++) c64.runFrame();
  const before = c64.sid;
  const [first, second, third] = c64.wavesAhead(10, 1_000);
  assert.deepEqual(c64.sid, before);
  // It climbs, and drops once a wave: every 2,239 cycles.
  const drops = first.filter((level, at) => level + 100 < first[at - 1]).length;
  assert.ok(drops === 4 || drops === 5, `${drops}`);
  assert.ok([...second, ...third].every((level) => level === 0));
});

test("says what each of a C64's voices plays, and who told it to", () => {
  const c64 = humming();
  c64.runFrame();
  const [first, second] = c64.notes;
  assert.ok(Math.abs(first.hertz - 440) < 0.1);
  assert.deepEqual({ ...first, hertz: 0 }, { hertz: 0, level: 255, stage: "Decay", holds_at: 255, holds: true, silent: null });
  assert.equal(second.silent, "Over");

  const { writes, most_writes: most } = c64.sid;
  assert.equal(most, 64);
  assert.deepEqual(writes.map(({ address, value }) => [address, value]).at(-1), [0xd404, 0x21]);
  assert.equal(writes.at(-1).instruction, null, "by hand");
  const program = running(0xa9, 0x0f, 0x8d, 0x18, 0xd4); // LDA #15, STA $D418
  program.run(6);
  assert.deepEqual(program.sid.writes.at(-1).instruction, 0xc002);
});

test("says what a C64's filter lets through", () => {
  const c64 = humming();
  assert.equal(c64.filterPasses(440), 0);
  c64.busWrite(0xd418, 0x1f); // what is low
  c64.busWrite(0xd416, 100);
  assert.ok(Math.abs(c64.filterEdge - 6_012) < 1, `${c64.filterEdge}`);
  const low = c64.filterPasses(100);
  assert.ok(low > 0.4 && low <= 1, `${low}`);
  assert.ok(c64.filterPasses(12_000) < low / 10);
});

test("says what a C64's registers read, and what they were told", () => {
  const c64 = humming();
  c64.busWrite(0xd418, 0x0f);
  assert.deepEqual(c64.registerAt(0xd418), { reads: null, answers: 0, stored: 0x0f });
  c64.busWrite(0xd012, 0xfa);
  c64.change({ vic: { line: 0x8f } });
  assert.deepEqual(c64.registerAt(0xd012), { reads: 0x8f, answers: 0xff, stored: 0xfa });
  assert.equal(c64.registerAt(0xd01e).stored, null);
  // The clock runs on, and the alarm stays.
  c64.busWrite(0xdc0f, 0x80);
  c64.busWrite(0xdc09, 0x30);
  assert.equal(c64.registerAt(0xdc09).stored, 0x30);
  assert.equal(c64.registerAt(0xd800), undefined);
  // With the chips switched away, there is only memory.
  c64.busWrite(0x00, 0x2f);
  c64.busWrite(0x01, 0x34);
  assert.equal(c64.registerAt(0xd418), undefined);
});

test("a C64's sound chip can be changed by hand", () => {
  const c64 = humming();
  const voices = c64.sid.voices;
  voices[1].envelope.level = 200;
  voices[1].envelope.stage = "Decay";
  c64.change({ sid: { voices } });
  assert.equal(c64.sid.voices[1].envelope.level, 200);
  assert.equal(c64.sid.voices[1].envelope.stage, "Decay");
  c64.poke(0xd401, 0x3a);
  c64.runFrame();
  assert.equal(c64.sid.registers[1], 0x3a);
});

/** A C64 with two solid sprites on top of each other, in white and red. */
function withSprites() {
  const c64 = running(0x4c, 0x00, 0xc0); // JMP to itself
  c64.busWrite(0xdd00, 3); // the first 16K, once these two bits are set to write
  c64.busWrite(0xdd02, 3);
  c64.busWrite(0xd011, 0x1b); // the screen on, and at $0400
  c64.busWrite(0xd018, 0x14);
  c64.writeRam(0x3c00, new Uint8Array(64).fill(0xff));
  c64.writeRam(0x07f8, new Uint8Array(8).fill(0xf0));
  c64.writeRam(0x0400, new Uint8Array(1000).fill(32));
  for (const [sprite, color] of [[0, 1], [1, 2]]) {
    c64.busWrite(0xd000 + sprite * 2, 100);
    c64.busWrite(0xd001 + sprite * 2, 100);
    c64.busWrite(0xd027 + sprite, color);
  }
  c64.busWrite(0xd015, 0b11);
  for (let frame = 0; frame < 3; frame++) c64.runFrame();
  return c64;
}

/** The color of the dot a sprite's own way of counting puts at x, y. */
const dot = (c64, x, y) => c64.vic.picture[(y + 1 - 16) * c64.width + x + 8];

test("draws sprites, and says what they are up to", () => {
  const c64 = withSprites();
  assert.equal(dot(c64, 100, 100), 1);
  assert.equal(c64.vic.sprites.length, 8);
  // Line 105 is well into them. By its last cycle it has the row for the next.
  while (c64.vic.line !== 105 || c64.vic.cycle !== 63) c64.tick();
  const [first, , third] = c64.vic.sprites;
  assert.deepEqual([first.fetching, first.showing, first.pointer], [true, true, 0xf0]);
  assert.deepEqual([first.row_start, first.position, [...first.fetched]], [15, 18, [255, 255, 255]]);
  assert.deepEqual([third.fetching, third.showing], [false, false]);
});

test("changes one field of one sprite", () => {
  const c64 = withSprites();
  while (c64.vic.line !== 105 || c64.vic.cycle !== 20) c64.tick();
  const { sprites } = c64.vic;
  sprites[0].pixels = 0;
  sprites[0].pixels_left = 0;
  c64.change({ vic: { sprites } });
  assert.deepEqual(c64.vic.sprites, sprites);
  c64.runFrame();
  assert.equal(dot(c64, 100, 103), 1);
  assert.equal(dot(c64, 100, 104), 2, "the one behind it shows there");
  assert.equal(dot(c64, 100, 105), 1);
});

test("says what the video chip read on each cycle of a line", () => {
  const c64 = withSprites();
  while (c64.vic.line !== 105 || c64.vic.cycle !== 58) c64.tick();
  const { line_cycles: cycles } = c64.vic;
  assert.equal(cycles.length, 63);
  assert.deepEqual(cycles[57], {
    first: { purpose: "SpritePointer", sprite: 0, address: 0x07f8, value: 0xf0, from_character_rom: false },
    second: { purpose: "SpriteShape", sprite: 0, address: 0x3c0f, value: 0xff, from_character_rom: false },
    asked_to_wait: true,
    waited: true,
  });
  // The processor has waited since cycle 55, if it wasn't writing.
  assert.deepEqual(cycles.slice(53, 58).map((cycle) => cycle.asked_to_wait), [false, true, true, true, true]);
  assert.deepEqual([cycles[20].first.purpose, cycles[20].second], ["Dots", null]);
});

test("lists every sprite in a picture, and where each was", () => {
  const c64 = withSprites();
  while (c64.vic.line !== 130) c64.tick();
  c64.busWrite(0xd000, 50); // Sprite 0 again, further down
  c64.busWrite(0xd001, 180);
  c64.runFrame();
  const places = (list) => list.map(({ number, x, line }) => [number, x, line]);
  const shown = c64.vic.last_sprites_shown;
  assert.deepEqual(places(shown), [[0, 100, 100], [1, 100, 100], [0, 50, 180]]);
  const { shape, ...rest } = shown[0];
  assert.deepEqual([shape.length, new Set(shape)], [63, new Set([255])]);
  assert.deepEqual(rest, {
    number: 0, x: 100, line: 100, lines: 21, address: 0x3c00, colors: [1, 0, 0],
    multicolor: false, wide: false, tall: false, behind: false,
    seen: true, touched_sprites: 0b10, touched_picture: false, begun: true, changed: false,
  });
  assert.equal(shown[1].seen, false, "sprite 0 covers it");

  // Partway down, what is above the beam is new and what is below isn't.
  c64.busWrite(0xd000, 70);
  while (c64.vic.line !== 150) c64.tick();
  assert.deepEqual(places(c64.spritesInPicture()), [[1, 100, 100], [0, 50, 180]]);
  assert.deepEqual(places(c64.vic.sprites_shown), [[1, 100, 100]]);
});

test("an app can clear what it has read of the records", () => {
  const c64 = withSprites();
  c64.change({ vic: { sprites_shown: [], last_sprites_shown: [] } });
  assert.deepEqual(c64.spritesInPicture(), []);
  const { line_cycles } = c64.vic;
  c64.change({ vic: { line_cycles } });
  assert.deepEqual(c64.vic.line_cycles, line_cycles);
  assert.throws(() => c64.change({ vic: { line_cycles: line_cycles.slice(1) } }), /expected 63 cycles, not 62/);
});

test("reading what has touched clears it, and looking doesn't", () => {
  const c64 = withSprites();
  assert.equal(c64.vic.touched_sprites, 0b11);
  assert.equal(c64.peek(0xd01e), 0b11);
  assert.equal(c64.vic.touched_sprites, 0b11);
  assert.equal(c64.busRead(0xd01e), 0b11);
  assert.equal(c64.vic.touched_sprites, 0);
  c64.change({ vic: { touched_picture: 0b101, missed_byte: [2, 1], refresh: 9 } });
  assert.equal(c64.peek(0xd01f), 0b101);
  assert.deepEqual([c64.vic.missed_byte, c64.vic.refresh], [[2, 1], 9]);
});

test("draws a bitmap, and says that the screen isn't text", () => {
  // Switch to a bitmap, then set the 8 dots in the corner to light, dark, light and so on.
  const c64 = running(0xa9, 0x3b, 0x8d, 0x11, 0xd0, 0xa9, 0x18, 0x8d, 0x18, 0xd0, 0x4c, 0x0a, 0xc0);
  c64.busWrite(0xd016, 0x08); // 40 columns
  c64.busWrite(0xdd00, 3); // the first 16K, once these two bits are set to write
  c64.busWrite(0xdd02, 3);
  c64.poke(0x2000, 0b1010_1010);
  c64.poke(0x0400, 0x25); // red dots on green
  for (let frame = 0; frame < 3; frame++) c64.runFrame();
  const corner = (51 - 16) * c64.width + 32;
  assert.deepEqual([...c64.vic.picture.subarray(corner, corner + 8)], [2, 5, 2, 5, 2, 5, 2, 5]);
  assert.deepEqual(c64.missingHardware(), []);
  assert.equal(c64.vic.last_text_frame, null);
  assert.ok(c64.vic.last_bitmap_frame >= c64.vic.frame - 1);
  assert.deepEqual(c64.text(), Array(25).fill(" ".repeat(40)));
});

test("a bad program file is refused and the machine still runs", () => {
  const c64 = new C64();
  c64.loadProgram(bundled("pellet-eater").file);
  c64.run(10_000);
  const before = everything(c64);
  assert.throws(() => c64.loadProgram(new Uint8Array(1)), (error) =>
    error instanceof Error && /too short to be a \.prg file/.test(error.message));
  assert.throws(() => c64.loadProgram(new Uint8Array([0xff, 0xff, 1, 2])), /past the end of memory/);
  assert.deepEqual(everything(c64), before);
  assert.equal(c64.run(1000).cycles, 1000);
});

test("ROMs can be replaced, if they are the right size", () => {
  const characters = new Uint8Array(0x1000).fill(0xff);
  const c64 = new C64({ characters });
  assert.equal(c64.roms.characters[5], 0xff);
  assert.equal(c64.roms.kernal.length, 0x2000); // still the bundled one
  assert.throws(() => new C64({ kernal: new Uint8Array(10) }), /kernal ROM has 8192 bytes, not 10/);
  assert.equal(new C64(NO_ROMS).roms.kernal, null);
});

test("resets, and keeps memory", () => {
  const c64 = running(0xea);
  c64.poke(0x2000, 7);
  c64.reset();
  assert.equal(c64.cpu.current.servicing, "Reset");
  assert.equal(c64.peek(0x2000), 7);
});

test("a clone goes its own way", () => {
  const c64 = running(0xee, 0x00, 0x20, 0x4c, 0x00, 0xc0);
  const saved = c64.clone();
  c64.run(900);
  assert.equal(saved.peek(0x2000), 0);
  saved.run(900);
  assert.deepEqual(everything(saved), everything(c64));
});

test("names the areas of memory as the processor sees them", () => {
  const c64 = new C64();
  const at = (address) => c64.regions().find((r) => r.start <= address && address <= r.end).name;
  assert.equal(at(0x0150), "Stack");
  assert.notEqual(at(0xe000), at(0x2000));
});

test("no single edit can crash the machine", () => {
  const start = new C64();
  start.loadProgram(bundled("pellet-eater").file);
  start.run(300_000);

  /** Every number in a part, as a change that sets it to `value`. */
  function* edits(object, value) {
    for (const [name, old] of Object.entries(object)) {
      if (typeof old === "number") yield { [name]: value };
      else if (old instanceof Uint8Array) yield { [name]: new Uint8Array(old.length).fill(value) };
      else if (old && Object.getPrototypeOf(old) === Object.prototype) {
        for (const inner of edits(old, value)) yield { [name]: inner };
      }
    }
  }

  let tried = 0;
  for (const part of ["cpu", "port", "vic", "sid", "cia1", "cia2"]) {
    for (const value of [0, 41, 200, 255, 511, 65535, 4294967295]) {
      const { sprites } = start.vic;
      const spriteEdits = part !== "vic" ? [] : [...edits(sprites[7], value)].map((edit) => ({
        sprites: sprites.map((sprite) => ({ ...sprite, ...edit })),
        missed_byte: [value, value],
      }));
      for (const edit of [...edits(start[part], value), ...spriteEdits]) {
        const c64 = start.clone();
        try {
          c64.change({ [part]: edit });
        } catch (error) {
          assert.match(error.message, /invalid value/); // too big for the field
          c64.free();
          continue;
        }
        const label = JSON.stringify({ [part]: Object.keys(edit) }) + ` = ${value}`;
        assert.doesNotThrow(() => c64.run(25_000), label);
        assert.doesNotThrow(() => [c64.text(), c64.beam(), c64.livePicture()], label);
        c64.free();
        tried++;
      }
    }
  }
  assert.ok(tried > 200, `${tried} edits tried`);
});

test("moves on from a breakpoint even while the video chip has the bus", () => {
  // $C000: INC $FB; BIT $FB; JMP $C000. That takes 11 cycles, which don't
  // divide a line of the screen, so stops land on every part of one. That
  // includes where the video chip pauses the processor.
  const c64 = new C64();
  c64.waitForPrompt();
  c64.loadProgram(new Uint8Array([0x00, 0xc0, 0xe6, 0xfb, 0x24, 0xfb, 0x4c, 0x00, 0xc0]));
  c64.breakpoints = [0xc000];
  c64.run(1000);
  for (let stop = 0; stop < 5000; stop++) {
    const before = c64.peek(0xfb);
    assert.equal(c64.run(CYCLES_PER_FRAME).stop, "breakpoint");
    assert.equal(c64.peek(0xfb), (before + 1) & 0xff, `stop ${stop}`);
  }
});

test("lists the latest instructions as they were when they ran", () => {
  const c64 = new C64({ kernal: null, basic: null, characters: null });
  // LDA #$01, INX
  c64.writeRam(0xc000, new Uint8Array([0xa9, 0x01, 0xe8]));
  c64.jumpTo(0xc000);
  c64.stepInstruction();
  c64.stepInstruction();
  c64.poke(0xc001, 0x02);
  const ran = c64.recentInstructions(2);
  assert.deepEqual(ran.map(({ address, text }) => [address, text]), [[0xc000, "LDA #$01"], [0xc002, "INX"]]);
  assert.equal(c64.recentInstructions(1)[0].text, "INX");
});

test("says how many bytes a program's variables have", () => {
  const { labels } = bundled("turnip-patrol");
  const find = (wanted) => labels.find(({ name }) => name === wanted);
  assert.equal(find("patch").size, 8);
  assert.equal(find("take_turnip").size, undefined);
});
