import { expect, test } from "vitest";
import { cardsOf, isGroup, stacked, TABS, VIEWS, viewOn, type Card, type Part, type Setting } from "../src/lib/views";

const C64: Setting = { computer: "c64", hasSource: true, hasLesson: false, isWide: false };
const NES: Setting = { ...C64, computer: "nes" };

/** Every card of a view, wherever it is. */
function cardsIn(id: keyof typeof VIEWS): Card[] {
  const { bar, top, body, foot } = VIEWS[id];
  return [...bar, ...top, ...cardsOf(body), ...foot];
}

const panels = (id: keyof typeof VIEWS) =>
  cardsIn(id).flatMap((card) => card.panels);

test("every view has the screen and the controls, and no panel twice", () => {
  for (const id of Object.keys(VIEWS) as (keyof typeof VIEWS)[]) {
    expect(panels(id)).toContain("screen");
    expect(panels(id)).toContain("controls");
    expect(new Set(panels(id)).size).toBe(panels(id).length);
  }
});

test("Inside shows everything there is to see", () => {
  for (const panel of ["registers", "code", "graph", "source", "next", "calls", "ran", "here", "uses", "breakpoints", "variables", "routines", "map", "bytes", "bus", "stack", "chips", "sprites", "line", "lookup", "strip", "status"]) {
    expect(panels("inside")).toContain(panel);
  }
});

test("the controls are across the top of every view", () => {
  for (const view of Object.values(VIEWS)) {
    expect(view.bar.flatMap((card) => card.panels)).toEqual(["controls"]);
    expect(stacked(view, true)[0].panels).toEqual(["controls"]);
    expect(stacked(view, true)[1].panels).toEqual(["screen"]);
  }
});

test("stacked on a phone, the screen comes first, its controls next, then the processor", () => {
  for (const id of Object.keys(VIEWS) as (keyof typeof VIEWS)[]) {
    const order = stacked(VIEWS[id]);
    expect(order[0].panels).toEqual(["screen"]);
    expect(order[1].panels).toEqual(["controls"]);
    expect(order.flatMap((card) => card.panels).sort()).toEqual(panels(id).sort());
  }
  expect(stacked(viewOn("play", C64))[2].panels).toContain("processor");
  for (const id of ["split", "inside"] as const) {
    expect(stacked(viewOn(id, C64)).slice(2, 6).map(({ panels }) => panels[0])).toEqual(["status", "registers", "next", "code"]);
  }
});

test("Split and Inside are one window, with all of memory across the top and a status line under it", () => {
  for (const id of ["split", "inside"] as const) {
    const { isWindow, top, foot } = VIEWS[id];
    expect([isWindow, top[0].panels, foot[0].panels]).toEqual([true, ["strip"], ["status"]]);
  }
  expect(VIEWS.play.isWindow).toBe(false);
});

test("Inside shows code, registers, the stack, memory and the screen without opening a tab", () => {
  const first = cardsOf(viewOn("inside", { ...C64, isWide: true }).body).flatMap(({ panels, tabs }) => (tabs ? panels.slice(0, 1) : panels));
  for (const panel of ["code", "source", "next", "registers", "stack", "bytes", "screen", "routines", "here"]) expect(first).toContain(panel);
});

test("every panel in a tab has a name for it", () => {
  const cards = (["play", "split", "inside"] as const).flatMap(cardsIn);
  for (const name of cards.filter(({ tabs }) => tabs).flatMap(({ panels }) => panels)) expect(TABS[name], name).toBeTruthy();
});

const tabs = (id: "split" | "inside", setting: Setting) =>
  cardsOf(viewOn(id, setting).body).find((card) => card.tabs && card.panels.includes("bytes"))!;

test("only a C64 has the panels about its video chip, and Memory still opens first", () => {
  expect(tabs("split", C64).panels).toEqual(["bytes", "map", "sprites", "sound", "lookup"]);
  expect(tabs("inside", C64).panels).toEqual(["bytes", "map", "sprites", "line", "sound", "bus", "chips", "lookup"]);
});

test("an NES's own panels go first", () => {
  expect(tabs("split", NES).panels).toEqual(["cartridge", "tiles", "sound", "bytes", "map", "lookup"]);
  expect(tabs("inside", NES).panels).toEqual(["cartridge", "tiles", "sound", "bytes", "map", "bus", "chips", "lookup"]);
});

/** The groups that some panel is in, from the outside in, and its card. */
function around(part: Part, panel: string): Part[] {
  if (!isGroup(part)) return part.panels.some((name) => name === panel) ? [part] : [];
  const inside = part.parts.map((inner) => around(inner, panel)).find(({ length }) => length > 0);
  return inside ? [part, ...inside] : [];
}

test("the row with the cartridge is taller than the same row on a C64", () => {
  const heights = (id: "split" | "inside", setting: Setting) =>
    around(viewOn(id, setting).body, "bytes")
      .filter((_, index, all) => index > 0 && isGroup(all[index - 1]) && (all[index - 1] as { way: string }).way === "down")
      .map(({ grow }) => grow);
  expect([heights("split", C64), heights("split", NES)]).toEqual([[3], [5]]);
  expect([heights("inside", C64), heights("inside", NES)]).toEqual([[4], [6]]);
});

test("a view is only what it says, so making one for a computer leaves it as it was", () => {
  const before = JSON.stringify(VIEWS);
  viewOn("inside", NES);
  viewOn("inside", C64);
  expect(JSON.stringify(VIEWS)).toBe(before);
});

const codeIn = (id: "split" | "inside", setting: Setting) =>
  cardsOf(viewOn(id, setting).body)
    .filter(({ panels }) => panels.includes("code") || panels.includes("source"))
    .map(({ id, panels, tabs, grow }) => ({ id, panels, tabs, grow }));

test("the graph and the source have tabs beside the code, or with enough room in Inside, the source a place of its own", () => {
  const inTabs = [{ panels: ["code", "graph", "source"], tabs: true }];
  expect(codeIn("split", C64)).toMatchObject(inTabs);
  expect(codeIn("split", { ...C64, isWide: true })).toMatchObject(inTabs);
  expect(codeIn("inside", C64)).toMatchObject(inTabs);
  const [{ id }] = codeIn("inside", C64);
  expect(codeIn("inside", { ...C64, isWide: true })).toEqual([
    { id: `${id} code`, panels: ["code", "graph"], tabs: true, grow: 8 },
    { id: `${id} source`, panels: ["source"], tabs: undefined, grow: 7 },
  ]);
});

test("without source, the code and its graph have all that room", () => {
  for (const id of ["split", "inside"] as const) {
    for (const isWide of [true, false]) {
      expect(codeIn(id, { ...C64, hasSource: false, isWide })).toMatchObject([{ panels: ["code", "graph"], tabs: true }]);
    }
  }
});

test("a lesson has a pane only while there is one, at the left, and on a phone after the controls", () => {
  for (const computer of ["c64", "nes", "pc"] as const) {
    for (const id of Object.keys(VIEWS) as (keyof typeof VIEWS)[]) {
      const setting: Setting = { ...C64, computer };
      const has = (setting: Setting) => cardsOf(viewOn(id, setting).body).some(({ panels }) => panels.includes("lesson"));
      expect([has(setting), has({ ...setting, hasLesson: true })], `${computer} ${id}`).toEqual([false, true]);
      const view = viewOn(id, { ...setting, hasLesson: true });
      expect(stacked(view)[2].panels[0]).toBe("lesson");
      if (id !== "play") expect(cardsOf(view.body)[0].panels[0]).toBe("lesson");
    }
  }
});
