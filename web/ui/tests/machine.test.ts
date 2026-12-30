import { C64 } from "emu6502-wasm";
import { beforeEach, expect, test } from "vitest";
import { Machine } from "../src/lib/machine.svelte";
import { bundled } from "./bundled";

const REAL_TIME = 985_248;
let machine: Machine;
let now: number;

beforeEach(() => {
  machine = new Machine();
  now = 0;
  machine.refresh(now);
});

/** Refresh the page 60 times a second for a while. */
function pass(seconds: number) {
  for (let i = 0; i < seconds * 60; i++) machine.refresh((now += 1000 / 60));
}

test("opens on Turnip Patrol, already past its preparations", () => {
  expect(machine.program?.id).toBe("turnip-patrol");
  expect(machine.running).toBe(true);
  const colors = new Set(new Uint32Array(machine.c64.wholePicture().buffer));
  expect(colors.size).toBeGreaterThan(5);
});

test("runs at real speed", () => {
  const before = machine.c64.cpu.cycles;
  pass(2);
  expect(Math.abs(machine.c64.cpu.cycles - before - 2 * REAL_TIME)).toBeLessThan(100);
});

test("Space starts a real game", () => {
  const demo = bundled("turnip-patrol").labels.find((label) => label.name === "demo")!.address;
  pass(1);
  expect(machine.c64.peek(demo)).not.toBe(0);
  machine.input.push("fire", machine.c64.cpu.cycles);
  pass(0.2);
  machine.input.letGo("fire", machine.c64.cpu.cycles);
  pass(1);
  expect(machine.c64.peek(demo)).toBe(0);
});

test("pausing stops it, and steps are exact", () => {
  machine.pause();
  const before = machine.c64.cpu.cycles;
  pass(1);
  expect(machine.c64.cpu.cycles).toBe(before);
  machine.step("cycle");
  expect(machine.c64.cpu.cycles).toBe(before + 1);
  machine.step("instruction");
  expect(machine.c64.nextInstruction()).toBeDefined();
  const { frame } = machine.c64.vic;
  machine.step("frame");
  expect(machine.c64.vic.frame).toBe(frame + 1);
});

test("stepping while running pauses first", () => {
  machine.step("cycle");
  expect(machine.running).toBe(false);
});

test("resuming doesn't make up for the time paused", () => {
  machine.pause();
  now += 60_000;
  machine.resume();
  const before = machine.c64.cpu.cycles;
  machine.refresh((now += 16));
  machine.refresh((now += 16));
  expect(machine.c64.cpu.cycles - before).toBeLessThan(REAL_TIME / 20);
});

test("a wrong file says why and leaves the game running", async () => {
  const c64 = machine.c64;
  await machine.openFile(new File([new Uint8Array(1)], "tiny.prg"));
  expect(machine.problem).toMatch(/tiny\.prg.*too short/);
  expect(machine.c64).toBe(c64);
  expect(machine.program?.id).toBe("turnip-patrol");

  await machine.openFile(new File([new Uint8Array(174_848)], "disk.d64"));
  expect(machine.problem).toMatch(/disk\.d64.*disk image/);
  expect(machine.c64).toBe(c64);
});

test("runs someone's own program, with sprites and a note", async () => {
  // At $C000: turn on sprites, start a note, then loop.
  const program = [0x00, 0xc0, 0xa9, 0x11, 0x8d, 0x15, 0xd0, 0x8d, 0x04, 0xd4, 0x4c, 0x08, 0xc0];
  await machine.openFile(new File([new Uint8Array(program)], "bird.prg"));
  expect(machine.problem).toBe("");
  expect(machine.title).toBe("bird.prg");
  pass(0.1);
  expect(machine.c64!.missingHardware()).toEqual([]);
  expect(machine.c64!.sid.voices[0].envelope.held).toBe(true);
  expect(machine.running).toBe(true);
});

test("notices when the processor locks up", async () => {
  await machine.openFile(new File([new Uint8Array([0x00, 0xc0, 0x02])], "jam.prg"));
  pass(0.1);
  expect(machine.running).toBe(false);
  expect(machine.lockedUp).toBe(true);
  machine.start(bundled("pellet-eater"));
  expect(machine.lockedUp).toBe(false);
  expect(machine.running).toBe(true);
});

test("starts the C64 at its prompt, with keys that type", () => {
  machine.startAtPrompt();
  expect(machine.title).toBe("C64 prompt");
  expect(machine.input.mode).toBe("keyboard");
  expect(machine.c64.text().some((row) => row.startsWith("READY."))).toBe(true);
  machine.start(bundled("pellet-eater"));
  expect(machine.input.mode).toBe("joystick");
});

test("each program starts with the controls it is meant for", () => {
  machine.start(bundled("basic"));
  expect(machine.mode).toBe("keyboard");
  expect(machine.input.mode).toBe("keyboard");
  machine.setMode("joystick");
  machine.restart();
  expect(machine.mode).toBe("keyboard");
  machine.start(bundled("pellet-eater"));
  expect(machine.mode).toBe("joystick");
});

test("uses someone's own ROMs, and can go back", async () => {
  const mine = new File([new Uint8Array(0x1000).fill(0xaa)], "chargen.bin");
  await machine.useRom("characters", mine);
  expect(machine.problem).toBe("");
  expect(machine.romNames.characters).toBe("chargen.bin");
  expect(machine.c64.roms.characters![0]).toBe(0xaa);
  expect(machine.program?.id).toBe("turnip-patrol");

  const c64 = machine.c64;
  await machine.useRom("kernal", new File([new Uint8Array(3)], "bad.bin"));
  expect(machine.problem).toMatch(/bad\.bin.*8192 bytes, not 3/);
  expect(machine.c64).toBe(c64);

  machine.useBundledRoms();
  expect(machine.romNames).toEqual({});
  expect(machine.c64.roms.characters![0]).not.toBe(0xaa);
});

test("gives up time it can't keep up with, and says so", () => {
  // A computer on which every slice of work takes 30 ms.
  let time = 0;
  machine = new Machine(() => (time += 30));
  machine.refresh(0);
  for (let i = 1; i <= 60; i++) machine.refresh(i * 100);
  expect(machine.actualSpeed).toBeLessThan(0.9);
});

test("the running machine is a real C64 from the API", () => {
  expect(machine.c64).toBeInstanceOf(C64);
});

test("a game is already moving when the page opens", () => {
  const { c64 } = new Machine();
  const before = c64.wholePicture();
  for (let frame = 0; frame < 25; frame++) c64.runFrame();
  expect(c64.wholePicture()).not.toEqual(before);
});

test("stops at a breakpoint, and Resume goes on from it", () => {
  const game = bundled("pellet-eater");
  machine.start(game);
  const { address } = game.labels.find((label) => label.name === "draw_column")!;
  machine.c64.breakpoints = [address];
  for (let i = 1; i <= 30 && machine.running; i++) machine.refresh((now += 1000 / 60));
  expect(machine.running).toBe(false);
  expect(machine.c64.nextInstruction()).toBe(address);
  expect(machine.look.cpu.pc).toBe(address);

  const before = machine.c64.cpu.cycles;
  machine.resume();
  machine.refresh((now += 1000 / 60));
  machine.refresh((now += 1000 / 60));
  expect(machine.c64.cpu.cycles).toBeGreaterThan(before);
});

test("a file that isn't a program is refused, however small", async () => {
  const { c64 } = machine;
  expect(await machine.openFile(new File([new Uint8Array(1000)], "photo.png"))).toBe(false);
  expect(machine.problem).toMatch(/photo\.png.*\.prg/);
  expect(machine.c64).toBe(c64);
  expect(await machine.openFile(new File([new Uint8Array([0, 0xc0, 0xea])], "LOUD.PRG"))).toBe(true);
});

test("ROMs that only work together wait for each other", async () => {
  const { kernal, basic } = machine.c64.roms;
  const { c64 } = machine;
  // Without a working BASIC, the KERNAL never reaches its prompt.
  await machine.useRom("basic", new File([new Uint8Array(8192)], "blank.bin"));
  expect(machine.c64).toBe(c64);
  expect(machine.romsWaiting).toBe(true);
  await machine.useRom("kernal", new File([new Uint8Array(kernal!)], "kernal.bin"));
  expect(machine.c64).toBe(c64);
  await machine.useRom("basic", new File([new Uint8Array(basic!)], "basic.bin"));
  expect(machine.romsWaiting).toBe(false);
  expect(machine.c64).not.toBe(c64);
  expect(machine.romNames).toEqual({ kernal: "kernal.bin", basic: "basic.bin" });
});

test("a register changed while paused is used by the next instruction", () => {
  machine.pause();
  machine.c64.writeRam(0xc000, new Uint8Array([0x86, 0x02])); // STX $02
  machine.setRegister("pc", 0xc000);
  machine.setRegister("x", 0x10);
  expect(machine.look.cpu.x).toBe(0x10);
  machine.step("instruction");
  expect(machine.c64.peek(2)).toBe(0x10);
});

test("changing PC starts cleanly there, even partway through an instruction", () => {
  machine.pause();
  while (machine.c64.nextInstruction() !== undefined) machine.step("cycle");
  machine.setRegister("pc", 0xc000);
  expect(machine.c64.nextInstruction()).toBe(0xc000);
  expect(machine.look.at).toBe(0xc000);
});

test("changing PC frees a processor that locked up", async () => {
  await machine.openFile(new File([new Uint8Array([0x00, 0xc0, 0x02])], "jam.prg"));
  for (let i = 0; i < 5; i++) machine.refresh((now += 20));
  expect(machine.lockedUp).toBe(true);
  machine.setRegister("pc", 0xc100);
  expect(machine.lockedUp).toBe(false);
});

test("a flag can be flipped, leaving the others alone", () => {
  machine.pause();
  const before = machine.look.cpu.flags;
  machine.flipFlag("carry");
  expect(machine.look.cpu.flags).toEqual({ ...before, carry: !before.carry });
});

test("any edit pauses first", () => {
  expect(machine.running).toBe(true);
  machine.setByte(0xc000, 1);
  expect(machine.running).toBe(false);
  expect(machine.c64.peek(0xc000)).toBe(1);
  expect(machine.problem).toBe("");
});

test("says so when a changed byte is hidden behind a ROM", () => {
  machine.startAtPrompt();
  machine.setByte(0xe000, machine.c64.peek(0xe000) ^ 0xff);
  expect(machine.problem).toMatch(/E000.*KERNAL ROM.*RAM underneath/);
});

test("knows which routines are busiest", () => {
  machine.start(bundled("pellet-eater"));
  for (let i = 0; i < 120; i++) machine.refresh((now += 1000 / 60));
  const busiest = machine.profile.busiest(5);
  expect(busiest.length).toBe(5);
  expect(busiest.map(({ name }) => name)).toContain("draw_column");
  expect(busiest[0].share).toBeGreaterThan(busiest[4].share);
});

test("what was touched keeps glowing while paused", () => {
  for (let i = 0; i < 10; i++) machine.refresh((now += 1000 / 60));
  machine.pause();
  const lit = machine.heat.fetches.reduce((sum, level) => sum + level);
  expect(lit).toBeGreaterThan(0);
  for (let i = 0; i < 60; i++) machine.refresh((now += 1000 / 60));
  expect(machine.heat.fetches.reduce((sum, level) => sum + level)).toBe(lit);
});

test("panels meant for reading change at most four times a second", () => {
  const before = machine.steady;
  for (let i = 0; i < 60; i++) machine.refresh((now += 1000 / 60));
  expect(machine.steady - before).toBeLessThanOrEqual(4);
  expect(machine.steady - before).toBeGreaterThanOrEqual(3);
  machine.pause();
  const paused = machine.steady;
  machine.step("cycle");
  expect(machine.steady).toBeGreaterThan(paused);
});

test("shows changes made from outside while paused", () => {
  machine.pause();
  machine.c64.change({ cpu: { a: 0x42 } });
  for (let i = 0; i < 20; i++) machine.refresh((now += 1000 / 60));
  expect(machine.look.cpu.a).toBe(0x42);
});

test("a panel that appears while paused is drawn straight away", () => {
  machine.pause();
  const drawn: boolean[] = [];
  machine.onPaint((panels) => drawn.push(panels))();
  expect(drawn).toEqual([true]);
});

test("stepping counts towards the busiest routines too", () => {
  for (const step of ["cycle", "instruction", "frame"] as const) {
    machine.pause();
    machine.profile.clear();
    const doing = machine.names.whereIs(machine.c64.currentInstruction(), machine.c64.regions());
    const { frame } = machine.c64.vic;
    machine.step(step);
    const busiest = machine.profile.busiest(9);
    if (step !== "frame") expect(busiest, step).toEqual([{ name: doing, share: 1 }]);
    else expect(busiest.length).toBeGreaterThan(3);
    expect(machine.c64.vic.frame - frame).toBe(step === "frame" ? 1 : 0);
  }
});

test("stepping a frame still stops at a breakpoint", () => {
  machine.start(bundled("pellet-eater"));
  machine.pause();
  const { address } = machine.program!.labels.find(({ name }) => name === "draw_column")!;
  machine.c64.breakpoints = [address];
  machine.step("frame");
  expect(machine.c64.nextInstruction()).toBe(address);
});

/** Run someone's own program, given as bytes for $C000. */
async function run(...bytes: number[]) {
  await machine.openFile(new File([new Uint8Array([0x00, 0xc0, ...bytes])], "own.prg"));
  machine.refresh(now); // Time counts from here.
}

// SEI, then forever: INX; BNE to the INX; INC $FB; JMP to the INX.
const COUNTER = [0x78, 0xe8, 0xd0, 0xfd, 0xe6, 0xfb, 0x4c, 0x01, 0xc0];

test("says why it stopped at a breakpoint, until it runs again", async () => {
  await run(...COUNTER);
  machine.c64.breakpoints = [0xc004];
  pass(0.1);
  expect(machine.running).toBe(false);
  expect(machine.stop).toMatchObject({ reason: "breakpoint", address: 0xc004, when: "run" });
  machine.resume();
  expect(machine.stop).toBeNull();
});

test("watching a byte stops right after the instruction that changes it", async () => {
  await run(...COUNTER);
  const before = machine.c64.peek(0xfb);
  machine.addBreakpoint({ address: 0xfb, when: "changed" });
  for (const count of [1, 2, 3]) {
    machine.resume();
    pass(0.1);
    expect(machine.running).toBe(false);
    expect(machine.c64.nextInstruction()).toBe(0xc006);
    expect(machine.stop).toEqual({
      reason: "breakpoint", address: 0xc006, when: "changed",
      hit: { breakpoint: 0, address: 0xfb, from: before + count - 1, to: before + count, by: 0xc004 },
    });
  }
});

test("watching keeps to the clock, and finds breakpoints too", async () => {
  await run(...COUNTER);
  machine.addBreakpoint({ address: 0x02, when: "changed" });
  const before = machine.c64.cpu.cycles;
  pass(2);
  expect(Math.abs(machine.c64.cpu.cycles - before - 2 * REAL_TIME)).toBeLessThan(100);
  machine.c64.breakpoints = [0xc004];
  pass(0.1);
  expect(machine.stop).toMatchObject({ reason: "breakpoint", address: 0xc004, when: "run" });
});

test("watching works one cycle at a time", async () => {
  await run(...COUNTER);
  machine.addBreakpoint({ address: 0xfb, when: "changed" });
  machine.speed = 60;
  const before = machine.c64.cpu.cycles;
  pass(1);
  expect(machine.c64.cpu.cycles - before).toBe(60);
  machine.speed = 1000;
  pass(2);
  expect(machine.stop).toMatchObject({ when: "changed", hit: { by: 0xc004 } });
});

test("a watched byte can change without an instruction", () => {
  machine.addBreakpoint({ address: 0xd012, when: "changed" }); // Which line the video chip is drawing
  pass(0.1);
  expect(machine.stop).toMatchObject({ when: "changed", hit: { address: 0xd012, by: "hardware" } });
});

test("your own change to a watched byte doesn't stop it", () => {
  machine.addBreakpoint({ address: 0x02ff, when: "changed" });
  pass(0.1);
  machine.changeByte(0x02ff, 0x55);
  pass(0.1);
  expect(machine.running).toBe(true);
});

test("changes needn't pause it", () => {
  machine.changeByte(0x02ff, 0x55);
  machine.changeRegister("y", 0x12);
  machine.changeFlag("decimal", false);
  expect(machine.running).toBe(true);
  expect(machine.c64.peek(0x02ff)).toBe(0x55);
  expect(machine.c64.cpu.y).toBe(0x12);
  machine.pause();
  machine.changeRegister("a", 0x34);
  expect(machine.look.cpu.a).toBe(0x34);
});

test("restarting keeps breakpoints and watches, but another program doesn't", async () => {
  machine.c64.breakpoints = [0x1234];
  machine.addBreakpoint({ address: 0x0a, when: "changed" });
  machine.restart();
  expect(machine.breakpoints).toMatchObject([{ first: 0x1234, when: "run" }, { first: 0x0a, when: "changed" }]);
  await run(...COUNTER);
  expect(machine.breakpoints).toEqual([]);
});

test("the reset button leads to the C64's prompt, ready for typing", () => {
  machine.pressReset();
  expect(machine.mode).toBe("keyboard");
  pass(2);
  expect(machine.c64.text().join("\n")).toContain("READY.");
});

test("several steps at once", () => {
  machine.step("cycle", 5);
  const before = machine.c64.cpu.cycles;
  machine.step("cycle", 100);
  expect(machine.c64.cpu.cycles).toBe(before + 100);
});

test("stepping onto an instruction that locks up is noticed", async () => {
  await run(0xea, 0x02);
  machine.step("instruction", 5);
  expect(machine.lockedUp).toBe(true);
  expect(machine.stop?.reason).toBe("jammed");
});

test("a watched byte pauses it after the whole instruction, even one cycle at a time", async () => {
  await run(0x20, 0x00, 0xc0); // JSR to itself, which keeps pushing two bytes.
  machine.addBreakpoint({ address: 0x0100 + machine.c64.cpu.sp, when: "changed" });
  machine.speed = 60;
  pass(1);
  expect(machine.running).toBe(false);
  expect(machine.c64.nextInstruction()).toBe(0xc000);
  expect(machine.stop).toMatchObject({ when: "changed", hit: { by: 0xc000 } });
});

test("doesn't blame an earlier write for what the video chip does", async () => {
  // SEI, then forever: STA $D012, and wait far less than a line; JMP.
  await run(0x78, 0x8d, 0x12, 0xd0, 0xea, 0xea, 0x4c, 0x01, 0xc0);
  machine.addBreakpoint({ address: 0xd012, when: "changed" });
  for (let stop = 0; stop < 100; stop++) {
    machine.resume();
    pass(0.05);
    expect(machine.stop, `stop ${stop}`).toMatchObject({ when: "changed", hit: { by: "hardware" } });
  }
});

test("says when an interrupt changed a watched byte", async () => {
  await run(0xb8, 0x4c, 0x00, 0xc0); // CLV, forever. Nothing here writes.
  machine.c64.change({ cpu: { flags: { interrupt_disable: false } } });
  machine.c64.poke(0x0100 + machine.c64.cpu.sp, 0x00);
  machine.addBreakpoint({ address: 0x0100 + machine.c64.cpu.sp, when: "changed" });
  pass(0.1);
  expect(machine.stop).toMatchObject({ when: "changed", hit: { by: "interrupt" } });
});

// JSR to C006; INX; JMP to the start. At C006: DEY; BNE to it; RTS.
const CALLER = [0x20, 0x07, 0xc0, 0xe8, 0x4c, 0x00, 0xc0, 0x88, 0xd0, 0xfd, 0x60];

/** Pause at an instruction. */
function pauseAt(address: number) {
  machine.runTo(address);
  expect(machine.goal).toBeNull();
  expect(machine.running).toBe(false);
  expect(machine.c64.nextInstruction()).toBe(address);
}

test("steps over a routine, out of one, and to a line", async () => {
  await run(...CALLER);
  pauseAt(0xc000);
  machine.stepOver();
  expect(machine.c64.nextInstruction()).toBe(0xc003);
  expect(machine.running).toBe(false);
  expect(machine.stop).toBeNull();
  pauseAt(0xc007);
  expect(machine.stepOut()).toBe(true);
  expect(machine.c64.nextInstruction()).toBe(0xc003);
  // Over an instruction that calls nothing is the same as one instruction.
  machine.stepOver();
  expect(machine.c64.nextInstruction()).toBe(0xc004);
});

test("stepping out of what nothing called only pauses", async () => {
  await run(...COUNTER);
  const before = machine.c64.cpu.cycles;
  expect(machine.stepOut()).toBe(false);
  expect(machine.running).toBe(false);
  expect(machine.c64.cpu.cycles).toBe(before);
});

test("a long step runs on at real speed, however slow the speed is, until it arrives", async () => {
  await run(...COUNTER);
  machine.speed = 1;
  // Write to memory that is code: INC $FB; BNE to the INX; then NOP.
  machine.c64.poke(0xfb, 0);
  [0xd0, 0xf9, 0xea].forEach((byte, index) => machine.c64.poke(0xc006 + index, byte));
  machine.runTo(0xc008); // 256 times around, which is over 300,000 cycles
  expect(machine.running).toBe(true);
  expect(machine.goal).toEqual({ kind: "address", address: 0xc008 });
  pass(1);
  expect(machine.running).toBe(false);
  expect(machine.goal).toBeNull();
  expect(machine.c64.nextInstruction()).toBe(0xc008);
});

test("Pause gives up on a long step, and so do Resume and another step", async () => {
  await run(...COUNTER);
  for (const giveUp of [() => machine.pause(), () => machine.resume(), () => machine.step("instruction")]) {
    machine.runTo(0xc100);
    expect(machine.goal).not.toBeNull();
    giveUp();
    expect(machine.goal).toBeNull();
    expect(machine.c64.goal).toBeNull();
  }
});

test("a breakpoint ends a step early, and says so", async () => {
  await run(...CALLER);
  pauseAt(0xc000);
  machine.addBreakpoint({ address: 0xc00a });
  machine.stepOver();
  expect(machine.stop).toMatchObject({ reason: "breakpoint", address: 0xc00a });
  expect(machine.c64.nextInstruction()).toBe(0xc00a);
  pauseAt(0xc003);
  machine.step("instruction", 5000);
  expect(machine.c64.nextInstruction()).toBe(0xc00a);
  expect(machine.breakpoints[0].hits).toBe(2);
});

test("a line's breakpoint goes on and off, and leaves others there alone", async () => {
  await run(...CALLER);
  machine.addBreakpoint({ address: 0xc003, when: "read" });
  expect(machine.toggleBreakpoint(0xc003)).toBe(true);
  expect(machine.running).toBe(true);
  expect(machine.breakpoints).toMatchObject([{ when: "read" }, { when: "run" }]);
  expect(machine.toggleBreakpoint(0xc003)).toBe(false);
  expect(machine.breakpoints).toMatchObject([{ when: "read" }]);
});

test("adding one again replaces it", () => {
  machine.addBreakpoint({ address: 0x0a, when: "changed" });
  machine.addBreakpoint({ first: 0x0a, when: "changed", condition: "a = 5" });
  expect(machine.breakpoints).toMatchObject([{ first: 0x0a, last: 0x0a, condition: { subject: "a", value: 5 } }]);
});

/** Everything about the C64 but the counts, which the page clears. */
function moment() {
  const { cpu, ram, color_memory, port, vic, sid, cia1, cia2, keyboard, joystick2, calls } = machine.c64;
  return { cpu, ram, color_memory, port, vic, sid, cia1, cia2, keyboard, joystick2, calls };
}

/** What the panels show, except what changed since the last stop, as that depends on the way here. */
function look() {
  const { before, ...rest } = machine.look;
  return rest;
}

test("knows what the processor was like when it last stopped", () => {
  pass(1);
  expect(machine.look.before).toBeNull();
  machine.pause();
  const first = machine.look.cpu;
  machine.step("instruction");
  expect(machine.look.before).toEqual(first);
  const second = machine.look.cpu;
  // Changing something by hand is not another stop.
  machine.setRegister("a", second.a ^ 0xff);
  expect(machine.look.before).toEqual(first);
  machine.step("instruction");
  expect(machine.look.before!.a).toBe(second.a ^ 0xff);
  const third = machine.look.cpu;
  machine.back();
  expect(machine.look.before).toEqual(third);
  machine.resume();
  pass(0.1);
  expect(machine.look.before).toBeNull();
  machine.restart();
  machine.pause();
  expect(machine.look.before).toBeNull();
});

test("steps back to exactly how things were, and on again", () => {
  pass(1);
  machine.step("instruction");
  const moments = [];
  for (let step = 0; step < 12; step++) {
    moments.push({ ...moment(), look: look() });
    machine.step("instruction");
  }
  const end = moment();
  expect(machine.back()).toBe(1);
  expect({ ...moment(), look: look() }).toEqual(moments[11]);
  expect(machine.back(9)).toBe(9);
  expect({ ...moment(), look: look() }).toEqual(moments[2]);
  machine.step("instruction", 10);
  expect(moment()).toEqual(end);
});

test("knows when there is nothing further back", () => {
  machine.pause();
  expect(machine.canGoBack).toBe(true);
  expect(machine.back(1_000_000)).toBeGreaterThan(1000);
  expect(machine.canGoBack).toBe(false);
  const { cycles } = machine.c64.cpu;
  expect(machine.back()).toBe(0);
  expect(machine.c64.cpu.cycles).toBe(cycles);
  machine.step("instruction");
  expect(machine.canGoBack).toBe(true);
});

test("stepping back pauses first, and undoes a lock-up", async () => {
  // NOP; JAM
  await machine.openFile(new File([new Uint8Array([0x00, 0xc0, 0xea, 0x02])], "jam.prg"));
  pass(0.1);
  expect(machine.lockedUp).toBe(true);
  expect(machine.back()).toBe(1);
  expect(machine.lockedUp).toBe(false);
  expect(machine.stop).toBeNull();
  expect(machine.c64.nextInstruction()).toBe(0xc001);
  machine.c64.poke(0xc001, 0xea);
  machine.resume();
  expect(machine.running).toBe(true);
  machine.back();
  expect(machine.running).toBe(false);
});

test("a key held in the past doesn't stick when the game goes on", () => {
  pass(0.5);
  machine.input.push("left", machine.c64.cpu.cycles);
  pass(0.1);
  machine.pause();
  machine.step("instruction");
  const held = machine.c64.joystick2;
  expect(held.left).toBe(true);
  machine.resume();
  machine.input.letGo("left", machine.c64.cpu.cycles);
  pass(0.1);
  machine.pause();
  expect(machine.c64.joystick2.left).toBe(false);
  while (!machine.c64.joystick2.left) expect(machine.back(200)).toBe(200);
  // As it was then, for as long as we are looking around.
  machine.step("instruction");
  expect(machine.c64.joystick2.left).toBe(true);
  machine.resume();
  expect(machine.c64.joystick2.left).toBe(false);
});

test("a key still held goes on being held, and typing works again at once", () => {
  pass(0.5);
  machine.input.push("right", machine.c64.cpu.cycles);
  pass(0.1);
  machine.back(30_000);
  expect(machine.c64.joystick2.right).toBe(false);
  machine.resume();
  expect(machine.c64.joystick2.right).toBe(true);
  machine.input.letGo("right", machine.c64.cpu.cycles);
  pass(0.1);
  expect(machine.c64.joystick2.right).toBe(false);

  machine.startAtPrompt();
  machine.input.type("AB", machine.c64.cpu.cycles);
  pass(0.5);
  machine.back(100_000);
  machine.input.type("X", machine.c64.cpu.cycles);
  machine.resume();
  pass(0.5);
  expect(machine.c64.text().join("")).toContain("X");
});

test("memory glows for what ran just before the moment gone back to", () => {
  pass(0.5);
  machine.step("instruction");
  const at = machine.c64.currentInstruction();
  machine.step("instruction");
  machine.step("instruction", 2000);
  const { fetches } = machine.heat;
  machine.back(2000);
  expect(fetches[at]).toBe(1);
  expect(fetches.filter((level) => level === 1).length).toBe(1);
});

test("a machine that is replaced gives up its copies", () => {
  pass(1.5);
  const old = machine.c64;
  expect(old.copies.length).toBeGreaterThan(1);
  machine.restart();
  expect(old.copies.length).toBe(0);
});

test("typing works at once after going back from the browser's own console", () => {
  machine.startAtPrompt();
  pass(1);
  machine.input.type("A", machine.c64.cpu.cycles);
  pass(0.5);
  machine.c64.back(300_000);
  machine.input.type("X", machine.c64.cpu.cycles);
  pass(0.4);
  expect(machine.c64.text().join("")).toContain("X");
});

test("a key held in the past doesn't stick during a long step either", () => {
  pass(0.5);
  machine.input.push("left", machine.c64.cpu.cycles);
  pass(0.1);
  machine.input.letGo("left", machine.c64.cpu.cycles);
  pass(0.1);
  while (!machine.c64.joystick2.left) expect(machine.back(200)).toBe(200);
  // Nothing ever runs here.
  machine.runTo(0xc000);
  expect(machine.goal).not.toBeNull();
  expect(machine.running).toBe(true);
  expect(machine.c64.joystick2.left).toBe(false);
  expect(machine.c64.goal).not.toBeNull();
});
