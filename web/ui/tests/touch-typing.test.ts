import { beforeEach, expect, test } from "vitest";
import { TouchTyping } from "../src/lib/touch-typing";

let typing: TouchTyping;
let box: string;

beforeEach(() => {
  typing = new TouchTyping();
  box = typing.start();
});

/** Change what's in the text box as a phone's keyboard would. */
function change(to: (box: string) => string): string {
  box = to(box);
  const typed = typing.changed(box);
  if (typing.finished) box = typing.start();
  return typed;
}

const add = (text: string) => change((box) => box + text);
const erase = (count = 1) => change((box) => box.slice(0, -count));

test("letters go through as they arrive", () => {
  expect(add("p")).toBe("p");
  expect(add("r")).toBe("r");
  expect(add("int 2+2")).toBe("int 2+2");
});

test("Return ends the line and starts afresh", () => {
  add("run");
  expect(add("\n")).toBe("\n");
  expect(box).toBe(new TouchTyping().start());
  expect(add("a")).toBe("a");
});

test("deleting works, even past what was typed here", () => {
  add("ab");
  expect(erase()).toBe("\b");
  expect(erase()).toBe("\b");
  for (let i = 0; i < 20; i++) expect(erase()).toBe("\b");
  // A held key can take a word at a time.
  add("ab");
  expect(erase(4)).toBe("\b\b\b");
  expect(add("c")).toBe("c");
});

test("a corrected word is typed again from where it differs", () => {
  add("prnit");
  expect(change((box) => box.replace("prnit", "print "))).toBe("\b\b\bint ");
});

test("curly quotes, long dashes and the like are what was typed", () => {
  expect(add("\u201chi\u201d")).toBe('"hi"');
  expect(add("-")).toBe("-");
  expect(change((box) => box.replace(/-$/, "\u2014"))).toBe("-");
  expect(add("\u2026\u2019\u00a0")).toBe("...' ");
  // The phone changes its mind about a quote, once more has been typed.
  expect(change((box) => box.replace("\u201c", '"'))).toBe("");
});

test("two spaces stay two spaces", () => {
  add("a");
  expect(add(" ")).toBe(" ");
  // Phones turn the second into a full stop and a space.
  expect(change((box) => box.slice(0, -1) + ". ")).toBe(" ");
  expect(add("b")).toBe("b");
  expect(erase()).toBe("\b");
  expect(erase()).toBe("\b");
});

test("characters a C64 doesn't have are left out, coming and going", () => {
  expect(add("a\u{1f600}")).toBe("a");
  expect(change((box) => box.replace("\u{1f600}", ""))).toBe("");
  expect(erase()).toBe("\b");
});
