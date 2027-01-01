import { programs } from "emu6502-wasm";
import { beforeEach, expect, test } from "vitest";
import { Machine } from "../src/lib/machine.svelte";
import { Page } from "../src/lib/page.svelte";
import { Arrangements } from "../src/lib/arrangements";
import { cardsOf, VIEWS, type PanelName } from "../src/lib/views";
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

const names = () => page.routine.blocks.map(({ start }) => machine.names.at(start)).filter(Boolean);

/** Whether a panel is open in its card. */
const isOpen = (panel: PanelName) => cardsOf(page.layout.body).some((card) => card.panels.includes(panel) && page.tab(card) === panel);

test("the graph is of the routine that the chosen line is in, or else the one that the processor is in", () => {
  machine.start(bundled("turnip-patrol"));
  machine.pause();
  machine.runTo(at("move_raider") + 2);
  while (machine.running) machine.refresh(performance.now());
  expect(page.routine.start).toBe(at("move_raider"));
  expect(names()).toEqual(["move_raider"]);
  page.choose(at("pull") + 6);
  expect(page.routine.start).toBe(at("pull"));
  page.follow();
  expect(page.routine.start).toBe(at("move_raider"));
  // The same object until something in it changes, so that it isn't drawn again for nothing.
  const before = page.routine;
  page.choose(at("move_raider") + 9);
  expect(page.routine).toBe(before);
  machine.changeByte(at("move_raider") + 9, 0xea);
  expect(page.routine).not.toBe(before);
  // Data has none.
  page.choose(at("swing"));
  expect(page.routine.blocks).toEqual([]);
});

test("while a program runs, the graph stays at one routine, unless someone goes to another", () => {
  machine.start(bundled("turnip-patrol"));
  const { start } = page.routine;
  const places = new Set<number>();
  for (let time = 0; time < 200; time++) {
    machine.c64.run(997);
    machine.refresh(performance.now());
    places.add(machine.c64.routineAt(machine.c64.currentInstruction()));
    expect(page.routine.start).toBe(start);
  }
  expect(places.size).toBeGreaterThan(3);
  page.choose(at("climb"));
  expect(page.routine.start).toBe(at("climb"));
});

test("Space changes between the code and the graph, with the chosen line kept", () => {
  machine.start(bundled("turnip-patrol"));
  machine.pause();
  page.view = "split";
  page.choose(at("move_raider") + 9);
  press(" ");
  expect([isOpen("graph"), page.wantsFocus]).toEqual([true, "graph"]);
  page.wanted = null;
  page.choose(at("move_raider") + 2);
  pressInCode(machine, page, { key: " ", ctrlKey: false, metaKey: false, altKey: false } as KeyboardEvent, true);
  expect([isOpen("code"), page.wantsFocus, page.code.line, page.wanted]).toEqual([true, "code", at("move_raider") + 2, at("move_raider") + 2]);
});

test("going somewhere stays in the graph, and so does going back", () => {
  machine.start(bundled("turnip-patrol"));
  machine.pause();
  page.view = "split";
  page.show("graph");
  page.choose(at("move_raider") + 0xc);
  press("Enter");
  expect([isOpen("graph"), page.code.line, page.routine.start]).toEqual([true, at("dive"), at("dive")]);
  press("Escape");
  expect([isOpen("graph"), page.routine.start]).toEqual([true, at("move_raider")]);
  // Not where the code was last, but the line that it went back to
  expect(page.wanted).toBe(at("move_raider") + 0xc);
  page.askUses(at("dive"));
  page.leaveUses();
  expect(page.wantsFocus).toBe("graph");
});

test("an instruction inside another can be chosen in the graph", () => {
  // BIT $02A9 hides LDA #$02: C000: LDA #$01; BEQ C005; BIT 02A9 from C004, which C005 is inside; RTS
  machine.startAtPrompt();
  machine.c64.writeRam(0xc000, Uint8Array.of(0xa9, 0x01, 0xf0, 0x01, 0x2c, 0xa9, 0x02, 0x60));
  machine.pause();
  machine.c64.jumpTo(0xc000);
  for (let i = 0; i < 3; i++) machine.step("instruction");
  page.view = "split";
  page.show("graph");
  page.choose(0xc000);
  expect(page.routine.blocks.map(({ start }) => start)).toContain(0xc005);
  page.choose(0xc005);
  expect([page.routine.start, page.subject]).toEqual([0xc000, 0xc005]);
  // The code has no row for it, so there it is about the one around it, which has.
  page.turnTo("code");
  expect([page.subject, page.code.line]).toEqual([0xc004, 0xc004]);
});

test("going to data shows the code, as the graph can't", () => {
  machine.start(bundled("turnip-patrol"));
  machine.pause();
  for (const view of ["split", "inside"] as const) {
    page.view = view;
    for (const address of [at("raider_state"), 0x0400]) {
      page.show("graph");
      page.goToCode(address);
      expect([isOpen("code"), page.code.line], view).toEqual([true, address]);
    }
  }
});

test("following from data shows the routine that runs, and stays at it", () => {
  machine.start(bundled("turnip-patrol"));
  page.choose(at("raider_state"));
  expect(page.routine.blocks).toEqual([]);
  page.follow();
  const { start, blocks } = page.routine;
  expect(start).toBe(machine.c64.routineAt(machine.look.at));
  expect(blocks.length).toBeGreaterThan(0);
  machine.c64.run(997);
  machine.refresh(performance.now());
  expect(page.routine.start).toBe(start);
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

// Arranging the panes

const cardOf = (panel: PanelName) => cardsOf(page.layout.body).find(({ panels }) => panels.includes(panel))!;

test("showing a panel finds it wherever someone has moved it, and opens what they folded", () => {
  page.view = "inside";
  page.move({ panel: "bytes" }, { into: cardOf("stack").id!, at: 1 });
  page.openTab(cardOf("bytes"), "stack");
  page.fold(cardOf("bytes"), true);
  page.showByte(0xd020);
  expect([page.tab(cardOf("bytes")), cardOf("bytes").folded]).toEqual(["bytes", undefined]);
  // The rest of its old card still opens with what was open there.
  expect(page.tab(cardOf("map"))).toBe("map");
});

test("a jump in the code opens a folded pane, unless the source shows the same", () => {
  page.view = "inside";
  page.fold(cardOf("code"), true);
  page.goToCode(0x0900);
  expect(cardOf("code").folded).toBe(undefined);
});

test("showing another panel ends one filling the window, but not showing that one", () => {
  page.view = "inside";
  page.fill(cardOf("bytes"));
  page.showByte(0xd020);
  expect(page.filling).toBe(cardOf("bytes").id);
  page.show("uses");
  expect(page.filling).toBe(null);
  expect(page.isArranged).toBe(false);
});

test("going to another view ends a pane filling the window", () => {
  page.view = "inside";
  page.fill(cardOf("bytes"));
  page.view = "split";
  page.view = "inside";
  expect(page.filling).toBe(null);
});

test("a boundary that goes back to where it was leaves Undo as it was", () => {
  page.view = "inside";
  page.fold(cardOf("routines"), true);
  page.putBack();
  const before = page.arrangement;
  const root = page.layout.body;
  page.resize(root.id!, { [root.parts[0].id!]: { grow: 7 } }, false);
  page.restore(before);
  expect([page.isArranged, page.canUndo]).toEqual([false, true]);
  page.undoPutBack();
  expect(cardOf("routines").folded).toBe(true);
});

test("an arrangement is kept once a boundary is let go, for that view only", () => {
  const kept = new Map<string, string>();
  const store = { getItem: (key: string) => kept.get(key) ?? null, setItem: (key: string, value: string) => void kept.set(key, value) };
  page = new Page(machine, new Arrangements(store));
  page.view = "inside";
  const root = page.layout.body;
  page.resize(root.id!, { [root.parts[0].id!]: { grow: 7 } }, false);
  expect([page.layout.body.parts[0].grow, kept.size]).toEqual([7, 0]);
  page.resize(root.id!, { [root.parts[0].id!]: { grow: 8 } }, true);
  const again = new Page(machine, new Arrangements(store));
  again.view = "inside";
  expect(again.layout.body.parts[0].grow).toBe(8);
  again.view = "split";
  expect(again.isArranged).toBe(false);
});

test("in one column the panes are where they usually are, and a panel can still be shown", () => {
  page.view = "inside";
  page.move({ panel: "uses" }, { beside: null, side: "left" });
  page.fold(cardOf("uses"), true);
  page.hasRoom = false;
  expect(cardOf("uses").panels).toContain("here");
  page.show("uses");
  expect(page.tab(cardOf("uses"))).toBe("uses");
  page.hasRoom = true;
  expect(cardOf("uses").panels).toEqual(["uses"]);
});
