import { type BankWindow, type BoardState, type ButtonsState, C64, Nes, programs } from "emu6502-wasm";
import { beforeEach, expect, test } from "vitest";
import { describeRange, describeStop, readRange } from "../src/lib/breakpoints";
import { describeBoard, describeChip, describeScreens, dotsOf, findChoices, findUses, mapChips, shapesIn, UNUSED, viewsOf } from "../src/lib/cartridge";
import { describeChips } from "../src/lib/chips";
import { COMPUTERS, cyclesLeft } from "../src/lib/computers";
import { commands, greeting } from "../src/lib/console";
import { Input, type KeyPress } from "../src/lib/input";
import { layOut } from "../src/lib/listing";
import { Machine } from "../src/lib/machine.svelte";
import { Names } from "../src/lib/names";
import { Page } from "../src/lib/page.svelte";
import { cardsOf } from "../src/lib/views";
import { Saves, type Store } from "../src/lib/saves";
import { bundled } from "./bundled";

const REAL_TIME = 1_789_773;
let machine: Machine;
let nes: Nes;
let now: number;

beforeEach(() => {
  now = 0;
  machine = new Machine(() => 0, store());
  machine.start(bundled("deep-roots"));
  nes = machine.nes!;
  machine.refresh(now);
});

/** A browser's storage, for one test. */
function store(): Store & { kept: Map<string, string> } {
  const kept = new Map<string, string>();
  return { kept, getItem: (key) => kept.get(key) ?? null, setItem: (key, value) => void kept.set(key, value) };
}

/** Refresh the page 60 times a second for a while. */
function pass(seconds: number, until = () => false) {
  for (let i = 0; i < seconds * 60 && !until(); i++) machine.refresh((now += 1000 / 60));
}

const variable = (name: string) => machine.computer.peek(machine.names.find(name)!);
const file = (name: string, bytes: Uint8Array) => new File([bytes as BlobPart], name);

/** Let the demo walk into another region, which needs another bank. */
function toNextRegion(): number {
  const before = nes.bankAt(0x8000)!;
  pass(60, () => nes.bankAt(0x8000) !== before);
  expect(nes.bankAt(0x8000)).not.toBe(before);
  return before;
}

test("runs an NES as fast as a real one, and goes back to a C64", () => {
  expect(machine.computer).toBeInstanceOf(Nes);
  expect(machine.atRealSpeed).toBe(true);
  const before = nes.cpu.cycles;
  pass(2);
  expect(Math.abs(nes.cpu.cycles - before - 2 * REAL_TIME)).toBeLessThan(1000);

  machine.start(bundled("turnip-patrol"));
  expect(machine.computer).toBeInstanceOf(C64);
  expect(machine.nes).toBeNull();
  expect(machine.speed).toBe(985_248);
  expect(machine.mode).toBe("joystick");
});

test("a speed someone chose stays when the computer changes", () => {
  machine.speed = 1000;
  machine.start(bundled("pellet-eater"));
  expect(machine.speed).toBe(1000);
});

test("Enter starts a game", () => {
  expect(machine.mode).toBe("controller");
  expect(variable("demo_at")).not.toBe(undefined);
  machine.pause();
  machine.resume();
  machine.input.keyDown(press("Enter"), nes.cpu.cycles);
  expect(nes.controller1.buttons.start).toBe(true);
  machine.input.keyUp(press("Enter"), nes.cpu.cycles);
  pass(0.2);
  expect(nes.controller1.buttons.start).toBe(false);
});

test("steps to the end of a picture", () => {
  machine.pause();
  for (let picture = 0; picture < 3; picture++) {
    const { frame } = nes.ppu;
    machine.step("frame");
    expect(nes.ppu.frame).toBe(frame + 1);
    expect(nes.ppu.line).toBe(240);
  }
});

test("knows how long a picture still takes", () => {
  for (const name of ["deep-roots", "turnip-patrol"] as const) {
    machine.start(bundled(name));
    const { computer } = machine;
    computer.runFrame();
    for (const cycles of [0, 10, 5000, 12_000, 2000]) {
      computer.run(cycles);
      const expected = cyclesLeft(computer);
      const back = computer.cpu.cycles;
      const { cycles: took } = computer.runFrame();
      expect(Math.abs(took - expected), `${name} at ${back}`).toBeLessThanOrEqual(2);
      expect(took).toBeLessThanOrEqual(COMPUTERS[name === "deep-roots" ? "nes" : "c64"].pictureCycles + 1);
    }
  }
});

test("reset starts the game over, still with the controller", () => {
  pass(1);
  machine.pressReset();
  expect(machine.mode).toBe("controller");
  pass(1);
  expect(machine.lockedUp).toBe(false);
  expect(variable("mode")).toBeDefined();
});

test("goes back a step, and lets go of the buttons from then", () => {
  machine.input.keyDown(press("ArrowRight"), nes.cpu.cycles);
  pass(0.5);
  machine.pause();
  const { cycles } = nes.cpu;
  machine.step("instruction");
  expect(machine.back()).toBe(1);
  expect(nes.cpu.cycles).toBeLessThanOrEqual(cycles);
  machine.input.keyUp(press("ArrowRight"), nes.cpu.cycles);
  machine.resume();
  pass(0.2);
  expect(Object.values(nes.controller1.buttons)).not.toContain(true);
});

// Names and banks

test("uses only the names of the banks that are showing", () => {
  const inBank = (bank: number) => bundled("deep-roots").labels.filter((label) => label.bank === bank);
  const before = toNextRegion();
  const showing = nes.bankAt(0x8000)!;
  machine.pause();
  for (const { address, name } of inBank(showing)) expect(machine.names.at(address)).toBe(name);
  // Every region has a routine called this. The one that is showing counts.
  const move = (bank: number) => inBank(bank).find(({ name }) => name === "move")!.address;
  expect(machine.names.locate("move")).toEqual({ address: move(showing), bank: showing });
  expect(machine.names.at(move(before), before)).toBe("move");
  expect(machine.names.all().filter((name) => name === "move")).toHaveLength(1);
  expect(machine.names.places().filter(({ name }) => name === "move")).toHaveLength(4);
});

test("finds a name that is in a hidden bank, but doesn't use it", () => {
  let showing = 1;
  const labels = [
    { address: 0x8000, bank: 1, name: "one", code: true },
    { address: 0x8000, bank: 2, name: "two", code: true },
    { address: 0x8010, bank: 2, name: "table", code: false, size: 4 },
    { address: 0xc000, name: "always", code: true },
  ];
  const names = new Names(labels, new Uint8Array(), { count: 4, bankAt: (address) => (address < 0xc000 ? showing : 3) });
  expect([names.at(0x8000), names.at(0x8010), names.at(0xc000)]).toEqual(["one", "", "always"]);
  expect([names.find("two"), names.locate("two")]).toEqual([null, { address: 0x8000, bank: 2 }]);
  expect(names.whereIs(0x8020, [])).toBe("one");
  expect(names.update()).toBe(false);
  showing = 2;
  expect(names.update()).toBe(true);
  expect([names.at(0x8000), names.at(0x8010), names.whereIs(0x8020, [])]).toEqual(["two", "table", "table"]);
  // A routine doesn't go on into the next bank.
  showing = 0;
  names.update();
  expect(names.whereIs(0x8020, [{ name: "Cartridge program", start: 0x8000, end: 0xffff }])).toBe("Cartridge program, bank 0");
  expect(names.dependsOnBank(0xc000)).toBe(false);
});

test("another bank is other code, so the code panel is laid out again", () => {
  const { names } = machine;
  const first = layOut(nes, names);
  toNextRegion();
  machine.pause();
  expect(machine.names).toBe(names);
  const second = layOut(nes, names, first);
  expect(second).not.toBe(first);
  for (const { address, name, code } of names.labels().filter(({ address }) => address >= 0x8000)) {
    const row = second.read(nes, second.rowOf(address));
    expect([row.label, row.isCode], name).toEqual([names.at(address), code]);
  }
});

test("a breakpoint beside a line is only for the bank that was there", () => {
  machine.pause();
  const bank = nes.bankAt(0x8000)!;
  expect(machine.toggleBreakpoint(0x8100)).toBe(true);
  expect(machine.breakpoints[0]).toMatchObject({ first: 0x8100, bank });
  expect(describeRange(machine.names, machine.breakpoints[0])).toBe(`${bank}:8100`);
  expect(machine.toggleBreakpoint(0x8100)).toBe(false);
  // The last bank never moves, so there is no need to say.
  machine.toggleBreakpoint(0xc10b);
  expect(machine.breakpoints[0].bank).toBeNull();
});

test("reads an address with a bank", () => {
  expect(readRange(machine.names, "3:8123")).toEqual({ first: 0x8123, last: 0x8123, bank: 3 });
  expect(readRange(machine.names, "3:8000-80ff")).toEqual({ first: 0x8000, last: 0x80ff, bank: 3 });
  expect(() => readRange(machine.names, "8:8000")).toThrow("It has banks 0 to 7.");
  machine.start(bundled("pellet-eater"));
  expect(() => readRange(machine.names, "3:8000")).toThrow("Nothing here is divided into banks.");
});

test("pauses at a name in a bank that isn't there yet", () => {
  const { bank, name } = bundled("deep-roots").labels.find(
    ({ name, bank, code }) => bank !== undefined && bank !== nes.bankAt(0x8000) && code && name === "move",
  )!;
  machine.addBreakpoint({ ...readRange(machine.names, `${bank}:${bundled("deep-roots").labels.find((it) => it.bank === bank && it.name === name)!.address.toString(16)}`), when: "run" });
  pass(120, () => !machine.running);
  expect(machine.stop?.reason).toBe("breakpoint");
  expect(nes.bankAt(0x8000)).toBe(bank);
  expect(describeStop(machine, machine.stop!)).toContain(`(move, in bank ${bank})`);
});

// Looking at other banks

test("looking at another bank pauses, and the game never knows", () => {
  const twin = new Machine(() => 0, null);
  twin.start(bundled("deep-roots"));
  const [bank, other] = [nes.bankAt(0x8000)!, 3];
  const { board } = nes;
  const start = nes.cpu.cycles;

  expect(machine.lookAtBank(bank)).toBe(0x8000);
  expect(machine.running).toBe(true);
  expect(machine.lookAtBank(other)).toBe(0x8000);
  expect([machine.running, machine.lookingAt, nes.bankAt(0x8000)]).toEqual([false, other, other]);
  expect(machine.lookAtBank(99)).toBeNull();
  machine.lookAtBank(other);
  machine.step("instruction");
  expect([machine.lookingAt, nes.board]).toEqual([null, board]);

  machine.lookAtBank(other);
  machine.lookAway();
  expect([machine.lookingAt, nes.board]).toEqual([null, board]);
  machine.lookAtBank(other);
  machine.resume();
  pass(1);
  machine.pause();
  twin.pause();
  twin.computer.run(nes.cpu.cycles - twin.computer.cpu.cycles);
  expect(nes.cpu.cycles).toBeGreaterThan(start + REAL_TIME / 2);
  expect(nes.wholePicture()).toEqual(twin.computer.wholePicture());
  expect(nes.ram).toEqual(twin.nes!.ram);
});

test("choosing a bank goes to it in the code", () => {
  const page = new Page(machine);
  page.goToBank(2);
  expect([page.code.line, page.code.following, page.wanted]).toEqual([0x8000, false, 0x8000]);
  page.keepUp();
  expect(page.code.following).toBe(false);
  page.goToCode(0x8100, 1);
  expect([machine.lookingAt, page.code.line]).toEqual([1, 0x8100]);
});

test("goes to where an instruction is now, if its bank comes back somewhere else", async () => {
  // 128K on an MMC3 board, doing nothing: JMP $E000
  const bytes = new Uint8Array(16 + 0x20000);
  bytes.set([0x4e, 0x45, 0x53, 0x1a, 8, 0, 0x40]);
  bytes.set([0x4c, 0x00, 0xe0], 16 + 0x1e000);
  bytes.set([0x00, 0xe0], 16 + 0x1fffc);
  expect(await machine.openFile(file("big.nes", bytes))).toBe(true);
  nes = machine.nes!;
  // This board has two places for a bank, and shows one that is out of view in the second.
  const showing = nes.programWindows().map(({ bank }) => bank);
  const hidden = [...Array(16).keys()].find((bank) => !showing.includes(bank))!;
  const page = new Page(machine);
  page.goToCode(0x8123, hidden);
  expect(nes.bankAt(0xa123)).toBe(hidden);
  expect([page.code.line, page.wanted]).toEqual([0xa123, 0xa123]);
  // It is in view now, so it stays where it is.
  page.goToCode(0x8456, hidden);
  expect(page.code.line).toBe(0xa456);
  page.goTo(0x8007, hidden);
  expect(page.selected).toBe(0xa007);
});

test("only an NES has the panels about cartridges, and they come first", () => {
  const page = new Page(machine);
  page.view = "inside";
  const panels = () => cardsOf(page.layout.body).flatMap((card) => card.panels);
  expect(panels()).toContain("cartridge");
  expect(cardsOf(page.layout.body).find((card) => card.panels.includes("bytes"))!.panels.slice(0, 4)).toEqual(["cartridge", "tiles", "sound", "bytes"]);
  machine.start(bundled("basic"));
  expect(panels()).not.toContain("cartridge");
  expect(panels()).not.toContain("tiles");
});

// The panels

test("maps each chip's banks to its windows", () => {
  const maps = () => mapChips(nes, nes.programWindows(), nes.switches);
  const rom = () => maps().find(({ chip }) => chip === "ProgramRom")!;
  machine.lookAway();
  pass(1);
  expect(rom().banks).toHaveLength(8);
  expect(rom().banks.filter(({ use }) => use === "now").map(({ number }) => number)).toEqual([nes.bankAt(0x8000), 7]);
  const before = toNextRegion();
  expect(rom().windows.map(({ isFresh }) => isFresh)).toEqual([true, false]);
  expect(rom().banks[before].use).toBe("lately");
  expect(nes.switches.at(-1)).toMatchObject({ from: before, window: { bank: nes.bankAt(0x8000) } });
  expect(machine.names.whereIs(nes.switches.at(-1)!.instruction, nes.regions())).toBe("choose_bank");
});

test("shows every bank a picture uses, when they change partway down it", () => {
  machine.start(bundled("night-train"));
  nes = machine.nes!;
  pass(2);
  const [map] = mapChips(nes, nes.pictureWindows(), nes.switches);
  expect(map).toMatchObject({ chip: "PictureRom", bankSize: 1024 });
  expect(map.banks).toHaveLength(16);
  expect(map.banks.filter(({ use }) => use !== "")).not.toHaveLength(0);
});

test("reads a shape's dots", () => {
  const shape = new Uint8Array(16);
  [shape[0], shape[8], shape[7]] = [0b1000_0001, 0b1100_0000, 0b0000_0001];
  const dots = dotsOf(shape, 0);
  expect([...dots.subarray(0, 8)]).toEqual([3, 2, 0, 0, 0, 0, 0, 1]);
  expect(dots[63]).toBe(1);
});

test("finds which colors each shape is drawn with", () => {
  nes.change({ ppu: { control: 0x10, sprites: new Uint8Array(256).fill(0xff) } });
  for (let at = 0x2000; at < 0x3000; at++) nes.pokePicture(at, 0);
  // The second place in the third row, whose colors are the lower left corner's.
  nes.pokePicture(0x2041, 0x2a);
  nes.pokePicture(0x23c0, 0b0010_0000);
  const sprites = nes.ppu.sprites;
  sprites.set([100, 0x44, 0x03, 50]);
  nes.change({ ppu: { sprites } });
  const uses = findUses(nes);
  expect(uses[256 + 0x2a]).toBe(2);
  expect(uses[0x44]).toBe(7);
  expect(uses[0x45]).toBe(UNUSED);
});

test("says what each chip is doing", () => {
  const facts = () => Object.fromEntries(describeChips(nes).map(({ name, facts }) => [name, facts]));
  const text = (chip: string, name: string) => facts()[chip].find((fact) => fact.name === name)?.text;
  pass(1);
  expect(text("Video chip", "Shows")).toBe("Background and sprites");
  expect(text("Cartridge", "Board")).toBe("MMC1");
  nes.change({ controller1: { buttons: { a: true, left: true } } });
  expect(text("Controller", "Held")).toBe("A, Left");
  machine.start(bundled("night-train"));
  nes = machine.nes!;
  pass(1);
  expect(text("Cartridge", "Counter")).toMatch(/lines? left, then it interrupts/);
});

// The console

/** Type a command and return its result. */
function type(line: string, said: string[] = []) {
  const [name, ...words] = line.split(" ");
  const command = commands(machine).find((command) => command.name === name)!;
  return command.run(words, { say: (line) => said.push(line), signal: { aborted: false } }) as Record<string, unknown>[];
}

test("the console shows banks and switches", () => {
  const said: string[] = [];
  const rows = type("banks", said);
  expect(said[0]).toMatch(/MMC1/);
  expect(rows.map(({ addresses, bank }) => [addresses, bank])).toContainEqual(["C000-FFFF", "7 of 0-7"]);
  toNextRegion();
  expect(type("switches")[0]).toMatchObject({ at: "8000", size: "16 KB", by: expect.stringContaining("choose_bank") });
  expect(greeting(machine)).toMatch(/NES/);
  machine.start(bundled("pellet-eater"));
  expect(() => type("banks")).toThrow("A C64 is running.");
});

test("the console pauses in one bank, and says when a name is in another", () => {
  const said: string[] = [];
  const { address } = bundled("deep-roots").labels.find(({ name, bank }) => bank === 3 && name === "move")!;
  const place = `3:${address.toString(16)}`;
  type(`break ${place}`, said);
  expect(said.pop()).toBe("Will pause at move in bank 3.");
  expect(machine.breakpoints[0].bank).toBe(3);
  expect(type("break")[0]).toMatchObject({ address: place.toUpperCase(), name: "move", now: "in another bank" });
  expect(() => type(`dis ${place}`)).toThrow(/is in bank 3, but bank \d is at/);
  type("break move", said);
  expect(said.pop()).toMatch(/^Will pause at .* \(move, in bank \d\)\.$/);
  type("delete move", said);
  type(`delete ${place}`, said);
  expect(machine.breakpoints).toHaveLength(0);
});

test("everything the README and the suggestions name is there", () => {
  for (const [id, name] of [["deep-roots", "choose_bank"], ["night-train", "new_part"]] as const) {
    machine.start(bundled(id));
    expect(machine.names.find(name)).not.toBeNull();
    for (const line of bundled(id).suggestions) expect(() => type(line.replaceAll("'", "")), line).not.toThrow();
  }
});

// People's own cartridges

test("runs someone's own cartridge", async () => {
  machine.start(bundled("turnip-patrol"));
  expect(await machine.openFile(file("Mine.NES", bundled("night-train").file))).toBe(true);
  expect([machine.title, machine.program, machine.mode]).toEqual(["Mine.NES", null, "controller"]);
  expect(machine.is("nes")).toBe(true);
  pass(1);
  expect(machine.names.whereIs(0x9000, machine.computer.regions())).toBe("Cartridge program, bank 0");
  await machine.openFile(file("other.nes", bundled("deep-roots").file));
  expect(machine.names.whereIs(0xc000, machine.computer.regions())).toBe("Cartridge program, bank 7");
});

test("says what every kind of cartridge does", async () => {
  for (const mapper of [0, 1, 2, 3, 4, 5, 7, 9, 10, 11, 34, 66, 71, 118, 119, 206]) {
    const bytes = new Uint8Array(16 + 0x8000 + 0x2000);
    bytes.set([0x4e, 0x45, 0x53, 0x1a, 2, 1, (mapper & 15) << 4, mapper & 0xf0]);
    expect(await machine.openFile(file("mine.nes", bytes)), `mapper ${mapper}`).toBe(true);
    // Its name, and a few words after it.
    expect(describeBoard(machine.nes!)[0].text, `mapper ${mapper}`).toBe(machine.nes!.boardName);
  }
  const nina = new Uint8Array(16 + 0x8000 + 0x4000);
  nina.set([0x4e, 0x45, 0x53, 0x1a, 2, 2, 0x20, 0x20]);
  await machine.openFile(file("mine.nes", nina));
  expect(describeBoard(machine.nes!)[0].text).toBe("NINA-001");
});

/** Open a cartridge with nothing on its chips, and set its board up. */
async function openBoard(mapper: number, change: object) {
  const bytes = new Uint8Array(16 + 0x8000 + 0x10000);
  bytes.set([0x4e, 0x45, 0x53, 0x1a, 2, 8, (mapper & 15) << 4, mapper & 0xf0]);
  await machine.openFile(file("mine.nes", bytes));
  nes = machine.nes!;
  nes.change({ cartridge: { ...nes.cartridge, board: { ...nes.board, ...change } as BoardState } });
}

test("shows both banks that a picture can switch between", async () => {
  await openBoard(9, { picture_banks: [[3, 5], [18, 7]], second: [true, false] });
  expect(findChoices(nes)).toEqual([
    { start: 0, banks: [3, 5], picked: 1 },
    { start: 0x1000, banks: [2, 7], picked: 0 },
  ]);
  const [map] = mapChips(nes, nes.pictureWindows(), nes.switches);
  const uses = (use: string) => map.banks.filter((bank) => bank.use === use).map(({ number }) => number);
  expect([uses("now"), uses("lately")]).toEqual([[2, 5], [3, 7]]);
  await openBoard(4, {});
  expect(findChoices(nes)).toEqual([]);
});

test("says which screens a game chose, one by one", async () => {
  await openBoard(118, { select: 0x80, banks: [0, 0, 0, 0x80, 0x80, 0, 0, 1] });
  expect(describeScreens(nes)).toBe("Chosen one by one: first, second, second, first");
  await openBoard(118, {});
  expect(describeScreens(nes)).toBe("Only the first");
});

/** Tell the cartridge several things, as a program would. */
const order = (...orders: [number, number][]) => orders.forEach(([address, value]) => nes.busWrite(address, value));

test("shows what sprites and the background each see", async () => {
  await openBoard(5, {});
  expect(viewsOf(nes).map(({ who }) => who)).toEqual(["The processor", "The video chip"]);
  order([0x5120, 9], [0x5128, 17], [0x2000, 0x20]);
  const [, sprites, background] = viewsOf(nes);
  expect([sprites, background].map(({ who, windows }) => [who, windows.map(({ bank }) => bank)])).toEqual([
    ["Sprites", [9, 1, 2, 3, 4, 5, 6, 7]], ["The background", [17, 9, 10, 11, 17, 9, 10, 11]],
  ]);
  const said = type("banks").map(({ seen_by, addresses, bank }) => `${seen_by} ${addresses} ${bank}`);
  expect(said).toContain("sprites 0000-03FF 9 of 0-63");
  expect(said).toContain("background 0000-03FF 17 of 0-63");
  // Only the window that was switched is fresh.
  pass(1);
  order([0x5121, 30]);
  const fresh = (windows: BankWindow[]) => mapChips(nes, windows, nes.switches)[0].windows.filter(({ isFresh }) => isFresh).map(({ bank }) => bank);
  expect(fresh(viewsOf(nes)[1].windows)).toContain(30);
  expect(fresh(viewsOf(nes)[2].windows)).not.toContain(30);
  // The shapes are each's own too.
  nes.change({ cartridge: { ...nes.cartridge, chr_rom: Uint8Array.from({ length: 0x10000 }, (_, at) => at >> 10) } });
  const drawnWith = (windows: BankWindow[]) => [...shapesIn(nes, windows)].filter((_, at) => at % 0x400 === 0);
  expect(drawnWith(viewsOf(nes)[2].windows)).toEqual([17, 9, 10, 11, 17, 9, 10, 11]);
});

test("shows few shapes as often as the video chip sees them", async () => {
  await openBoard(0, {});
  nes.change({ cartridge: { ...nes.cartridge, chr_rom: Uint8Array.from({ length: 0x1000 }, (_, at) => at >> 10) } });
  const shapes = shapesIn(nes, nes.pictureWindows());
  expect(shapes.length).toBe(0x2000);
  expect([...shapes]).toEqual([...nes.peekPictureRange(0, 0x2000)]);
});

test("finds the uses of one or the other", () => {
  nes.change({ ppu: { control: 0, sprites: new Uint8Array(256).fill(0xff) } });
  for (let at = 0x2000; at < 0x3000; at++) nes.pokePicture(at, 0);
  const sprites = nes.ppu.sprites;
  sprites.set([100, 0x44, 0x03, 50]);
  nes.change({ ppu: { sprites } });
  expect([findUses(nes, "sprites")[0], findUses(nes, "sprites")[0x44]]).toEqual([UNUSED, 7]);
  expect([findUses(nes, "background")[0], findUses(nes, "background")[0x44]]).toEqual([0, UNUSED]);
});

test("maps memory that is among the program", async () => {
  await openBoard(5, {});
  order([0x5114, 0x02]);
  const ram = mapChips(nes, nes.programWindows(), nes.switches).find(({ chip }) => chip === "ProgramRam")!;
  expect(ram.windows.map(({ start, bank }) => [start, bank])).toEqual([[0x6000, 0], [0x8000, 2], [0xa000, 0], [0xc000, 0]]);
  expect(ram.banks).toHaveLength(8);
});

test("says what an MMC5 is up to", async () => {
  await openBoard(5, { line: 57, drawing: true, target: 120, enabled: true, factors: [12, 30], extra_mode: 2, screens: 0b11_01_10_00 });
  const text = (name: string) => describeBoard(nes).find((fact) => fact.name === name)?.text;
  expect(text("Line")).toBe("57 of the picture, interrupts at 120");
  expect(text("Multiplier")).toBe("12 × 30 = 360");
  expect(text("Its memory")).toBe("Data");
  expect(text("Waiting")).toBeUndefined();
  expect(describeScreens(nes)).toBe("Chosen one by one: first, the chip's, second, one tile");
  await openBoard(5, { drawing: false, target: 120, enabled: false, interrupting: true });
  expect(text("Line")).toBe("Between two pictures, won't interrupt at 120");
  expect(text("Waiting")).toBeUndefined();
  await openBoard(5, { target: 240, enabled: true, interrupting: true });
  expect(text("Line")).toBe("Between two pictures, no interrupt");
  expect(text("Waiting")).toBe("The interrupt for reaching its line");
});

test("says what an MMC5 puts in the picture by itself", async () => {
  await openBoard(5, { extra_mode: 2, split: 0x8a, fill_tile: 0x25, screens: 0b11_01_10_00 });
  const text = (name: string) => describeChip(nes).find((fact) => fact.name === name)?.text;
  expect(text("Screens")).toBe("first, the chip's, second, one tile (25)");
  // Its memory is for data, so there is no picture to put beside the other.
  expect(text("Split")).toBe("None");
  const others = () => viewsOf(nes).map(({ others }) => others);
  expect(others()).toEqual([[], []]);

  await openBoard(5, { extra_mode: 0, split: 0x8a, split_scroll: 100, split_bank: 2 });
  expect(text("Split")).toBe("Columns 0 to 9, starting at line 100, bank 2");
  expect(others()).toEqual([[], [0x2000]]);
  await openBoard(5, { extra_mode: 0, split: 0xca, split_bank: 1 });
  expect(text("Split")).toBe("Columns 10 to 31, starting at line 0, bank 1");
  await openBoard(5, { extra_mode: 0, split: 0x81 });
  expect(text("Split")).toBe("Column 0, starting at line 0, bank 0");
  await openBoard(5, { extra_mode: 0, split: 0x80 });
  expect(text("Split")).toBe("On, but no column wide");

  // Each tile picks a bank with six bits, and two are for its colors.
  await openBoard(5, { extra_mode: 1, tall: true, split: 0 });
  const extra_screens = new Uint8Array(1024).fill(0x41, 0, 480).fill(0xc3, 480, 960).fill(2, 960);
  nes.change({ cartridge: { ...nes.cartridge, extra_screens } });
  const [, sprites, background] = viewsOf(nes);
  expect([sprites.others, background.others]).toEqual([[], [0x1000, 0x3000]]);
  const [map] = mapChips(nes, background.windows, [], background.others);
  const inView = map.banks.filter(({ use }) => use).map(({ number }) => number);
  expect(inView).toEqual(expect.arrayContaining([4, 5, 6, 7, 12, 13, 14, 15]));
  expect(mapChips(nes, background.windows, []).find(({ chip }) => chip === map.chip)!.banks[12].use).toBe("");
});

test("maps shapes in ROM and in memory apart", async () => {
  await openBoard(119, { banks: [0, 2, 0x41, 5, 6, 7, 0, 1] });
  const maps = mapChips(nes, nes.pictureWindows(), nes.switches);
  expect(maps.map(({ chip, banks, windows }) => [chip, banks.length, windows.map(({ bank }) => bank)])).toEqual([
    ["PictureRom", 64, [0, 1, 2, 3, 5, 6, 7]],
    ["PictureRam", 8, [1]],
  ]);
  // Both are still in the cartridge when only one of them is in view.
  const windowsOf = () => mapChips(nes, nes.pictureWindows(), nes.switches).map(({ chip, banks, windows }) => [chip, banks.length, windows.length]);
  await openBoard(119, {});
  expect(windowsOf()).toEqual([["PictureRom", 64, 8], ["PictureRam", 8, 0]]);
  await openBoard(119, { banks: [0x40, 0x42, 0x44, 0x45, 0x46, 0x47, 0, 1] });
  expect(windowsOf()).toEqual([["PictureRom", 64, 0], ["PictureRam", 8, 8]]);
});

test("names a board it doesn't have, and what was running goes on", async () => {
  const bytes = bundled("deep-roots").file.slice();
  bytes[6] = (bytes[6] & 0x0f) | 0xd0; // Mapper 13, which one game had
  const { computer } = machine;
  expect(await machine.openFile(file("castle.nes", bytes))).toBe(false);
  expect(machine.problem).toMatch(/castle\.nes can't be used: .*mapper 13/);
  expect(machine.computer).toBe(computer);
  expect(await machine.openFile(file("empty.nes", new Uint8Array(3)))).toBe(false);
  expect(machine.computer).toBe(computer);
  expect(machine.running).toBe(true);
});

test("keeps a cartridge's saved memory for next time", () => {
  const browser = store();
  const own = () => new Machine(() => 0, browser);
  const first = own();
  first.start(bundled("deep-roots"));
  first.computer.poke(0x7ffe, 0x5a);
  first.refresh(5000);
  expect(first.keepsMemory).toBe(true);
  expect([...browser.kept.keys()]).toHaveLength(1);

  const next = own();
  expect(next.keepsMemory).toBeNull();
  next.start(bundled("deep-roots"));
  expect(next.computer.peek(0x7ffe)).toBe(0x5a);
  // What was changed a moment ago counts too.
  next.computer.poke(0x7ffe, 0x5b);
  next.restart();
  expect(next.computer.peek(0x7ffe)).toBe(0x5b);
  next.computer.poke(0x7ffe, 0x5c);
  next.start(bundled("night-train"));
  expect(next.keepsMemory).toBeNull();
  next.start(bundled("deep-roots"));
  expect(next.computer.peek(0x7ffe)).toBe(0x5c);
});

test("opening the same cartridge again goes on from what it saved a moment ago", async () => {
  // Chosen from a disk, it is read afresh each time. Without storage too.
  for (const browser of [store(), null]) {
    const own = new Machine(() => 0, browser);
    const again = () => own.openFile(file("mine.nes", bundled("deep-roots").file));
    await again();
    own.computer.poke(0x7ffe, 0x5a);
    await again();
    expect(own.computer.peek(0x7ffe)).toBe(0x5a);
    own.refresh(5000);
    expect(own.computer.peek(0x7ffe)).toBe(0x5a);
    // Another cartridge doesn't get it.
    await own.openFile(file("other.nes", bundled("night-train").file));
    expect(own.nes!.savedMemory()).toBeUndefined();
  }
});

test("goes on without storage, and says so", () => {
  const full: Store = { getItem: () => null, setItem: () => { throw new Error("full"); } };
  const other = new Machine(() => 0, full);
  other.start(bundled("deep-roots"));
  other.computer.poke(0x7ffe, 1);
  other.refresh(5000);
  expect(other.keepsMemory).toBe(false);
  expect(other.running).toBe(true);
  const saves = new Saves(store());
  expect(saves.load(new Uint8Array(4))).toBeNull();
  saves.keep(new Uint8Array(4), new Uint8Array([1, 2, 255]));
  expect(saves.load(new Uint8Array(4))).toEqual(new Uint8Array([1, 2, 255]));
  expect(saves.load(new Uint8Array(5))).toBeNull();
});

// The controller

function press(code: string, more: Partial<KeyPress> = {}): KeyPress {
  return { code, key: code, ctrlKey: false, metaKey: false, altKey: false, repeat: false, ...more };
}

test("keys and touch buttons work the controller, several at once", () => {
  let buttons = {} as ButtonsState;
  const input = new Input({ joystick() {}, press() {}, release() {}, controller: (state) => (buttons = state) });
  input.setMode("controller");
  const LONG = 10 * COMPUTERS.nes.pictureCycles;
  for (const [code, button] of [
    ["ArrowLeft", "left"], ["KeyW", "up"], ["KeyX", "a"], ["Space", "a"], ["KeyZ", "b"], ["Enter", "start"], ["ShiftRight", "select"],
  ] as const) {
    expect(input.keyDown(press(code), 0)).toBe(true);
    expect(buttons[button], code).toBe(true);
    input.keyUp(press(code), LONG);
    expect(buttons[button], code).toBe(false);
  }
  input.pushButton("right", 0);
  input.pushButton("a", 0);
  expect([buttons.right, buttons.a]).toEqual([true, true]);
  input.letGoButton("right", LONG);
  expect([buttons.right, buttons.a]).toEqual([false, true]);
  // A quick tap still lasts long enough for the game to see it.
  input.letGoButton("a", LONG);
  input.pushButton("b", LONG);
  input.letGoButton("b", LONG + 10);
  expect(buttons.b).toBe(true);
  input.settle(LONG + 3 * COMPUTERS.nes.pictureCycles);
  expect(buttons.b).toBe(false);
  expect(input.keyDown(press("KeyQ"), 0)).toBe(false);
});

test("every program in the list runs on its own computer", () => {
  for (const program of programs()) {
    machine.start(program);
    expect(machine.is(program.computer)).toBe(true);
    expect(machine.mode).toBe(program.controls);
    pass(0.5);
    expect([machine.lockedUp, machine.running, machine.computer.missingHardware()]).toEqual([false, true, []]);
  }
});
