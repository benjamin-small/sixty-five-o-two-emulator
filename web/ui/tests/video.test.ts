import { beforeEach, expect, test } from "vitest";
import { Machine } from "../src/lib/machine.svelte";
import { describeChips } from "../src/lib/chips";
import { describeWait } from "../src/lib/computers";
import { awaited, bestOf, blocksOf, describeCycle, describeShowing, hiddenBy, outlines, paintSprite, spritesNow, summarize } from "../src/lib/video";
import { spritesOn, stopAt } from "./sprites";

let machine: Machine;
beforeEach(() => {
  machine = new Machine();
  spritesOn(machine);
});

// One line

test("says what the chip and the processor do on a cycle", () => {
  stopAt(machine, 101, 58);
  const { first, second, processor } = describeCycle(machine.c64, 58);
  expect(first).toMatch(/^Reads where sprite 0's shape is, from 07F8 \(its “pointer”\)\.$/);
  expect(second).toBe("Reads 8 dots of sprite 0, from 0343.");
  expect(processor).toBe("Has waited since cycle 55. The chip fetches sprite 0.");
  expect(describeCycle(machine.c64, 56).processor).toMatch(/^Has waited since cycle 55\. The chip needs the bus for sprite 0\..*three cycles early/);
});

test("says which sprites have nothing to fetch", () => {
  stopAt(machine, 101, 63);
  expect(describeCycle(machine.c64, 60).second).toBe("Is the processor's, as sprite 1 isn't on this line.");
  // The chip keeps the bus from sprite 0 to sprite 2.
  machine.c64.busWrite(0xd015, 0b101);
  machine.c64.busWrite(0xd005, 100);
  machine.c64.runFrame();
  stopAt(machine, 101, 63);
  expect(describeCycle(machine.c64, 60)).toEqual({
    first: "Reads where sprite 1's shape is, from 07F9 (its “pointer”).",
    second: "Not used, though the processor has to wait, as sprite 1 isn't on this line.",
    processor: expect.stringMatching(/^Has waited since cycle 55\. The chip needs the bus for sprite 2\./),
  });
});

test("says why the chip asks early, and what a bad line is", () => {
  stopAt(machine, 107, 40);
  expect(describeCycle(machine.c64, 13).processor).toMatch(/new row.*three cycles early/);
  expect(describeCycle(machine.c64, 40).processor).toMatch(/^Has waited since cycle 12\..*“bad line”/);
  expect(describeCycle(machine.c64, 40).second).toMatch(/^Reads the next character of the new row, from 05[0-9A-F]{2}, and its color/);
  expect(describeCycle(machine.c64, 11).first).toMatch(/^Reads 3F[0-9A-F]{2} so that memory doesn't forget/);
  expect(describeCycle(machine.c64, 11).second).toBe("Is the processor's.");
  expect(describeCycle(machine.c64, 11).processor).toMatch(/^(Reads|Writes) /);
});

test("a row that a program asks for late isn't fetched until the chip has the bus", () => {
  // Line 102 isn't a bad line, until the program says so.
  stopAt(machine, 102, 29);
  machine.c64.busWrite(0xd011, 0x18 | (102 & 7));
  stopAt(machine, 102, 50);
  const processor = (cycle: number) => describeCycle(machine.c64, cycle).processor;
  const { line_cycles } = machine.c64.vic;
  expect(line_cycles.findIndex(({ second }) => second !== null)).toBe(32);
  for (const cycle of [30, 31, 32]) if (line_cycles[cycle - 1].waited) expect(processor(cycle)).toMatch(/is about to fetch a new row/);
  expect(line_cycles[31].waited).toBe(true);
  expect(processor(33)).toMatch(/The chip fetches a new row/);
});

test("a read is described as what it was for then, whatever the chip shows now", () => {
  const { c64 } = machine;
  c64.busWrite(0xd011, 0x3b);
  stopAt(machine, 107, 63);
  c64.busWrite(0xd011, 0x1b);
  // Only some bitmaps use the color memory, and which isn't settled yet when it is read.
  expect(describeCycle(c64, 40).second).toMatch(/^Reads two colors for the bitmap, from 05[0-9A-F]{2}, and a third, from D9[0-9A-F]{2}, that only one in multicolor uses\.$/);
  stopAt(machine, 115, 63);
  c64.busWrite(0xd011, 0x3b);
  expect(describeCycle(c64, 40).second).toMatch(/^Reads the next character of the new row/);
});

test("counts how long the processor has waited only within one line", () => {
  // Sprites 0 to 7 on line 106 run on into line 107, which then ends in the same way.
  machine.c64.busWrite(0xd015, 0xff);
  for (let sprite = 0; sprite < 8; sprite++) machine.c64.busWrite(0xd001 + sprite * 2, 100);
  machine.c64.runFrame();
  stopAt(machine, 106, 3);
  expect(describeCycle(machine.c64, 3).processor).toMatch(/^Has waited since cycle 55 of the line before\./);
  stopAt(machine, 106, 63);
  expect(describeCycle(machine.c64, 3).processor).toMatch(/^Waits\./);
});

test("divides a line into blocks, each with a label", () => {
  stopAt(machine, 101, 63);
  const { first, second, processor } = blocksOf(machine.c64.vic);
  for (const row of [first, second, processor]) {
    expect(row.reduce((sum, { cycles }) => sum + cycles, 0)).toBe(63);
  }
  expect(first.filter(({ kind }) => kind === "dots")).toEqual([{ kind: "dots", label: "dots", from: 16, cycles: 40, old: false }]);
  expect(first.find(({ kind }) => kind === "refresh")).toMatchObject({ from: 11, cycles: 5 });
  expect(second.find(({ kind }) => kind === "sprite")).toEqual({ kind: "sprite", label: "0", from: 58, cycles: 2, old: false });
  expect(processor.find(({ kind }) => kind === "waits")).toEqual({ kind: "waits", label: "waits", from: 55, cycles: 5, old: false });
});

test("cycles not reached yet are marked as from the line before", () => {
  stopAt(machine, 102, 30);
  const { first } = blocksOf(machine.c64.vic);
  expect(first.filter(({ kind }) => kind === "dots").map(({ from, cycles, old }) => [from, cycles, old])).toEqual([[16, 15, false], [31, 25, true]]);
});

test("Bus says what each cycle waits for", () => {
  stopAt(machine, 101, 56);
  const waits = () =>
    machine.c64.recentCycles(63).filter(({ stalled }) => stalled).map((cycle) => describeWait(machine.computer, cycle));
  expect(new Set(waits())).toEqual(new Set(["waiting for sprite 0"]));
  stopAt(machine, 107, 54);
  expect(waits().at(-1)).toBe("waiting while a new row is fetched");
  expect(awaited(machine.c64.vic, 40)).toBe("row");
  expect(awaited(machine.c64.vic, 11)).toBe(null);
});

// Sprites

test("names a sprite's colors, order and touches", () => {
  const { c64 } = machine;
  c64.busWrite(0xd01b, 1);
  c64.busWrite(0xd01c, 1);
  c64.busWrite(0xd025, 1);
  c64.busWrite(0xd026, 0);
  c64.runFrame();
  c64.runFrame();
  const facts = Object.fromEntries(describeShowing(c64.vic.last_sprites_shown[0]).map(({ name, text }) => [name, text]));
  expect(facts).toMatchObject({
    Place: "x 100, y 100",
    Colors: "Yellow, white, black",
    Order: "Behind the picture",
    Size: "24 by 21 dots",
  });
});

test("knows when Memory has something else than what the chip sees", () => {
  const { c64 } = machine;
  expect([0x07f8, 0x0340, 0xc000].map((address) => hiddenBy(c64, address))).toEqual([null, null, null]);
  expect(hiddenBy(c64, 0xe000)).toMatch(/KERNAL/i);
  expect(hiddenBy(c64, 0xd800)).not.toBeNull();
  // The program takes the ROMs and the chips out of the way.
  c64.busWrite(1, 0x30);
  expect([0xa000, 0xd800, 0xe000].map((address) => hiddenBy(c64, address))).toEqual([null, null, null]);
});

test("a switch changes one sprite, whatever the program has done to the others since", () => {
  const { c64 } = machine;
  c64.busWrite(0xd015, 0b11);
  machine.setVideoRegister(0xd015 & 0x3f, 0, 0b01);
  expect(c64.vic.registers[0x15]).toBe(0b10);
});

test("counts what is on and what is seen", () => {
  const { c64 } = machine;
  expect(summarize(c64.vic, c64.vic.last_sprites_shown)).toBe("1 on, seen once in this picture");
  c64.busWrite(0xd015, 0);
  c64.runFrame();
  c64.runFrame();
  expect(summarize(c64.vic, c64.vic.last_sprites_shown)).toBe("None are on");
});

test("outlines go where a sprite's dots are", () => {
  const { c64 } = machine;
  c64.runFrame();
  const [box] = outlines(c64.vic.last_sprites_shown, 0);
  expect(box).toMatchObject({ width: 24, height: 21, seen: true });
  const { picture } = c64.vic;
  const color = (x: number, y: number) => picture[y * c64.width + x];
  expect([color(box.left, box.top), color(box.left + 23, box.top + 20)]).toEqual([7, 7]);
  expect([color(box.left - 1, box.top), color(box.left, box.top - 1), color(box.left, box.top + 21)]).not.toContain(7);
  expect(outlines(c64.vic.last_sprites_shown, 3)).toEqual([]);
});

test("a sprite being drawn is outlined whole, and isn't called out of sight", () => {
  const { c64 } = machine;
  stopAt(machine, 99, 60);
  const whole = [{ left: 108, top: 85, width: 24, height: 21, seen: true }];
  for (let cycle = 0; cycle < 24 * 63; cycle++) {
    c64.tick();
    const shown = spritesNow(c64);
    const at = `line ${c64.vic.line}, cycle ${c64.vic.cycle}`;
    expect(outlines(shown, 0), at).toEqual(whole);
    expect(summarize(c64.vic, shown), at).toBe("1 on, seen once in this picture");
    expect(describeShowing(shown[0])[0].text, at).toBe("x 100, y 100");
  }
});

test("what a sprite touches is only known for sure once it is drawn", () => {
  machine.c64.writeRam(0x0400, new Uint8Array(1000).fill(0x20));
  const touched = () => describeShowing(spritesNow(machine.c64)[0]).find(({ name }) => name === "Touched")!.text;
  machine.c64.runFrame();
  stopAt(machine, 105, 20);
  expect(touched()).toBe("Nothing yet");
  stopAt(machine, 130, 20);
  expect(touched()).toBe("Nothing");
});

test("a sprite is drawn from its first time in the picture, or that time in the last", () => {
  const { c64 } = machine;
  // A white one, then the same sprite further down in red.
  const use = (y: number, color: number) => {
    c64.busWrite(0xd001, y);
    c64.busWrite(0xd027, color);
  };
  for (let frame = 0; frame < 2; frame++) {
    stopAt(machine, 300, 20);
    use(100, 1);
    stopAt(machine, 140, 20);
    use(180, 2);
  }
  stopAt(machine, 300, 20);
  use(100, 1);
  for (const line of [50, 105, 130, 185, 250]) {
    stopAt(machine, line, 20);
    const best = bestOf(c64.vic, spritesNow(c64), 0)!;
    expect([line, best.colors[0], best.lines]).toEqual([line, 1, 21]);
  }
});

test("outlines go off the left edge, too", () => {
  const { c64 } = machine;
  const shown = c64.vic.last_sprites_shown[0];
  expect(outlines([{ ...shown, x: 490 }], 0)[0].left).toBe(-6);
  expect(outlines([{ ...shown, x: 344 }], 0)[0].left).toBe(352);
  expect(outlines([{ ...shown, x: 508 }], 0)).toEqual([]); // beyond the end of a line, so never drawn
});

test("a sprite's shape in one color or three", () => {
  const { c64 } = machine;
  const shown = { ...c64.vic.last_sprites_shown[0], colors: [7, 1, 2] as [number, number, number] };
  shown.shape[0] = 0b0001_1011;
  expect(paintSprite({ ...shown, multicolor: false }).slice(0, 8)).toEqual([null, null, null, 7, 7, null, 7, 7]);
  expect(paintSprite({ ...shown, multicolor: true }).slice(0, 8)).toEqual([null, null, 1, 1, 7, 7, 2, 2]);
  expect(paintSprite(shown)).toHaveLength(24 * 21);
});

test("Chips says how many sprites are on, and where a bitmap comes from", () => {
  const { c64 } = machine;
  const video = () => Object.fromEntries(describeChips(c64)[0].facts.map(({ name, text }) => [name, text]));
  expect(video().Sprites).toBe("1 on, seen once in this picture");
  c64.busWrite(0xd011, 0x3b);
  c64.busWrite(0xd018, 0x18);
  expect(video().Reads).toBe("Dots from 2000, their colors from 0400");
  c64.busWrite(0xd016, 0x18);
  expect(video().Reads).toBe("Dots from 2000, their colors from 0400 and color memory");
});
