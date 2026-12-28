import type { JoystickState, KeyName } from "emu6502-wasm";
import { beforeEach, expect, test } from "vitest";
import { Input, type KeyPress } from "../src/lib/input";

const FRAME = 63 * 312;
let joystick: JoystickState;
let keys: Set<KeyName>;
let input: Input;

beforeEach(() => {
  joystick = { up: false, down: false, left: false, right: false, fire: false };
  keys = new Set();
  input = new Input({
    joystick: (state) => (joystick = state),
    press: (key) => keys.add(key),
    release: (key) => keys.delete(key),
  });
});

function press(code: string, key = code, more: Partial<KeyPress> = {}): KeyPress {
  return { code, key, ctrlKey: false, metaKey: false, altKey: false, repeat: false, ...more };
}

test("arrows, WASD and Space push the joystick", () => {
  for (const [code, way] of [
    ["ArrowLeft", "left"], ["ArrowUp", "up"], ["KeyD", "right"], ["KeyS", "down"], ["Space", "fire"],
  ] as const) {
    expect(input.keyDown(press(code), 0)).toBe(true);
    expect(joystick[way]).toBe(true);
    input.keyUp(press(code), 10 * FRAME);
    expect(joystick[way]).toBe(false);
  }
});

test("a quick tap lasts three frames", () => {
  input.keyDown(press("ArrowLeft"), 1000);
  input.keyUp(press("ArrowLeft"), 1500);
  input.settle(1000 + 3 * FRAME - 1);
  expect(joystick.left).toBe(true);
  input.settle(1000 + 3 * FRAME);
  expect(joystick.left).toBe(false);
});

test("pressing again during a tap's extra time keeps it held", () => {
  input.keyDown(press("ArrowLeft"), 0);
  input.keyUp(press("ArrowLeft"), 100);
  input.keyDown(press("ArrowLeft"), 200);
  input.settle(100 * FRAME);
  expect(joystick.left).toBe(true);
});

test("two keys for one direction don't let go of it early", () => {
  input.keyDown(press("ArrowLeft"), 0);
  input.keyDown(press("KeyA"), 0);
  input.keyUp(press("KeyA"), 10 * FRAME);
  expect(joystick.left).toBe(true);
});

test("a tap in a new direction ends a tap in the opposite one", () => {
  input.keyDown(press("ArrowLeft"), 0);
  input.keyUp(press("ArrowLeft"), 10);
  input.keyDown(press("ArrowRight"), 20);
  expect(joystick).toMatchObject({ left: false, right: true });
});

test("in joystick mode the other keys still type", () => {
  input.keyDown(press("KeyP", "p"), 0);
  expect([...keys]).toEqual(["P"]);
  input.keyUp(press("KeyP", "p"), 10 * FRAME);
  expect(keys.size).toBe(0);
});

test("in keyboard mode everything types", () => {
  input.setMode("keyboard");
  input.keyDown(press("KeyA", "a"), 0);
  input.keyDown(press("Space", " "), 0);
  // One at a time, though both are held: a C64 would miss the second.
  expect([...keys]).toEqual(["A"]);
  input.settle(3 * FRAME);
  expect([...keys]).toEqual(["Space"]);
  input.settle(100 * FRAME);
  expect([...keys]).toEqual(["Space"]);
  expect(joystick.fire).toBe(false);
});

test("characters that need shift on a C64 hold it", () => {
  input.setMode("keyboard");
  input.keyDown(press("Quote", '"'), 0);
  // Shift goes down first, so the C64 can't see the key without it.
  expect([...keys]).toEqual(["LeftShift"]);
  input.settle(2 * FRAME);
  expect([...keys].sort()).toEqual(["LeftShift", "Two"]);
  // Letting go of shift first changes what the browser calls the key.
  input.keyUp(press("Quote", "'"), 10 * FRAME);
  expect(keys.size).toBe(0);
});

test("keys the C64 names differently", () => {
  input.setMode("keyboard");
  let now = 0;
  for (const [code, expected] of [
    ["Enter", ["Return"]], ["Backspace", ["Delete"]], ["Escape", ["RunStop"]],
    ["ArrowDown", ["CursorDown"]], ["ArrowLeft", ["CursorRight", "LeftShift"]],
    ["F1", ["F1"]], ["F2", ["F1", "LeftShift"]], ["Home", ["Home"]],
  ] as const) {
    input.keyDown(press(code), (now += 10 * FRAME));
    input.settle((now += 2 * FRAME));
    expect([...keys].sort(), code).toEqual(expected);
    input.keyUp(press(code), (now += 10 * FRAME));
    expect(keys.size, code).toBe(0);
  }
});

test("shift comes up before the next key goes down", () => {
  input.setMode("keyboard");
  input.keyDown(press("Quote", '"'), 0);
  input.settle(2 * FRAME);
  input.keyDown(press("KeyH", "h"), 3 * FRAME);
  input.settle(5 * FRAME);
  expect(keys.size).toBe(0);
  input.settle(7 * FRAME);
  expect([...keys]).toEqual(["H"]);
});

test("a key held down gives way to another that shares its C64 key", () => {
  input.setMode("keyboard");
  input.keyDown(press("ArrowRight"), 0);
  input.keyDown(press("ArrowLeft"), 5 * FRAME);
  expect([...keys]).toEqual(["LeftShift"]);
  input.settle(7 * FRAME);
  expect([...keys].sort()).toEqual(["CursorRight", "LeftShift"]);
  input.keyUp(press("ArrowRight"), 20 * FRAME);
  expect(keys.size).toBe(2);
  input.keyUp(press("ArrowLeft"), 21 * FRAME);
  expect(keys.size).toBe(0);
});

test("what was typed still arrives after leaving the screen, and is let go", () => {
  input.setMode("keyboard");
  input.keyDown(press("KeyO", "o"), 0);
  input.keyDown(press("KeyK", "k"), 0);
  input.releaseKeys();
  input.settle(3 * FRAME);
  expect([...keys]).toEqual(["K"]);
  input.settle(6 * FRAME);
  expect(keys.size).toBe(0);
});

test("starting something else forgets what was waiting", () => {
  input.setMode("keyboard");
  input.keyDown(press("KeyO", "o"), 0);
  input.keyDown(press("KeyK", "k"), 0);
  input.releaseAll();
  input.settle(100 * FRAME);
  expect(keys.size).toBe(0);
});

test("leaves Tab, shortcuts and unknown keys to the browser", () => {
  input.setMode("keyboard");
  expect(input.keyDown(press("Tab"), 0)).toBe(false);
  expect(input.keyDown(press("KeyR", "r", { metaKey: true }), 0)).toBe(false);
  expect(input.keyDown(press("KeyL", "l", { ctrlKey: true }), 0)).toBe(false);
  expect(input.keyDown(press("VolumeUp"), 0)).toBe(false);
  expect(keys.size).toBe(0);
});

test("a held key's repeats are swallowed", () => {
  input.keyDown(press("ArrowLeft"), 0);
  expect(input.keyDown(press("ArrowLeft", "ArrowLeft", { repeat: true }), 5)).toBe(true);
});

test("touch buttons push the joystick in either mode", () => {
  input.setMode("keyboard");
  input.push("fire", 0);
  expect(joystick.fire).toBe(true);
  input.letGo("fire", 10 * FRAME);
  expect(joystick.fire).toBe(false);
});

test("text from a touch screen's keyboard is typed one key at a time", () => {
  const typed: string[] = [];
  input = new Input({
    joystick: () => {},
    press: (key) => typed.push(key),
    release: (key) => typed.push(`-${key}`),
  });
  input.setMode("keyboard");
  input.type('a"\b\n', 0);
  for (let frame = 0; frame < 60; frame++) input.settle(frame * FRAME);
  expect(typed).toEqual([
    "A", "-A", "LeftShift", "Two", "-LeftShift", "-Two", "Delete", "-Delete", "Return", "-Return",
  ]);
});

test("a touch button for a C64 key holds it until it is let go", () => {
  input.setMode("keyboard");
  input.pushKeys(["LeftShift", "CursorDown"], 0);
  for (let frame = 0; frame < 20; frame++) input.settle(frame * FRAME);
  expect([...keys].sort()).toEqual(["CursorDown", "LeftShift"]);
  input.letGoKeys(["LeftShift", "CursorDown"], 20 * FRAME);
  expect(keys.size).toBe(0);
});

test("letting go of everything happens at once", () => {
  input.keyDown(press("ArrowLeft"), 0);
  input.keyDown(press("KeyP", "p"), 0);
  input.releaseAll();
  expect(joystick.left).toBe(false);
  expect(keys.size).toBe(0);
});

test("leaving the screen lets go of the keys, but not a touch button", () => {
  input.keyDown(press("ArrowLeft"), 0);
  input.push("fire", 0); // Touching a button is what takes the focus away.
  input.releaseKeys();
  expect(joystick.left).toBe(false);
  expect(joystick.fire).toBe(true);
});
