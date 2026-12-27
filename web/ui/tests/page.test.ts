import { beforeEach, expect, test } from "vitest";
import { Machine } from "../src/lib/machine.svelte";
import { Page } from "../src/lib/page.svelte";

let machine: Machine;
let page: Page;

beforeEach(() => {
  machine = new Machine();
  page = new Page(machine);
});

test("opening an address leaves a program that is already running alone", () => {
  machine.c64.run(1000);
  const before = machine.c64.cpu.cycles;
  page.open("#view=inside&program=pellet-eater");
  expect(page.view).toBe("inside");
  expect(machine.c64.cpu.cycles).toBe(before);
  expect(page.address).toBe("#view=inside&program=pellet-eater");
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
