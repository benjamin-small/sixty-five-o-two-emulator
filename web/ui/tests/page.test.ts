import { programs } from "emu6502-wasm";
import { beforeEach, expect, test } from "vitest";
import { Machine } from "../src/lib/machine.svelte";
import { Page } from "../src/lib/page.svelte";
import { cardsOf, VIEWS } from "../src/lib/views";
import { pressInCode } from "../src/lib/code-keys";
import { usedHere, whereIn } from "../src/lib/uses";
import { bundled } from "./bundled";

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
  const cards = [VIEWS.split, VIEWS.inside].flatMap(({ body }) => cardsOf(body));
  const holders = cards.filter(({ tabs, panels }) => tabs && panels.includes("bytes"));
  expect(holders).toHaveLength(2);
  for (const card of holders) page.openTab(card, "map");
  page.showByte(0xd020);
  expect(page.selected).toBe(0xd020);
  expect(holders.map((card) => page.tab(card))).toEqual(["bytes", "bytes"]);
});

test("a tab that another view doesn't have leaves its first one open", () => {
  const holds = (id: "split" | "inside") =>
    cardsOf(VIEWS[id].body).find(({ panels }) => panels[0] === "bytes")!;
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

const press = (key: string, held: Partial<KeyboardEvent> = {}) =>
  pressInCode(machine, page, { key, ctrlKey: false, shiftKey: false, altKey: false, metaKey: false, repeat: false, ...held } as KeyboardEvent);
const at = (name: string) => machine.names.find(name)!;
/** The first instruction that uses something, by its name. */
const userOf = (name: string) => page.usesOf(at(name))[0].by;

test("Escape goes back to the jump, and then to the processor", () => {
  machine.pause();
  page.keepUp();
  const jump = userOf("take_turnip");
  page.goToCode(jump);
  // That was a jump too. Start from here.
  page.goBack();
  page.choose(jump);
  press("Enter");
  expect(page.code.line).toBe(at("take_turnip"));
  press("Escape");
  expect(page.code.line).toBe(jump);
  press("Escape");
  expect([page.code.line, page.code.following, page.about]).toEqual([null, true, null]);
});

test("choosing a line marks what it names, and pointing at something else marks that instead", () => {
  machine.pause();
  page.choose(userOf("raider_spot"));
  const spot = at("raider_spot");
  expect(page.about).toBe(spot);
  // All of its bytes.
  expect(page.marked).toEqual({ first: spot, last: spot + machine.names.extent(spot) - 1 });
  expect([page.isMarked(spot + 1), page.isMarked(spot - 1), page.isMarked(null)]).toEqual([true, false, false]);
  page.pointed = at("take_turnip");
  expect(page.isMarked(spot)).toBe(false);
  page.pointed = null;
  expect(page.isMarked(spot)).toBe(true);
});

test("X asks what uses the thing a line names, and with Shift, the line itself", () => {
  machine.pause();
  page.view = "split";
  const line = userOf("raider_spot");
  page.choose(line);
  press("x");
  expect([page.about, page.wantsFocus]).toEqual([at("raider_spot"), "uses"]);
  const card = cardsOf(page.layout.body).find(({ panels }) => panels.includes("uses"))!;
  expect(page.tab(card)).toBe("uses");
  press("X", { shiftKey: true });
  expect(page.about).toBe(machine.names.routineStart(line));
});

test("every way that something is used is listed, for all of its bytes", async () => {
  machine.start(bundled("pellet-eater"));
  machine.pause();
  const uses = page.usesOf(at("lives"));
  expect(uses.map(({ kind }) => kind)).toContain("change");
  expect(uses.every(({ address }) => address === at("lives"))).toBe(true);
  for (const { by } of uses) expect(whereIn(machine, by)).toMatch(/^[a-z_0-9]+(\+[0-9A-F]+)?$/);
  machine.start(bundled("turnip-patrol"));
  machine.pause();
  expect(page.usesOf(at("take_turnip")).map(({ by, kind }) => [whereIn(machine, by), kind])).toEqual([["pull+8", "call"]]);
});

test("Used here lists what a routine names, and which byte X would get to", () => {
  machine.pause();
  const pull = at("pull");
  const names = () => usedHere(machine, page, pull)!.map(({ name }) => name);
  expect(names()).toEqual(["raider_time", "raider_spot", "raider_state"]);
  expect(usedHere(machine, page, pull)!.every(({ pointedAt }) => pointedAt.length === 0)).toBe(true);
  machine.changeRegister("pc", pull);
  machine.changeRegister("x", 1);
  expect(usedHere(machine, page, pull)!.map(({ pointedAt }) => pointedAt)).toEqual([[1], [1], [1]]);
  // The KERNAL isn't in any routine we know.
  expect(usedHere(machine, page, 0xe544)).toBeNull();
});

test("the source is in step with the code, both ways", async () => {
  machine.pause();
  page.keepUp();
  await page.fetchSource();
  const { files } = page.source!;
  const text = () => {
    const { file, line } = page.sourceLine!;
    return files[file].lines[line - 1].trim();
  };
  page.choose(userOf("take_turnip"));
  expect(text()).toBe("jsr take_turnip");

  const file = files.findIndex(({ name }) => name === "patch.s");
  const line = files[file].lines.indexOf("take_turnip:") + 1;
  page.chooseSource({ file, line });
  expect([text(), page.code.line, page.wanted]).toEqual(["take_turnip:", at("take_turnip"), at("take_turnip")]);
  // Then on in the code.
  page.choose(at("take_turnip") + 2);
  expect(text()).toMatch(/^beq set_spot/);
});

test("a line of source in another bank shows that bank", async () => {
  machine.start(bundled("deep-roots"));
  page.keepUp();
  await page.fetchSource();
  const other = machine.names.everything.find(({ bank, code }) => code && bank !== undefined && bank !== machine.nes!.bankAt(0x8000) && bank !== 7)!;
  const place = page.lineOf(other.address, other.bank)!;
  page.chooseSource(place);
  expect([machine.lookingAt, page.code.line]).toEqual([other.bank, other.address]);
  expect(page.sourceLine).toMatchObject(place);
});

test("another program has other source, and someone's own has none", async () => {
  await page.fetchSource();
  expect(page.source!.files[0].path).toBe("roms/turnip-patrol/main.s");
  machine.start(bundled("koi-pond"));
  page.keepUp();
  expect(page.source).toBeNull();
  const fetching = page.fetchSource();
  // It came too late.
  machine.startAtPrompt();
  page.keepUp();
  await fetching;
  expect([page.source, page.sourceFailed]).toEqual([null, false]);
  await page.fetchSource();
  expect(page.source).toBeNull();
});
