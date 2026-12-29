import { beforeEach, expect, test } from "vitest";
import { Input } from "../src/lib/input";
import { Machine } from "../src/lib/machine.svelte";
import { act, commandFor, letterFor, SHORTCUTS } from "../src/lib/shortcuts";

const press = (key: string, code: string, held: Partial<KeyboardEvent> = {}) =>
  ({ key, code, ctrlKey: false, shiftKey: false, altKey: false, metaKey: false, repeat: false, ...held }) as KeyboardEvent;
const ctrl = (key: string, code: string, held: Partial<KeyboardEvent> = {}) => press(key, code, { ctrlKey: true, ...held });

test("Ctrl and a key works anywhere", () => {
  expect(commandFor(ctrl("\\", "Backslash"))).toBe("run");
  expect(commandFor(ctrl("'", "Quote"))).toBe("over");
  expect(commandFor(ctrl(";", "Semicolon"))).toBe("instruction");
  expect(commandFor(ctrl(",", "Comma"))).toBe("back");
  expect(commandFor(ctrl(":", "Semicolon", { shiftKey: true }))).toBe("out");
});

test("other keys are left alone", () => {
  expect(commandFor(press(";", "Semicolon"))).toBeNull();
  // AltGr counts as Ctrl and Alt on Windows, and types characters.
  expect(commandFor(ctrl("\\", "Minus", { altKey: true }))).toBeNull();
  expect(commandFor(ctrl("\\", "Backslash", { metaKey: true }))).toBeNull();
  expect(commandFor(ctrl("\\", "Backslash", { shiftKey: true }))).toBeNull();
  for (const [key, code] of [["c", "KeyC"], ["v", "KeyV"], ["r", "KeyR"], ["F5", "F5"], ["Control", "ControlLeft"]]) {
    expect(commandFor(ctrl(key, code)), key).toBeNull();
  }
});

test("other keyboard layouts have them where the key is, or by place", () => {
  // French: the semicolon is elsewhere, and its usual place types an M.
  expect(commandFor(ctrl(";", "Comma"))).toBe("instruction");
  expect(commandFor(ctrl("m", "Semicolon"))).toBeNull();
  expect(commandFor(ctrl(",", "KeyM"))).toBe("back");
  // Dvorak: a W where the US comma is.
  expect(commandFor(ctrl("w", "Comma"))).toBeNull();
  // German: letters with dots, and a number sign, where these three are.
  expect(commandFor(ctrl("ö", "Semicolon"))).toBe("instruction");
  expect(commandFor(ctrl("ä", "Quote"))).toBe("over");
  expect(commandFor(ctrl("#", "Backslash"))).toBe("run");
});

test("stepping out works on layouts where Shift makes something else of the semicolon", () => {
  const shift = { shiftKey: true };
  // French and Belgian
  expect(commandFor(ctrl(".", "Comma", shift))).toBe("out");
  // Dvorak
  expect(commandFor(ctrl(":", "KeyZ", shift))).toBe("out");
  // The US key beside it, and letters, stay the browser's.
  expect(commandFor(ctrl(">", "Period", shift))).toBeNull();
  expect(commandFor(ctrl("S", "Semicolon", shift))).toBeNull();
  expect(commandFor(ctrl(".", "Period"))).toBeNull();
});

test("the C64 has no use for any that work anywhere", () => {
  const input = new Input({ joystick() {}, press() {}, release() {} });
  for (const mode of ["joystick", "keyboard"] as const) {
    input.setMode(mode);
    for (const [key, code] of [["\\", "Backslash"], ["'", "Quote"], [";", "Semicolon"], [",", "Comma"]]) {
      expect(input.keyDown(ctrl(key, code), 0)).toBe(false);
    }
  }
});

test("letters in the code are the ones that emu6502 debug has", () => {
  expect(letterFor(press("c", "KeyC"))).toBe("run");
  expect(letterFor(press("s", "KeyS"))).toBe("instruction");
  expect(letterFor(press("S", "KeyS", { shiftKey: true }))).toBe("back");
  expect(letterFor(press("t", "KeyT"))).toBe("cycle");
  expect(letterFor(press("o", "KeyO"))).toBe("over");
  expect(letterFor(press("O", "KeyO", { shiftKey: true }))).toBe("out");
  expect(letterFor(press("f", "KeyF"))).toBe("frame");
  // With Caps Lock on
  expect(letterFor(press("O", "KeyO"))).toBe("over");
  expect(letterFor(press("x", "KeyX"))).toBeNull();
  expect(letterFor(ctrl("c", "KeyC"))).toBeNull();
});

test("no key does two things", () => {
  for (const kind of ["anywhere", "inCode"] as const) {
    const keys = SHORTCUTS.flatMap((it) => it[kind] ?? []);
    expect(new Set(keys).size).toBe(keys.length);
  }
});

let machine: Machine;
beforeEach(() => {
  machine = new Machine();
  machine.refresh(0);
});

test("each does what its button does", () => {
  act(machine, "run");
  expect(machine.running).toBe(false);
  const start = machine.c64.cpu.cycles;
  act(machine, "cycle");
  expect(machine.c64.cpu.cycles).toBe(start + 1);
  act(machine, "instruction");
  expect(machine.c64.cpu.cycles).toBeGreaterThan(start + 1);
  act(machine, "frame");
  expect(machine.c64.cpu.cycles).toBeGreaterThan(start + 1000);
  expect(machine.running).toBe(false);
  act(machine, "run");
  expect(machine.running).toBe(true);
});

test("holding a key steps again, but never undoes a pause or cuts a long step short", () => {
  act(machine, "run", true);
  expect(machine.running).toBe(true);
  act(machine, "over", true);
  expect(machine.running).toBe(true);
  machine.pause();
  const start = machine.c64.cpu.cycles;
  act(machine, "instruction", true);
  expect(machine.c64.cpu.cycles).toBeGreaterThan(start);
});

test("stepping back says so when there is nothing further back", () => {
  machine.restart();
  machine.pause();
  const start = machine.c64.cpu.cycles;
  act(machine, "instruction");
  act(machine, "instruction");
  const at = machine.c64.cpu.cycles;
  act(machine, "instruction");
  act(machine, "back");
  expect(machine.c64.cpu.cycles).toBe(at);
  expect(at).toBeGreaterThan(start);
  expect(machine.problem).toBe("");
  machine.back(1_000_000);
  act(machine, "back");
  expect(machine.problem).toContain("nothing further back");
});

test("a processor that locked up can't be resumed", () => {
  machine.pause();
  machine.lockedUp = true;
  act(machine, "run");
  expect(machine.running).toBe(false);
});
