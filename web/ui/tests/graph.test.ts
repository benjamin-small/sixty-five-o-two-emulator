import type { Block } from "emu6502-wasm";
import { expect, test } from "vitest";
import { draw, type Drawing, type Size } from "../src/lib/graph";
import { Machine } from "../src/lib/machine.svelte";
import { bundled } from "./bundled";

/** As big as its text would be. */
const sizeOf = (lines: string[]): Size => ({ width: 24 + 7 * Math.max(...lines.map((line) => line.length)), height: 12 + 18 * lines.length });
const sizes = { block: ({ lines }: Block) => sizeOf(lines.map((line) => line.text)), out: () => sizeOf(["another_one"]) };

const line = (text: string, address: number) => ({ text, address, bytes: new Uint8Array(1), undocumented: false });
const block = (start: number, count: number, ...ways: Block["ways"]): Block => ({
  start, ways, lines: Array.from({ length: count }, (_, index) => line("LDA #$00", start + index)),
});
const way = (to: number, kind: Block["ways"][0]["kind"], leaves = false) => ({ to, kind, leaves });

/** All that has to be true of any drawing. Returns what it breaks. */
function faults(blocks: Block[], { boxes, wires, width, height }: Drawing): string[] {
  const found: string[] = [];
  const say = (text: string) => found.push(`${blocks[0].start.toString(16)}: ${text}`);
  if (boxes.filter((box) => box.block).length !== blocks.length) say("a block is missing");
  if (wires.length !== blocks.flatMap((it) => it.ways).length) say("a way is missing");
  for (const [index, one] of boxes.entries()) {
    if (one.x < 0 || one.y < 0 || one.x + one.width > width || one.y + one.height > height) say("a box is outside");
    for (const other of boxes.slice(index + 1)) {
      if (one.x < other.x + other.width && other.x < one.x + one.width && one.y < other.y + other.height && other.y < one.y + one.height) say("boxes overlap");
    }
  }
  // Each as [from, to, where it is the other way, which wire]
  const across: number[][] = [];
  const down: number[][] = [];
  for (const [index, { from, to, points }] of wires.entries()) {
    const [start, end] = [points[0], points.at(-1)!];
    const isOn = (x: number, box: { x: number; width: number }) => box.x <= x && x <= box.x + box.width;
    if (start.y !== from.y + from.height || !isOn(start.x, from)) say("a line doesn't start under its block");
    if (end.y !== to.y || !isOn(end.x, to)) say("a line doesn't end on top of its block");
    if (points.at(-2)!.x !== end.x || points.at(-2)!.y >= end.y) say("a line doesn't arrive from above");
    for (const [at, a] of points.slice(0, -1).entries()) {
      const b = points[at + 1];
      if (a.x !== b.x && a.y !== b.y) say("a line is slanted");
      if (Math.min(a.x, b.x) < 0 || Math.max(a.x, b.x) > width || Math.min(a.y, b.y) < 0 || Math.max(a.y, b.y) > height) say("a line is outside");
      if (boxes.some((box) => Math.max(a.x, b.x) > box.x && Math.min(a.x, b.x) < box.x + box.width && Math.max(a.y, b.y) > box.y && Math.min(a.y, b.y) < box.y + box.height)) {
        say("a line goes through a block");
      }
      if (a.y === b.y) across.push([Math.min(a.x, b.x), Math.max(a.x, b.x), a.y, index]);
      else down.push([Math.min(a.y, b.y), Math.max(a.y, b.y), a.x, index]);
    }
  }
  for (const lines of [across, down]) {
    lines.sort((one, other) => one[2] - other[2]);
    for (const [index, one] of lines.entries()) {
      for (const other of lines.slice(index + 1)) {
        if (other[2] - one[2] >= 2) break;
        if (one[3] !== other[3] && Math.min(one[1], other[1]) - Math.max(one[0], other[0]) > 1) say("lines lie on each other");
      }
    }
  }
  return found;
}

test("no blocks make an empty drawing", () => {
  const size = () => ({ width: 10, height: 10 });
  expect(draw([], { block: size, out: size })).toEqual({ boxes: [], wires: [], width: 0, height: 0 });
});

test("a choice has both ways under it, and they meet again", () => {
  const blocks = [block(0, 2, way(9, "taken"), way(2, "notTaken")), block(2, 3, way(9, "on")), block(9, 1)];
  const drawing = draw(blocks, sizes);
  expect(faults(blocks, drawing)).toEqual([]);
  const [first, middle, last] = drawing.boxes;
  expect(first.y).toBe(0);
  expect(middle.y).toBeGreaterThan(first.y + first.height);
  expect(last.y).toBeGreaterThan(middle.y + middle.height);
  expect(drawing.wires.map(({ kind }) => kind)).toEqual(["taken", "notTaken", "on"]);
});

test("a loop goes back up, beside its block", () => {
  const blocks = [block(0, 4, way(0, "taken"), way(4, "notTaken")), block(4, 1)];
  const drawing = draw(blocks, sizes);
  expect(faults(blocks, drawing)).toEqual([]);
  const { points, from, to } = drawing.wires[0];
  expect(from).toBe(to);
  expect(Math.max(...points.map(({ x }) => x))).toBeGreaterThan(from.x + from.width);
});

test("each way out has a small box of its own", () => {
  const blocks = [block(0, 1, way(0x50, "taken", true), way(1, "notTaken")), block(1, 1, way(0x50, "jump", true))];
  const drawing = draw(blocks, sizes);
  expect(faults(blocks, drawing)).toEqual([]);
  expect(drawing.boxes.filter(({ block }) => !block).map(({ address }) => address)).toEqual([0x50, 0x50]);
});

test("a way to a block that was left out of the list is a way out", () => {
  const blocks = [block(0, 1, way(0x50, "jump"))];
  const drawing = draw(blocks, sizes);
  expect(drawing.boxes).toHaveLength(2);
  expect(faults(blocks, drawing)).toEqual([]);
});

test.each(["turnip-patrol", "pellet-eater", "koi-pond", "basic", "deep-roots", "night-train", "stained-glass"] as const)("every routine of %s can be drawn", (id) => {
  const machine = new Machine();
  machine.start(bundled(id));
  const { computer } = machine;
  for (let frame = 0; frame < 120; frame++) computer.runFrame();
  computer.knownCode = machine.names.labels().filter((label) => label.code).map((label) => label.address);
  computer.findCode();
  const all = [...computer.routines()].map((start) => computer.blocks(start));
  expect(all.length).toBeGreaterThan(20);
  const began = performance.now();
  const drawings = all.map((blocks) => draw(blocks, sizes));
  const took = performance.now() - began;
  expect(all.flatMap((blocks, index) => faults(blocks, drawings[index]))).toEqual([]);
  // It is drawn again whenever someone looks at another routine.
  expect(took / all.length).toBeLessThan(5);
});
