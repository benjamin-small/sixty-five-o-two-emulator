import { programs } from "emu6502-wasm";
import { beforeEach, expect, test } from "vitest";
import { Machine } from "../src/lib/machine.svelte";
import { Page } from "../src/lib/page.svelte";
import { VIEWS } from "../src/lib/views";

let machine: Machine;
let page: Page;

beforeEach(() => {
  machine = new Machine();
  page = new Page(machine);
});

test("opening an address leaves a program that is already running alone", () => {
  machine.c64.run(1000);
  const before = machine.c64.cpu.cycles;
  page.open("#view=inside&program=turnip-patrol");
  expect(page.view).toBe("inside");
  expect(machine.c64.cpu.cycles).toBe(before);
  expect(page.address).toBe("#view=inside&program=turnip-patrol");
});

test("opening an address starts its program if another one is running", () => {
  machine.startAtPrompt();
  expect(page.address).toBe("#view=play");
  page.open("#view=split&program=nonsense");
  expect(machine.program).toBe(null);
  page.open("#view=split&program=pellet-eater");
  expect(machine.program?.id).toBe("pellet-eater");
});

test("bytes already in view stay where they are", () => {
  page.showing = 64;
  page.goTo(0x0410);
  expect([page.selected, page.top]).toEqual([0x0410, 0x0400]);
  page.goTo(0xd021);
  expect([page.selected, page.top]).toEqual([0xd021, 0xd020]);
  page.goTo(0xffff);
  expect(page.top).toBe(0xffc0);
});

test("goes back to where someone was in the code, and forward again", () => {
  expect([page.canGoBack, page.canGoForward]).toEqual([false, false]);
  page.goToCode(0x0900);
  page.goToCode(0x0a00);
  expect([page.code.line, page.wanted, page.code.following]).toEqual([0x0a00, 0x0a00, false]);
  page.goBack();
  expect(page.code.line).toBe(0x0900);
  page.goBack();
  expect([page.code.line, page.code.following]).toEqual([null, true]);
  page.goBack();
  page.goForward();
  page.goForward();
  expect(page.code.line).toBe(0x0a00);
  page.goBack();
  page.goToCode(0x0b00);
  expect(page.canGoForward).toBe(false);
});

test("goes to the processor when it stops or steps, and not otherwise", () => {
  page.keepUp();
  page.choose(0x0900);
  page.keepUp();
  expect(page.code.line).toBe(0x0900);
  machine.pause();
  page.keepUp();
  expect([page.code.line, page.code.following]).toEqual([null, true]);
  page.choose(0x0900);
  page.keepUp();
  expect(page.code.line).toBe(0x0900);
  machine.step("instruction");
  page.keepUp();
  expect(page.code.following).toBe(true);
});

test("another program starts afresh, but Restart keeps the added variables", () => {
  page.goToCode(0x0900);
  page.watched = [0xd020];
  machine.restart();
  page.keepUp();
  expect([page.canGoBack, page.code.following, page.watched]).toEqual([false, true, [0xd020]]);
  machine.startAtPrompt();
  page.keepUp();
  expect(page.watched).toEqual([]);
});

test("showing a byte opens its tab in every view that has one", () => {
  const cards = [VIEWS.split, VIEWS.inside].flatMap(({ columns }) => columns.flatMap(({ cards }) => cards));
  const holders = cards.filter(({ tabs, panels }) => tabs && panels.includes("bytes"));
  expect(holders).toHaveLength(2);
  for (const card of holders) page.openTab(card, "map");
  page.showByte(0xd020);
  expect(page.selected).toBe(0xd020);
  expect(holders.map((card) => page.tab(card))).toEqual(["bytes", "bytes"]);
});

test("a tab that another view doesn't have leaves its first one open", () => {
  const holds = (id: "split" | "inside") =>
    VIEWS[id].columns.flatMap(({ cards }) => cards).find(({ panels }) => panels[0] === "bytes")!;
  page.openTab(holds("inside"), "chips");
  expect(page.tab(holds("inside"))).toBe("chips");
  expect(page.tab(holds("split"))).toBe("bytes");
});

test("the chosen sprite is forgotten with its program", () => {
  page.sprite = 3;
  machine.start(programs().find(({ id }) => id === "pellet-eater")!);
  page.keepUp();
  expect(page.sprite).toBe(null);
});
