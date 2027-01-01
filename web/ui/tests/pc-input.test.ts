import { beforeEach, expect, test } from "vitest";
import { type Press, PcInput } from "../src/lib/pc-input";

let sent: string[];
let input: PcInput;
/** Ticks in the PC. A picture takes 100. */
let now: number;

beforeEach(() => {
  sent = [];
  now = 0;
  input = new PcInput({ press: (key) => sent.push(`+${key}`), release: (key) => sent.push(`-${key}`) }, () => 100);
});

const event = (code: string, more: Partial<Press> = {}): Press => ({
  code, ctrlKey: false, altKey: false, metaKey: false, shiftKey: false, repeat: false, ...more,
});
const down = (code: string, more: Partial<Press> = {}) => input.keyDown(event(code, more), now);
const up = (code: string) => input.keyUp(event(code), now);
const pass = (ticks: number) => input.settle((now += ticks));

test("keys go by their place, whatever they type", () => {
  expect(down("KeyQ")).toBe(true);
  expect(down("ArrowLeft")).toBe(true);
  expect(down("ShiftRight", { shiftKey: true })).toBe(true);
  expect(down("Numpad4")).toBe(true);
  expect(sent).toEqual(["+q", "+left", "+right shift", "+keypad 4"]);
});

test("Tab, Escape and the function keys reach a game", () => {
  for (const code of ["Tab", "Escape", "F1", "F5", "F10"]) expect(down(code)).toBe(true);
  expect(sent).toEqual(["+tab", "+escape", "+f1", "+f5", "+f10"]);
});

test("the browser keeps what people need to leave and to look closer", () => {
  expect(down("Tab", { shiftKey: true })).toBe(false);
  for (const code of ["F11", "F12"]) expect(down(code)).toBe(false);
  for (const code of ["KeyR", "KeyT", "KeyW", "KeyN", "KeyL", "Tab", "Minus", "Equal", "Digit0"]) {
    expect(down(code, { ctrlKey: true })).toBe(false);
  }
  for (const code of ["KeyC", "ArrowLeft", "Space"]) expect(down(code, { metaKey: true })).toBe(false);
  expect(down("AudioVolumeUp")).toBe(false);
  expect(sent).toEqual([]);
});

test("Ctrl and Alt are keys too, as many games fire and jump with them", () => {
  expect(down("ControlLeft", { ctrlKey: true })).toBe(true);
  expect(down("ArrowRight", { ctrlKey: true })).toBe(true);
  expect(down("AltLeft", { ctrlKey: true, altKey: true })).toBe(true);
  expect(down("ArrowLeft", { altKey: true })).toBe(true);
  expect(sent).toEqual(["+ctrl", "+right", "+alt", "+left"]);
});

test("a quick tap is held for three pictures, so that a game that looks once a picture sees it", () => {
  down("Space");
  up("Space");
  expect(sent).toEqual(["+space"]);
  pass(299);
  expect(sent).toEqual(["+space"]);
  pass(1);
  expect(sent).toEqual(["+space", "-space"]);
});

test("a key that was down for longer comes up at once", () => {
  down("Space");
  pass(300);
  up("Space");
  expect(sent).toEqual(["+space", "-space"]);
});

test("a second tap isn't swallowed by the first", () => {
  down("KeyA");
  up("KeyA");
  down("KeyA");
  expect(sent).toEqual(["+a", "-a", "+a"]);
  pass(300);
  expect(sent).toEqual(["+a", "-a", "+a"]);
});

test("Shift that came up quickly doesn't reach the next key", () => {
  down("ShiftLeft");
  down("KeyH");
  up("KeyH");
  up("ShiftLeft");
  // Three pictures haven't passed, so both are still held for games.
  expect(sent).toEqual(["+shift", "+h"]);
  down("KeyI");
  expect(sent).toEqual(["+shift", "+h", "-shift", "+i"]);
});

test("holding a key repeats it, but no more often than a PC's keyboard did", () => {
  down("KeyA");
  for (let time = 0; time < 700; time += 35) {
    pass(35);
    down("KeyA", { repeat: true });
  }
  // Seven pictures apart, which is ten times a second.
  expect(sent.filter((it) => it === "+a")).toHaveLength(2);
});

test("a repeat of a key that isn't down is a press", () => {
  // It went down while something else had the keyboard.
  down("KeyA", { repeat: true });
  expect(sent).toEqual(["+a"]);
});

test("losing the keyboard releases what is down, but not what a finger holds", () => {
  down("KeyA");
  input.push("left", now);
  input.releaseKeys();
  expect(sent).toEqual(["+a", "+left", "-a"]);
  up("KeyA");
  input.letGo("left", now);
  pass(300);
  expect(sent).toEqual(["+a", "+left", "-a", "-left"]);
});

test("the Mac's Command key hides other keys coming up, so they all do with it", () => {
  down("ArrowLeft");
  down("MetaLeft", { metaKey: true });
  up("MetaLeft");
  expect(sent).toEqual(["+left", "-left"]);
});

test("one key that is held by a finger and the keyboard stays down for both", () => {
  input.push("left", now);
  down("ArrowLeft");
  pass(300);
  input.letGo("left", now);
  expect(sent).toEqual(["+left"]);
  up("ArrowLeft");
  expect(sent).toEqual(["+left", "-left"]);
});

test("going back forgets what was only waiting to come up", () => {
  now = 5000;
  down("KeyA");
  up("KeyA");
  input.type("bc", now, (character) => ({ key: character as "b", shift: false }));
  sent = [];
  input.goBack((now = 1000));
  pass(1000);
  // The PC has the keys of that time, and nothing here changes them.
  expect(sent).toEqual([]);
});

test("running on after going back leaves only the keys that are down now", () => {
  down("KeyA");
  input.push("left", now);
  sent = [];
  input.goBack(now);
  input.match(["a", "right"]);
  expect(sent).toEqual(["-right", "+left"]);
});

test("text is typed a key a picture, with shift where it needs that", () => {
  input.type("aB\b", now, (character) => ({ key: character.toLowerCase() as "a", shift: character === "B" }));
  expect(sent).toEqual(["+a", "-a"]);
  pass(99);
  expect(sent).toHaveLength(2);
  pass(1);
  expect(sent.slice(2)).toEqual(["+shift", "+b", "-b", "-shift"]);
  pass(100);
  expect(sent.slice(6)).toEqual(["+backspace", "-backspace"]);
  pass(1000);
  expect(sent).toHaveLength(8);
});
