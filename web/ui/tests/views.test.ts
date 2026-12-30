import { expect, test } from "vitest";
import { stacked, TABS, VIEWS, viewOn } from "../src/lib/views";

const panels = (id: keyof typeof VIEWS) =>
  [...VIEWS[id].columns, { cards: VIEWS[id].bar }].flatMap(({ cards }) => cards.flatMap((card) => card.panels));

test("every view has the screen and the controls, and no panel twice", () => {
  for (const id of Object.keys(VIEWS) as (keyof typeof VIEWS)[]) {
    expect(panels(id)).toContain("screen");
    expect(panels(id)).toContain("controls");
    expect(new Set(panels(id)).size).toBe(panels(id).length);
  }
});

test("Inside shows everything there is to see", () => {
  for (const panel of ["processor", "code", "trail", "breakpoints", "variables", "routines", "map", "bytes", "bus", "stack", "chips", "sprites", "line"]) {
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

test("stacked on a phone, the screen comes first and its controls next", () => {
  for (const id of Object.keys(VIEWS) as (keyof typeof VIEWS)[]) {
    const order = stacked(VIEWS[id]).flatMap((card) => card.panels);
    expect(order[0]).toBe("screen");
    expect([...order].sort()).toEqual(panels(id).sort());
  }
  for (const id of Object.keys(VIEWS) as (keyof typeof VIEWS)[]) {
    expect(stacked(VIEWS[id])[1].panels).toEqual(["controls"]);
    expect(stacked(VIEWS[id])[2].panels).toContain("processor");
  }
});

test("every panel in a tab has a name for it", () => {
  const cards = Object.values(VIEWS).flatMap(({ columns }) => columns.flatMap(({ cards }) => cards));
  for (const name of cards.filter(({ tabs }) => tabs).flatMap(({ panels }) => panels)) expect(TABS[name], name).toBeTruthy();
});

test("only a C64 has the panels about its video chip, and Memory still opens first", () => {
  const tabs = (id: "split" | "inside", computer: "c64" | "nes") =>
    viewOn(id, computer).columns.flatMap(({ cards }) => cards).find((card) => card.tabs && card.panels.includes("bytes"))!;
  expect(tabs("split", "c64").panels).toEqual(["bytes", "map", "sprites", "sound"]);
  expect(tabs("inside", "c64").panels).toEqual(["bytes", "map", "sprites", "line", "sound", "bus", "stack", "chips", "routines"]);
  expect(tabs("split", "c64").grow).toBe(VIEWS.split.columns[0].cards[1].grow);
  // The NES's own go first, as before.
  expect(tabs("split", "nes").panels).toEqual(["cartridge", "tiles", "sound", "bytes", "map"]);
  expect(tabs("inside", "nes").panels).toEqual(["cartridge", "tiles", "sound", "bytes", "map", "bus", "stack", "chips", "routines"]);
  expect([tabs("split", "nes").grow, tabs("inside", "nes").grow]).toEqual([5, 6]);
});

test("the Sound panel is beside the cartridge's on an NES, and after the video chip's on a C64", () => {
  const tabs = (id: keyof typeof VIEWS, computer: "c64" | "nes") =>
    viewOn(id, computer).columns.flatMap(({ cards }) => cards).filter(({ tabs }) => tabs).at(-1)!.panels;
  expect(viewOn("split", "nes").columns[0].cards[1].panels).toEqual(["cartridge", "tiles", "sound", "bytes", "map"]);
  expect(tabs("inside", "nes").slice(0, 3)).toEqual(["cartridge", "tiles", "sound"]);
  expect(viewOn("split", "c64").columns[0].cards[1].panels).toEqual(["bytes", "map", "sprites", "sound"]);
  expect(tabs("inside", "c64").slice(2, 5)).toEqual(["sprites", "line", "sound"]);
});
