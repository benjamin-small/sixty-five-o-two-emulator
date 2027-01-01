import * as api from "emu6502-wasm-pc";
import { expect, test } from "vitest";
import { PcMachine, SPEEDS, USUAL_SPEED } from "../src/lib/pc.svelte";

const program = (...bytes: number[]) => ({ name: "TEST.COM", bytes: Uint8Array.from(bytes) });

/** A PC on a clock that only tests move. */
function machine(bytes = [0xeb, 0xfe], store: Map<string, string> | null = null, slow = 0) {
  let now = 0;
  const kept = store && { getItem: (key: string) => store.get(key) ?? null, setItem: (key: string, value: string) => void store.set(key, value) };
  const pc = new PcMachine(api, { title: "Test", program: program(...bytes), files: [] }, () => (now += slow), kept);
  return {
    pc,
    pass(ms: number) {
      for (let passed = 0; passed < ms; passed += 20) pc.refresh((now += 20));
    },
  };
}

test("runs as many ticks as its speed says", () => {
  const { pc, pass } = machine();
  pass(20);
  const before = pc.computer.cpu.ticks;
  pass(1000);
  const ran = pc.computer.cpu.ticks - before;
  expect(ran / USUAL_SPEED).toBeCloseTo(1, 1);
});

test("changing its speed is heard at once, and doesn't change the time in it", () => {
  const { pc, pass } = machine();
  pass(1000);
  const before = pc.computer.now;
  pc.setSpeed(SPEEDS[0].cycles);
  expect(pc.computer.now).toBe(before);
  const ticks = pc.computer.cpu.ticks;
  pass(1000);
  expect((pc.computer.cpu.ticks - ticks) / SPEEDS[0].cycles).toBeCloseTo(1, 1);
});

test("remembers the speed for each program", () => {
  const store = new Map<string, string>();
  const { pc } = machine(undefined, store);
  pc.setSpeed(SPEEDS[1].cycles);
  expect(machine(undefined, store).pc.speed).toBe(SPEEDS[1].cycles);
  expect(machine([0xf4], store).pc.speed).toBe(USUAL_SPEED);
});

test("ignores a kept speed that isn't one of these", () => {
  const store = new Map<string, string>();
  machine(undefined, store).pc.setSpeed(SPEEDS[1].cycles);
  for (const key of store.keys()) store.set(key, "a lot");
  expect(machine(undefined, store).pc.speed).toBe(USUAL_SPEED);
});

test("keeps its speed after going back to when it was another", () => {
  const { pc, pass } = machine();
  pass(100);
  pc.pause();
  pc.setSpeed(SPEEDS[0].cycles);
  pc.step("instruction");
  pc.back(3);
  expect(pc.computer.cyclesPerSecond).toBe(SPEEDS[0].cycles);
});

test("at the end it stops, says so, and can start again", () => {
  // MOV AX,4C03h, INT 21h: end with code 3.
  const { pc, pass } = machine([0xb8, 0x03, 0x4c, 0xcd, 0x21]);
  pass(40);
  expect([pc.running, pc.lockedUp, pc.stop?.reason]).toEqual([false, true, "finished"]);
  expect(pc.ending).toBe("Test ended, with code 3. Programs give a number other than 0 when something went wrong.");
  pc.resume();
  expect(pc.running).toBe(false);
  pc.restart();
  expect([pc.running, pc.lockedUp, pc.stop, pc.ending]).toEqual([true, false, null, ""]);
});

test("ending well needs fewer words", () => {
  const { pc, pass } = machine([0xb8, 0x00, 0x4c, 0xcd, 0x21]);
  pass(40);
  expect(pc.ending).toBe("Test ended.");
});

test("says which request isn't there", () => {
  const { pc, pass } = machine([0xcd, 0x67]);
  pass(40);
  expect(pc.ending).toMatch(/^Test can't go on: the program asked for INT 67.* which isn't there yet\.$/);
});

test("waiting for a key is running", () => {
  // MOV AH,0, INT 16h: wait for a key.
  const { pc, pass } = machine([0xb4, 0x00, 0xcd, 0x16, 0xeb, 0xfa]);
  pass(500);
  expect([pc.running, pc.stop]).toEqual([true, null]);
});

test("files stay when it starts again, and changed ones are worth keeping", () => {
  const { pc, pass } = machine([
    0xb4, 0x3c, 0x31, 0xc9, 0xba, 0x0a, 0x01, 0xcd, 0x21, 0xf4, // make a file with the name at 010A
    0x4e, 0x45, 0x57, 0x2e, 0x54, 0x58, 0x54, 0, // NEW.TXT
  ]);
  expect(pc.unsaved).toEqual([]);
  pass(40);
  expect(pc.files.map(({ name }) => name)).toEqual(["TEST.COM", "NEW.TXT"]);
  expect(pc.unsaved).toEqual(["NEW.TXT"]);
  pc.took("NEW.TXT");
  expect(pc.unsaved).toEqual([]);
  pc.restart();
  expect(pc.files.map(({ name }) => name)).toEqual(["TEST.COM", "NEW.TXT"]);
});

test("another of its files can run, and finds the rest", () => {
  const { pc, pass } = machine([0xb8, 0x00, 0x4c, 0xcd, 0x21]);
  pc.addFile("OTHER.COM", Uint8Array.from([0xeb, 0xfe]));
  pass(40);
  pc.run("OTHER.COM", "/now");
  expect([pc.title, pc.name, pc.typed, pc.running]).toEqual(["OTHER.COM", "OTHER.COM", "/now", true]);
});

test("a file that can't run says why, and what runs goes on", () => {
  const { pc } = machine();
  pc.addFile("BAD.EXE", new Uint8Array(0));
  expect(() => pc.run("BAD.EXE")).toThrow("the file is empty");
  expect([pc.title, pc.running]).toEqual(["Test", true]);
});

test("on a slow computer it says how fast it goes", () => {
  const { pc, pass } = machine(undefined, null, 40);
  pass(3000);
  expect(pc.actualSpeed).toBeLessThan(1);
});
