import { beforeEach, expect, test } from "vitest";
import { Machine } from "../src/lib/machine.svelte";

const REFRESH = 1000 / 60;
let machine: Machine;
let now: number;

const shown = () => machine.c64.text().join("\n");

beforeEach(() => {
  now = 0;
  machine = new Machine(() => 0);
  machine.startAtPrompt();
  while (!shown().includes("READY.")) machine.refresh((now += REFRESH));
});

interface Typing {
  /** Milliseconds from one key to the next. */
  every: number;
  /** How long each key is down. */
  held: number;
  /** How long the page stalls once, 50 ms after the first key. */
  stall?: number;
}

/** Type as a browser would report it, and return what the C64 shows. */
function type(text: string, { every, held, stall = 0 }: Typing): string {
  const start = now;
  const events = [...text].flatMap((key, index) => {
    // A key on the keyboard keeps its code, whatever character it makes.
    const press = { code: `Key${key}`, key, ctrlKey: false, metaKey: false, altKey: false, repeat: false };
    const down = start + index * every;
    // To press a key twice, it has to come up in between.
    const again = text[index + 1] === key;
    const up = down + (again ? Math.min(held, every / 2) : held);
    return [
      { at: down, send: () => machine.input.keyDown(press, machine.c64.cpu.cycles) },
      { at: up, send: () => machine.input.keyUp(press, machine.c64.cpu.cycles) },
    ];
  });
  events.sort((one, other) => one.at - other.at);
  while (now < start + text.length * every + 3000) {
    const stalls = stall > 0 && now >= start + 50;
    now += stalls ? stall : REFRESH;
    if (stalls) stall = 0;
    while (events.length > 0 && events[0].at <= now) events.shift()!.send();
    machine.refresh(now);
  }
  const typed = shown().split("READY.")[1];
  return typed.replace(/[^\x21-\x7e]+/g, " ").trim();
}

const LINE = 'PRINT "HELLO"';

test("ordinary typing", () => {
  expect(type(LINE, { every: 120, held: 80 })).toBe(LINE);
});

for (const stall of [100, 200, 400]) {
  test(`nothing is lost when the page stalls for ${stall} ms`, () => {
    expect(type(LINE, { every: 120, held: 5, stall })).toBe(LINE);
  });
}

test("nothing is lost when typing very fast", () => {
  expect(type(LINE, { every: 40, held: 30 })).toBe(LINE);
});

test("nothing is lost when each key is still down as the next goes down", () => {
  expect(type(LINE, { every: 90, held: 130 })).toBe(LINE);
});

test("a letter tapped while another is still down is typed once, and so is the other", () => {
  const send = (kind: "keyDown" | "keyUp", key: string) => {
    const press = { code: `Key${key}`, key, ctrlKey: false, metaKey: false, altKey: false, repeat: false };
    machine.input[kind](press, machine.c64.cpu.cycles);
  };
  const wait = (ms: number) => {
    for (const end = now + ms; now < end; ) machine.refresh((now += REFRESH));
  };
  for (const between of [0, 30, 100]) {
    send("keyDown", "a");
    wait(between);
    send("keyDown", "b");
    wait(between);
    send("keyUp", "b");
    wait(150);
    send("keyUp", "a");
    wait(150);
  }
  expect(shown().split("READY.")[1]).toMatch(/ABABAB[^A-Z]/);
});

test("a whole line arriving at once is typed in order", () => {
  expect(type(LINE, { every: 0, held: 0 })).toBe(LINE);
});
