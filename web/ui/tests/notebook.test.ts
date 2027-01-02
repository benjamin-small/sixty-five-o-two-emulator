import { programs, readNotes } from "emu6502-wasm";
import { beforeEach, expect, test } from "vitest";
import { Machine } from "../src/lib/machine.svelte";
import { Names } from "../src/lib/names";
import { readCondition, readRange } from "../src/lib/breakpoints";
import { Notebook, undo } from "../src/lib/notebook";
import { Page } from "../src/lib/page.svelte";
import { usedHere } from "../src/lib/uses";
import { bundled } from "./bundled";

// Loads at $0801 and is 16 bytes long.
const prg = new Uint8Array(18);
prg.set([0x01, 0x08]);
const LABELS = [
  { address: 0x02, name: "lives", code: false, size: 2 },
  { address: 0x0805, name: "main", code: true },
  { address: 0x0809, name: "draw", code: true },
];
const note = (address: number, name: string, more = {}) => ({ address, name, comment: "", ...more });

// Names

test("a name of your own counts for more than the program's", () => {
  const names = new Names(LABELS, prg).with([note(0x0805, "start_here", { code: true }), note(0x04, "speed")]);
  expect(names.at(0x0805)).toBe("start_here");
  expect(names.find("START_HERE")).toBe(0x0805);
  expect(names.whereIs(0x0806, [])).toBe("start_here");
  expect(names.all()).toEqual(["lives", "speed", "start_here", "draw"]);
  expect(names.variables().map(({ name }) => name)).toEqual(["lives", "speed"]);
  // Its source still says this, so it still leads there.
  expect(names.find("main")).toBe(0x0805);
  expect(names.has("main")).toBe(true);
  expect(names.with([]).at(0x0805)).toBe("main");
});

test("knows what is yours", () => {
  const names = new Names(LABELS, prg).with([note(0x0805, "go"), note(0x0809, "", { comment: "twice" })]);
  expect(names.isOwn(0x0805)).toBe(true);
  expect(names.isOwn(0x0809)).toBe(false);
  expect(names.given(0x0805)?.name).toBe("main");
  expect(names.comment(0x0809)).toBe("twice");
  expect(names.comment(0x0805)).toBe("");
  // The same program, whoever names things in it
  expect(names.launch).toBe(names.with([]).launch);
  expect(new Names(LABELS, prg).launch).not.toBe(names.launch);
});

test("says where a name is used already", () => {
  const names = new Names(LABELS, prg).with([note(0x0805, "go")]);
  const here = { address: 0x10, bank: null };
  expect(names.taken("Lives", here)?.address).toBe(0x02);
  expect(names.taken("go", here)?.address).toBe(0x0805);
  expect(names.taken("main", here)?.address).toBe(0x0805);
  expect(names.taken("main", { address: 0x0805, bank: null })).toBe(null);
  expect(names.taken("fresh", here)).toBe(null);
});

test("each bank of a cartridge can have its own", () => {
  let shown = 0;
  const cartridge = { count: 4, bankAt: (address: number) => (address < 0xc000 ? shown : 3) };
  const names = new Names([], new Uint8Array(16), cartridge).with([
    note(0x8000, "first", { bank: 0, code: true }),
    note(0x8000, "second", { bank: 1, code: true, comment: "the other" }),
    note(0xc000, "always", { code: true }),
  ]);
  expect([names.at(0x8000), names.comment(0x8000), names.at(0xc000)]).toEqual(["first", "", "always"]);
  shown = 1;
  names.update();
  expect([names.at(0x8000), names.comment(0x8000), names.at(0xc000)]).toEqual(["second", "the other", "always"]);
  expect(names.taken("first", { address: 0x9000, bank: 1 })).toBe(null);
  expect(names.taken("first", { address: 0x9000, bank: 0 })?.address).toBe(0x8000);
  expect(names.taken("always", { address: 0x9000, bank: 1 })?.address).toBe(0xc000);
});

/** Without the program's names, one would otherwise reach to the end of it. */
test("a name doesn't reach into a routine without one", () => {
  const routines = () => [0x0803, 0x0805, 0x0809];
  const names = new Names([], prg, null, routines).with([note(0x0805, "draw", { code: true })]);
  expect(names.whereIs(0x0807, [])).toBe("draw");
  expect(names.whereIs(0x080a, [])).toBe("");
  expect(names.routineAt(0x0806)).toEqual({ first: 0x0805, last: 0x0808 });
});

test("a line named inside a routine is still in that routine", () => {
  const names = new Names(LABELS, prg).with([note(0x0807, "halfway", { code: true })]);
  expect(names.routineAt(0x0808)).toEqual({ first: 0x0805, last: 0x0808 });
  expect(names.whereIs(0x0808, [])).toBe("main");
  expect(names.offset(0x0808)).toBe("main+3");
  // It is known by its own name, though.
  expect(names.offset(0x0807)).toBe("halfway");
  expect(names.at(0x0807)).toBe("halfway");
  // A routine that someone calls something else is still one.
  expect(names.with([note(0x0805, "go", { code: true })]).routineAt(0x0806)?.first).toBe(0x0805);
});

test("the same goes for a program without names", () => {
  const routines = () => [0x0803, 0x0809];
  const names = new Names([], prg, null, routines).with([note(0x0803, "draw", { code: true }), note(0x0805, "halfway", { code: true })]);
  expect(names.routineAt(0x0806)).toEqual({ first: 0x0803, last: 0x0808 });
  expect(names.offset(0x0806)).toBe("draw+3");
  // Until the routine has a name, the one inside it is the best there is.
  expect(names.with([note(0x0805, "halfway", { code: true })]).offset(0x0806)).toBe("halfway+1");
});

test("a bank in front of a name has to be one that has it", () => {
  const cartridge = { count: 4, bankAt: (address: number) => (address < 0xc000 ? 0 : 3) };
  const names = new Names([], new Uint8Array(16), cartridge).with([
    note(0x8000, "first", { bank: 0 }), note(0x8010, "last", { bank: 0 }), note(0x8100, "first", { bank: 1 }), note(0x8200, "end", { bank: 1 }),
  ]);
  expect(readRange(names, "first-last")).toEqual({ first: 0x8000, last: 0x8010, bank: 0 });
  expect(readRange(names, "first-8020")).toEqual({ first: 0x8000, last: 0x8020, bank: 0 });
  expect(readRange(names, "1:first")).toEqual({ first: 0x8100, last: 0x8100, bank: 1 });
  expect(readRange(names, "1:first-end")).toEqual({ first: 0x8100, last: 0x8200, bank: 1 });
  expect(() => readRange(names, "2:first")).toThrow("'first' is at 0:8000, not in bank 2.");
  expect(() => readRange(names, "first-end")).toThrow("'first' is at 0:8000 and 'end' at 1:8200, which are never there together.");
});

// Keeping them

class Kept {
  all = new Map<string, string>();
  refuses = false;
  getItem = (key: string) => this.all.get(key) ?? null;
  setItem = (key: string, value: string) => {
    if (this.refuses) throw new Error("full");
    this.all.set(key, value);
  };
  removeItem = (key: string) => void this.all.delete(key);
}

let store: Kept;
let machine: Machine;
beforeEach(() => {
  store = new Kept();
  machine = new Machine(undefined, store);
});

const SPOT = { address: 0x0049, bank: null };
const at = (name: string) => bundled("turnip-patrol").labels.find((label) => label.name === name)!.address;
const file = (name: string, bytes: number[]) => new File([new Uint8Array(bytes)], name);
/** JSR $0810, then RTS twice: at 080D and at 0810. INC $20 comes before the last. */
const OWN = [0x01, 0x08, 0x0b, 0x08, 0x0a, 0x00, 0x9e, 0x32, 0x30, 0x36, 0x31, 0, 0, 0, 0x20, 0x11, 0x08, 0x60, 0xe6, 0x20, 0x60];

test("keeps them for each file, and by what is in it", async () => {
  await machine.openFile(file("mine.prg", OWN));
  machine.pause();
  machine.write({ address: 0x0811, bank: null }, { name: "draw_player", comment: "once a frame" });
  expect(machine.names.at(0x0811)).toBe("draw_player");

  const later = new Machine(undefined, store);
  expect(later.notes).toEqual([]);
  await later.openFile(file("renamed.prg", OWN));
  expect(later.names.at(0x0811)).toBe("draw_player");
  expect(later.names.comment(0x0811)).toBe("once a frame");
  expect(later.notes[0].code).toBe(true);
  later.restart();
  expect(later.names.at(0x0811)).toBe("draw_player");
});

test("a name can go, and then the program's is back", () => {
  const place = { address: at("move_raider"), bank: null };
  machine.write(place, { name: "sneak", comment: "" });
  expect(machine.names.at(place.address)).toBe("sneak");
  expect(machine.notes).toEqual([{ address: place.address, name: "sneak", code: true, comment: "" }]);
  // Its own name again is the same as none of yours.
  machine.write(place, { name: "move_raider", comment: "" });
  expect(machine.notes).toEqual([]);
  expect(machine.names.at(place.address)).toBe("move_raider");
  expect([...store.all.values()]).toEqual([""]);
});

test("a variable stays as large as it was", () => {
  const address = at("raider_spot");
  const { size } = bundled("turnip-patrol").labels.find((label) => label.name === "raider_spot")!;
  machine.write({ address, bank: null }, { name: "spots", comment: "" });
  expect(machine.names.extent(address)).toBe(size);
});

test("says what is wrong with a name, and changes nothing", () => {
  const taken = at("move_raider").toString(16).toUpperCase();
  for (const [name, problem] of [
    ["move_raider", `'move_raider' is already the name of ${taken}.`],
    ["2nd", "'2nd' has to start with a letter or an underscore."],
    ["x", "'x' is a register."],
  ]) expect(() => machine.write(SPOT, { name, comment: "kept" })).toThrow(problem);
  expect(machine.notes).toEqual([]);
});

test("names made here don't start the page again", () => {
  const page = new Page(machine);
  machine.pause();
  page.keepUp();
  page.choose(at("move_raider"));
  page.watched = [0x10];
  machine.write(SPOT, { name: "spots", comment: "" });
  page.keepUp();
  expect(page.code.line).toBe(at("move_raider"));
  expect(page.watched).toEqual([0x10]);
  machine.restart();
  page.keepUp();
  expect(page.code.line).toBe(null);
});

test("a name inside a routine doesn't cut its graph in two", () => {
  const page = new Page(machine);
  machine.pause();
  page.goToCode(at("move_raider"));
  const { start, blocks } = page.routine;
  const inside = blocks[1].start;
  machine.write({ address: inside, bank: null }, { name: "next_one", comment: "" });
  expect(page.routine.start).toBe(start);
  expect(page.routine.blocks.length).toBe(blocks.length);
});

test("a name inside a routine hides none of what the routine uses", () => {
  const page = new Page(machine);
  machine.pause();
  const start = at("move_raider");
  page.goToCode(start);
  const used = () => usedHere(machine, page, start)!.map(({ name }) => name);
  const before = used();
  expect(before.length).toBeGreaterThan(1);
  machine.write({ address: page.routine.blocks[1].start, bank: null }, { name: "next_one", comment: "" });
  expect(used()).toEqual(before);
});

test("a condition can't be about one bank", () => {
  machine.start(bundled("deep-roots"));
  machine.pause();
  const bank = machine.bankAt(0x8000)!;
  machine.write({ address: 0x8000, bank }, { name: "signature", comment: "" });
  expect(() => readCondition(machine, "signature = 42")).toThrow(
    `'signature' is only in bank ${bank}, and a condition reads whichever bank shows. To do that, use its address, 8000.`,
  );
  expect(readCondition(machine, "8000 = 42").subject).toBe(0x8000);
});

test("undoing leaves what changed since", () => {
  const [one, two, three] = [note(1, "one"), note(2, "two"), note(3, "three")];
  expect(undo([two], [one, two], [two])).toEqual([two, one]);
  // Another tab added one, and changed another.
  expect(undo([two, three], [one, two], [two])).toEqual([two, three, one]);
  const changed = note(1, "uno");
  expect(undo([changed], [one], [])).toEqual([changed]);
  expect(undo([changed, three], [], [one, three])).toEqual([changed]);
  // Or it took the name that would come back.
  const other = note(9, "One");
  expect(undo([other], [{ ...one, comment: "first" }], [])).toEqual([other, note(1, "", { comment: "first" })]);
});

test("whether the browser keeps them is about the program that is on", () => {
  machine.start(bundled("turnip-patrol"));
  store.refuses = true;
  machine.write({ address: 0x10f3, bank: null }, { name: "sneak", comment: "" });
  expect(machine.keepsNotes).toBe(false);
  machine.start(bundled("pellet-eater"));
  expect(machine.keepsNotes).toBe(true);
  machine.start(bundled("turnip-patrol"));
  expect(machine.keepsNotes).toBe(false);
});

test("a browser that refuses still has them until the page closes", () => {
  store.refuses = true;
  machine.write(SPOT, { name: "spots", comment: "" });
  expect(machine.keepsNotes).toBe(false);
  machine.restart();
  expect(machine.names.at(0x49)).toBe("spots");
  store.refuses = false;
  machine.write(SPOT, { name: "spots", comment: "here" });
  expect(machine.keepsNotes).toBe(true);
  expect(store.all.size).toBe(1);
});

test("takes what another tab wrote", () => {
  const other = new Machine(undefined, store);
  other.write(SPOT, { name: "spots", comment: "" });
  const [key] = store.all.keys();
  machine.takeNotes("something else");
  expect(machine.notes).toEqual([]);
  machine.takeNotes(key);
  expect(machine.names.at(0x49)).toBe("spots");
});

test("something else under the same key is as good as nothing", () => {
  new Notebook(store).keep(prg, [note(1, "one")]);
  const [key] = store.all.keys();
  store.setItem(key, "what is this");
  expect(new Notebook(store).load(prg)).toEqual([]);
});

// The file

test("saves a file that reads the same, and says what it is for", () => {
  machine.write(SPOT, { name: "spots", comment: "where they are" });
  machine.write({ address: 0x1000, bank: null }, { name: "", comment: "the start" });
  const text = machine.notesFile();
  expect(text).toMatch(/^; Names and comments for Turnip Patrol\n/);
  expect(readNotes(text)).toEqual(machine.notes);
});

test("a file adds to what is there, and counts for more", () => {
  machine.write(SPOT, { name: "spots", comment: "old" });
  machine.write({ address: 0x50, bank: null }, { name: "fifty", comment: "" });
  const counts = machine.addNotes("0049 places ; new\n0052 fifty 2\n1000 ; here");
  expect(counts).toEqual({ names: 2, comments: 2 });
  expect(machine.names.at(0x49)).toBe("places");
  expect(machine.names.comment(0x49)).toBe("new");
  // It moved there, as the file says so.
  expect(machine.names.find("fifty")).toBe(0x52);
  expect(machine.names.at(0x50)).not.toBe("fifty");
});

test("a file that is wrong changes nothing", () => {
  machine.write(SPOT, { name: "spots", comment: "" });
  expect(() => machine.addNotes("0050 one\n0051 my name")).toThrow("Line 2: 'name' should be code, or how many bytes it has");
  expect(() => machine.addNotes("0050 move_raider")).toThrow(/^'move_raider' is already the program's name for 1/);
  expect(machine.notes.length).toBe(1);
});

test("our own files of names change nothing where they belong", () => {
  const { labels } = programs()[0];
  const before = machine.names.all();
  machine.addNotes(labels.map(({ address, name, size }) => `${address.toString(16)} ${name} ${size ?? "code"}`).join("\n"));
  expect(machine.notes).toEqual([]);
  expect(machine.names.all()).toEqual(before);
});

test("on a cartridge, a name is for the bank that shows", () => {
  machine.start(bundled("deep-roots"));
  machine.pause();
  const bank = machine.bankAt(0x8000)!;
  machine.write({ address: 0x8000, bank }, { name: "here_first", comment: "" });
  const other = bank === 0 ? 1 : 0;
  machine.write({ address: 0x8000, bank: other }, { name: "here_first", comment: "another one" });
  expect(machine.notes.map(({ bank }) => bank).sort()).toEqual([bank, other].sort());
  expect([machine.names.at(0x8000), machine.names.comment(0x8000)]).toEqual(["here_first", ""]);
  machine.lookAtBank(other);
  expect(machine.names.comment(0x8000)).toBe("another one");
  // What is always there has no bank.
  expect(machine.bankAt(0xfff0)).toBe(null);
});
