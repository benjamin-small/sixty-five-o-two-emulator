import { expect, test } from "vitest";
import { between, canShare, cardAt, evened, folded, givesOf, isPointless, leastOf, mended, moved, pushed, resized, titleOf, zoneAt, type Moved, type Place, type Span } from "../src/lib/arrange";
import { Arrangements } from "../src/lib/arrangements";
import { cardsOf, isGroup, VIEWS, viewOn, type Group, type PanelName, type Part, type Setting } from "../src/lib/views";

const C64: Setting = { computer: "c64", hasSource: true, hasLesson: false, isWide: false };
const WIDE: Setting = { ...C64, isWide: true };
const NES: Setting = { ...C64, computer: "nes" };

const usual = (id: "split" | "inside" = "inside") => VIEWS[id].body;
const shown = (body: Group, setting = C64) => viewOn("inside", setting, body).body;
const cardWith = (body: Group, panel: PanelName) => cardsOf(body).find(({ panels }) => panels.includes(panel))!;
const idOf = (body: Group, panel: PanelName) => cardWith(body, panel).id!;
const all = (body: Group) => cardsOf(body).flatMap(({ panels }) => panels).sort();
const move = (body: Group, what: Moved, place: Place, setting = C64) => moved(body, shown(body, setting), what, place, setting);

/** The tree in a line: rows in brackets, columns in braces, tabs with a plus. */
function drawn(part: Part): string {
  if (!isGroup(part)) return `${part.panels.join("+")}${part.folded ? "!" : ""}`;
  const parts = part.parts.map(drawn).join(" ");
  return part.way === "across" ? `[${parts}]` : `{${parts}}`;
}

/** What must be true of every arrangement. */
function isSound(body: Group, id: "split" | "inside" = "inside") {
  expect(all(body)).toEqual(all(usual(id)));
  const check = (group: Group, isRoot = false) => {
    if (!isRoot) expect(group.parts.length).toBeGreaterThan(1);
    expect(group.parts.some(({ grow }) => grow !== undefined)).toBe(true);
    for (const part of group.parts) {
      if (group.way === "across") expect(part.grow).toBeGreaterThan(0);
      if (isGroup(part)) {
        expect(part.way).not.toBe(group.way);
        check(part);
      } else expect(part.panels.length).toBeGreaterThan(0);
    }
  };
  check(body, true);
  const ids: (string | undefined)[] = [];
  const collect = (part: Part) => {
    ids.push(part.id);
    if (isGroup(part)) part.parts.forEach(collect);
  };
  collect(body);
  expect(ids.every(Boolean)).toBe(true);
  expect(new Set(ids).size).toBe(ids.length);
}

// Sizes

const spans = (...list: [size: number, least: number, gives?: Span["gives"]][]): Span[] =>
  list.map(([size, least, gives = "share"]) => ({ size, least, gives }));

test("a boundary gives one side what it takes from the other, and stops at the least", () => {
  const two = spans([300, 100], [300, 100]);
  expect(pushed(two, 0, 50)).toEqual([350, 250]);
  expect(pushed(two, 0, -50)).toEqual([250, 350]);
  expect(pushed(two, 0, 999)).toEqual([500, 100]);
  expect(pushed(two, 0, -999)).toEqual([100, 500]);
});

test("once the nearest has no more to give, the next one does", () => {
  expect(pushed(spans([300, 100], [120, 100], [300, 100]), 0, 100)).toEqual([400, 100, 220]);
});

test("a pane that fits its contents moves along, and both of its boundaries do the same", () => {
  const list = spans([300, 100], [80, 40, "fit"], [300, 100]);
  expect(pushed(list, 0, 50)).toEqual([350, 80, 250]);
  expect(pushed(list, 1, 50)).toEqual([350, 80, 250]);
  expect([between(["share", "fit", "share"], 0), between(["share", "fit", "share"], 1)]).toEqual([[0, 2], [0, 2]]);
});

test("one that fits its contents changes when nothing else on its side can", () => {
  expect(pushed(spans([80, 40, "fit"], [300, 100]), 0, 20)).toEqual([100, 280]);
  expect(pushed(spans([80, 40, "fit"], [300, 100]), 0, -60)).toEqual([40, 340]);
});

test("a folded pane stays as it is, and with nothing else on a side the boundary can't move", () => {
  expect(pushed(spans([300, 100], [30, 30, "fixed"], [300, 100]), 0, 50)).toEqual([350, 30, 250]);
  expect(pushed(spans([30, 30, "fixed"], [300, 100]), 0, 50)).toEqual([30, 300]);
  expect(between(["fixed", "share"], 0)).toBe(null);
});

test("chosen sizes are the same on both computers, where usually an NES gives its cartridge more", () => {
  const { id, parts } = usual().parts[1] as Group;
  const next = resized(usual(), id!, { [parts[0].id!]: { grow: 5 }, [parts[2].id!]: { grow: 6 } });
  const heights = (setting: Setting) => (shown(next, setting).parts[1] as Group).parts.map(({ grow }) => grow);
  expect([heights(C64), heights(NES)]).toEqual([[5, undefined, 6], [5, undefined, 6]]);
  expect((shown(usual(), NES).parts[1] as Group).parts.map(({ grow }) => grow)).toEqual([7, undefined, 6]);
});

test("the code and its source can have other shares, and still go back to tabs without room", () => {
  const id = idOf(usual(), "code");
  const next = resized(usual(), id, { [`${id} code`]: { grow: 10 }, [`${id} source`]: { grow: 5 } });
  expect(cardWith(next, "code").beside).toEqual([10, 0, 5]);
  expect(cardWith(shown(next), "code").panels).toEqual(["code", "graph", "source"]);
});

test("a boundary goes back to the shares it usually has, or to the middle between new neighbors", () => {
  const root = usual().id!;
  const [left, middle, right] = usual().parts.map(({ id }) => id!);
  const next = resized(usual(), root, { [left]: { grow: 8 }, [middle]: { grow: 10 }, [right]: { grow: 6 } });
  const back = evened(next, shown(next), shown(usual()), root, 0);
  expect(back.parts.map(({ grow }) => grow)).toEqual([4, 14, 6]);
  // One that took room from both of the others gives it back to both.
  const far = resized(usual(), root, { [left]: { grow: 18 }, [middle]: { grow: 4 }, [right]: { grow: 2 } });
  expect(evened(far, shown(far), shown(usual()), root, 0).parts.map(({ grow }) => grow)).toEqual([4, 14, 6]);
  // The other boundary stays where someone put it, if this one can go back without it.
  const other = resized(usual(), root, { [left]: { grow: 6 }, [middle]: { grow: 8 }, [right]: { grow: 10 } });
  expect(evened(other, shown(other), shown(usual()), root, 0).parts.map(({ grow }) => grow)).toEqual([4, 10, 10]);

  const apart = move(usual(), { panel: "stack" }, { beside: idOf(usual(), "ran"), side: "left" });
  const row = shown(apart).parts[2] as Group;
  const pair = row.parts.at(-1) as Group;
  const uneven = resized(apart, pair.id!, { [pair.parts[0].id!]: { grow: 1.5 }, [pair.parts[1].id!]: { grow: 0.5 } });
  const even = evened(uneven, shown(uneven), shown(usual()), pair.id!, 0);
  expect(((even.parts[2] as Group).parts.at(-1) as Group).parts.map(({ grow }) => grow)).toEqual([1, 1]);
});

test("a height someone chose for a pane that fits its contents is forgotten when put back", () => {
  const column = VIEWS.split.body.parts.at(-1) as Group;
  const registers = column.parts[0].id!;
  const next = resized(VIEWS.split.body, column.id!, { [registers]: { height: 6 } });
  expect(cardAt(next, registers)!.height).toBe(6);
  const back = evened(next, viewOn("split", C64, next).body, viewOn("split", C64).body, column.id!, 0);
  expect(cardAt(back, registers)!.height).toBe(undefined);
});

test("a row needs as much room as all in it, and a column as much as its widest", () => {
  const row: Group = { way: "across", parts: [{ panels: ["code"], grow: 1 }, { way: "down", grow: 1, parts: [{ panels: ["stack"], grow: 1 }, { panels: ["ran"], grow: 1 }] }] };
  expect([leastOf(row, "across"), leastOf(row, "down")]).toEqual([16, 7.5]);
});

// Folding

test("folding keeps a pane's share for when it opens again", () => {
  const id = idOf(usual(), "routines");
  const next = folded(usual(), id, true, C64);
  expect([cardAt(next, id)!.folded, cardAt(next, id)!.grow, givesOf(cardAt(next, id)!)]).toEqual([true, 4, "fixed"]);
  expect(folded(next, id, false, C64)).toEqual(usual());
  isSound(next);
});

test("folding the source beside the code leaves the code where it is", () => {
  const next = folded(usual(), idOf(shown(usual(), WIDE), "source"), true, WIDE);
  expect(drawn(shown(next, WIDE))).toContain("[code+graph source!]");
  isSound(next);
});

// Moving

test("a tab can go into another card, to a place among its tabs", () => {
  const next = move(usual(), { panel: "stack" }, { into: idOf(usual(), "routines"), at: 1 });
  expect(cardWith(next, "stack").panels).toEqual(["lesson", "routines", "stack", "variables"]);
  expect(cardWith(next, "calls").panels).toEqual(["calls"]);
  isSound(next);
});

test("tabs can be put in another order", () => {
  const next = move(usual(), { panel: "chips" }, { into: idOf(usual(), "bytes"), at: 0 });
  expect(cardWith(shown(next), "bytes").panels).toEqual(["chips", "bytes", "map", "sprites", "line", "sound", "bus", "lookup"]);
  const onward = move(next, { panel: "chips" }, { into: idOf(usual(), "bytes"), at: 3 });
  expect(cardWith(shown(onward), "bytes").panels).toEqual(["bytes", "map", "chips", "sprites", "line", "sound", "bus", "lookup"]);
  isSound(onward);
});

test("an order chosen on an NES leaves the C64's alone, and the other way round adds up", () => {
  const card = idOf(usual(), "bytes");
  const next = move(usual(), { panel: "bytes" }, { into: card, at: 0 }, NES);
  expect(cardWith(shown(next, NES), "bytes").panels.slice(0, 3)).toEqual(["bytes", "cartridge", "tiles"]);
  expect(cardWith(shown(next), "bytes").panels).toEqual(cardWith(shown(usual()), "bytes").panels);
  const both = move(next, { panel: "stack" }, { into: card, at: 1 });
  expect(cardWith(shown(both, NES), "bytes").panels.slice(0, 3)).toEqual(["bytes", "stack", "cartridge"]);
  isSound(both);
});

test("a panel can have a pane of its own on any side of another", () => {
  const next = move(usual(), { panel: "map" }, { beside: idOf(usual(), "ran"), side: "above" });
  expect(drawn(next)).toBe(
    "[lesson+routines+variables {code+graph+source next [bytes+sprites+line+sound+bus+chips+cartridge+tiles+lookup here+uses+breakpoints]} {screen registers stack+calls map ran}]",
  );
  expect([cardWith(next, "map").grow, cardWith(next, "ran").grow]).toEqual([1, 1]);
  isSound(next);
  const across = move(next, { panel: "map" }, { beside: idOf(next, "stack"), side: "left" });
  expect(drawn(across)).toContain("{screen registers [map stack+calls] ran}");
  isSound(across);
});

test("a pane can go beside everything", () => {
  for (const [side, starts, ends] of [["left", "[ran ", ""], ["right", "", " ran]"], ["above", "{ran [", ""], ["below", "", "] ran}"]] as const) {
    const next = move(usual(), { panel: "ran" }, { beside: null, side });
    expect(drawn(next).startsWith(starts) && drawn(next).endsWith(ends), side).toBe(true);
    isSound(next);
  }
});

test("a whole card can move, with what the other computer has in it, and keeps its id", () => {
  const card = idOf(usual(), "bytes");
  const next = move(usual(), { card }, { beside: null, side: "below" });
  expect(cardWith(next, "cartridge")).toBe(cardWith(next, "bytes"));
  expect(idOf(next, "bytes")).toBe(card);
  const joined = move(usual(), { card }, { into: idOf(usual(), "stack"), at: 1 });
  expect(cardWith(shown(joined), "stack").panels).toEqual(["stack", "bytes", "map", "sprites", "line", "sound", "bus", "chips", "lookup", "calls"]);
  expect(cardWith(joined, "cartridge").id).toBe(idOf(usual(), "stack"));
  isSound(next);
  isSound(joined);
});

test("registers fit their contents in a column, and share the room in a row", () => {
  const next = move(usual(), { panel: "registers" }, { beside: idOf(usual(), "ran"), side: "right" });
  expect(cardWith(next, "registers").grow).toBeGreaterThan(0);
  const back = move(next, { panel: "registers" }, { beside: idOf(next, "ran"), side: "above" });
  expect(cardWith(back, "registers").grow).toBe(undefined);
  isSound(back);
});

test("source moved away from the code leaves the code its room", () => {
  const source = idOf(shown(usual(), WIDE), "source");
  const next = move(usual(), { card: source }, { into: idOf(usual(), "routines"), at: 2 }, WIDE);
  expect(cardWith(shown(next, WIDE), "routines").panels).toEqual(["routines", "variables", "source"]);
  expect(drawn(shown(next, WIDE))).toContain("{code+graph next");
  isSound(next);
});

test("a card opens when something is put in it", () => {
  const id = idOf(usual(), "routines");
  const next = move(folded(usual(), id, true, C64), { panel: "stack" }, { into: id, at: 0 });
  expect(cardAt(next, id)!.folded).toBe(undefined);
});

test("the screen can move, but not into tabs, and nothing can join it", () => {
  const screen = idOf(usual(), "screen");
  expect(canShare(cardAt(usual(), screen)!)).toBe(false);
  expect(isPointless(usual(), { card: screen }, { into: idOf(usual(), "bytes"), at: 0 })).toBe(true);
  expect(isPointless(usual(), { panel: "map" }, { into: screen, at: 0 })).toBe(true);
  isSound(move(usual(), { card: screen }, { beside: null, side: "left" }));
});

test("a move to where it already is changes nothing", () => {
  const [bytes, ran] = [idOf(usual(), "bytes"), idOf(usual(), "ran")];
  for (const [what, place] of [
    [{ panel: "ran" }, { beside: ran, side: "left" }],
    [{ panel: "ran" }, { into: ran, at: 0 }],
    [{ panel: "bytes" }, { into: bytes, at: 0 }],
    [{ panel: "bytes" }, { into: bytes, at: 1 }],
    [{ card: bytes }, { into: bytes, at: 3 }],
    [{ panel: "ran" }, { beside: "gone", side: "left" }],
  ] as [Moved, Place][]) {
    expect(move(usual(), what, place), JSON.stringify([what, place])).toBe(usual());
  }
});

test("after any moves at all, every panel is still there once, and the usual arrangement is untouched", () => {
  const before = JSON.stringify(VIEWS);
  // The same numbers each time.
  let seed = 6502;
  const pick = <T>(list: readonly T[]): T => {
    seed = (seed * 1103515245 + 12345) % 2 ** 31;
    return list[Math.floor((seed / 2 ** 31) * list.length)];
  };
  for (const view of ["split", "inside"] as const) {
    let body = VIEWS[view].body;
    for (let step = 0; step < 400; step++) {
      const setting: Setting = { computer: pick(["c64", "nes"]), hasSource: pick([true, false]), hasLesson: pick([true, false]), isWide: pick([true, false]) };
      const now = viewOn(view, setting, body).body;
      const cards = cardsOf(now);
      const [from, to] = [pick(cards), pick(cards)];
      const what: Moved = pick([true, false]) ? { panel: pick(from.panels) } : { card: from.id! };
      const side = pick(["left", "right", "above", "below"] as const);
      const place = pick<Place>([{ beside: to.id!, side }, { beside: null, side }, { into: to.id!, at: pick([0, 1, 2, 9]) }]);
      body = moved(body, now, what, place, setting);
      if (step % 7 === 0) body = folded(body, to.id!, pick([true, false]), setting);
      isSound(body, view);
      expect(mended(JSON.parse(JSON.stringify(body)), VIEWS[view].body)).toEqual(body);
    }
  }
  expect(JSON.stringify(VIEWS)).toBe(before);
});

// Pointing

test("near an edge means beside, and the middle means in its tabs", () => {
  expect([zoneAt(0.1, 0.5, true), zoneAt(0.9, 0.5, true), zoneAt(0.5, 0.05, true), zoneAt(0.5, 0.8, true)]).toEqual(["left", "right", "above", "below"]);
  expect(zoneAt(0.5, 0.5, true)).toBe(null);
  expect(zoneAt(0.4, 0.5, false)).toBe("left");
});

test("a card is named by what is in it", () => {
  expect(titleOf({ panels: ["stack", "calls"] })).toBe("Stack, Calls");
  expect(titleOf({ panels: ["bytes", "map", "sprites", "line"] })).toBe("Memory, Map and 2 more");
  expect(titleOf({ panels: ["screen"] })).toBe("Screen");
});

// Keeping

test("the usual arrangement comes back the same", () => {
  for (const id of ["split", "inside"] as const) {
    const back = mended(JSON.parse(JSON.stringify(usual(id))), usual(id))!;
    expect(drawn(back)).toBe(drawn(usual(id)));
    isSound(back, id);
  }
});

test("what makes no sense is left out, and what is missing goes where it usually is", () => {
  const card = (...panels: unknown[]) => ({ panels, grow: 1 });
  const cases: [unknown, string][] = [
    // A panel that is gone, one that is there twice, and a size that is no size
    [{ way: "across", parts: [{ ...card("routines", "crystal ball", "routines"), grow: -4 }, card("routines", "code")] }, "routines+variables"],
    [{ way: "down", parts: [null, 7, { parts: [] }, card("stack")] }, "stack+calls"],
    // The screen among tabs
    [{ way: "across", parts: [card("screen", "code"), card("bytes")] }, "code+graph+source"],
  ];
  for (const [kept, expected] of cases) {
    const body = mended(kept, usual())!;
    expect(drawn(body)).toContain(expected);
    isSound(body);
  }
  for (const nonsense of [null, 3, "x", [], {}, { way: "across", parts: [] }, { way: "sideways", parts: [card("code")] }, card("code")]) {
    expect(mended(nonsense, usual())).toBe(null);
  }
});

/** An arrangement as the page kept it before it had a graph. */
function beforeGraphs(body: Group): Group {
  const old = structuredClone(body);
  for (const card of cardsOf(old)) {
    const at = card.panels.indexOf("graph");
    if (at < 0) continue;
    card.panels.splice(at, 1);
    card.beside?.splice(at, 1);
  }
  return old;
}

test("the graph comes to an arrangement from before there was one, and nothing else moves", () => {
  const old = beforeGraphs(resized(usual(), idOf(usual(), "code"), { [`${idOf(usual(), "code")} code`]: { grow: 10 } }));
  expect(cardWith(old, "code")).toMatchObject({ panels: ["code", "source"], beside: [10, 7] });
  const body = mended(JSON.parse(JSON.stringify(old)), usual())!;
  isSound(body);
  expect(cardWith(body, "code")).toMatchObject({ panels: ["code", "graph", "source"], beside: [10, 0, 7] });
  expect(drawn(shown(body, WIDE))).toBe(drawn(shown(usual(), WIDE)));
});

test("the graph comes to the code, wherever someone moved that", () => {
  for (const side of ["left", "below"] as const) {
    const old = beforeGraphs(move(usual(), { panel: "code" }, { beside: null, side }, WIDE));
    const body = mended(old, usual())!;
    isSound(body);
    expect(cardWith(body, "code").panels).toEqual(["code", "graph"]);
    expect(cardWith(body, "source").panels).toEqual(["source"]);
  }
});

test("the graph can have a pane of its own, beside the code and the source", () => {
  const next = move(usual(), { panel: "graph" }, { beside: `${idOf(usual(), "code")} code`, side: "right" }, WIDE);
  isSound(next);
  expect(drawn(shown(next, WIDE))).toContain("[code graph source]");
});

test("a panel that a later version adds gets a tab beside the ones it belongs with", () => {
  const without = JSON.parse(JSON.stringify(usual()), (key, value) => (key === "panels" ? value.filter((panel: string) => panel !== "uses" && panel !== "ran") : value));
  const apart = moved(without, shown(without), { panel: "here" }, { beside: null, side: "left" }, C64);
  const body = mended(apart, usual())!;
  expect(cardWith(body, "uses").panels).toEqual(["here", "uses"]);
  expect(drawn(body)).toContain("stack+calls ran}");
  isSound(body);
});

test("each view's arrangement is kept by itself, and nothing breaks if the browser refuses", () => {
  const map = new Map<string, string>();
  const kept = new Arrangements({ getItem: (key) => map.get(key) ?? null, setItem: (key, value) => void map.set(key, value) });
  const next = move(usual(), { panel: "ran" }, { beside: null, side: "left" });
  kept.keep("inside", next);
  expect([kept.load("inside"), kept.load("split")]).toEqual([next, null]);
  kept.keep("inside", null);
  expect(kept.load("inside")).toBe(null);
  map.set("emu6502 panes inside", "{oops");
  expect(kept.load("inside")).toBe(null);
  const refuse = () => {
    throw new Error("No");
  };
  const refused = new Arrangements({ getItem: refuse, setItem: refuse });
  refused.keep("inside", next);
  expect(refused.load("inside")).toBe(null);
});
