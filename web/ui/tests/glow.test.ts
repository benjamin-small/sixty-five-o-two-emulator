import { expect, test } from "vitest";
import { BLOCKS, Glow } from "../src/lib/glow";

const none = () => ({
  fetches: new Uint32Array(0x10000),
  reads: new Uint32Array(0x10000),
  writes: new Uint32Array(0x10000),
});

test("lights the block that was used, and only that kind", () => {
  const glow = new Glow();
  const counts = none();
  counts.writes[0xd020] = 3;
  glow.light(counts);
  expect(glow.writes[Math.floor((0xd020 / 0x10000) * BLOCKS)]).toBe(1);
  expect(glow.writes.reduce((sum, level) => sum + level)).toBe(1);
  expect(glow.reads.every((level) => level === 0)).toBe(true);
});

test("fades over a third of a second, however often it is redrawn", () => {
  const [once, often] = [new Glow(), new Glow()];
  for (const glow of [once, often]) glow.reads[0] = 1;
  once.fade(333);
  for (let i = 0; i < 20; i++) often.fade(333 / 20);
  expect(once.reads[0]).toBeCloseTo(0.05, 3);
  expect(often.reads[0]).toBeCloseTo(once.reads[0], 3);
});

test("can glow byte by byte, and goes fully dark", () => {
  const glow = new Glow(0x10000);
  const counts = none();
  counts.reads[0x1234] = 1;
  glow.light(counts);
  expect(glow.reads[0x1234]).toBe(1);
  expect(glow.reads[0x1235]).toBe(0);
  glow.fade(2000);
  expect(glow.reads[0x1234]).toBe(0);
});
