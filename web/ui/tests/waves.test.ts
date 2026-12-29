import { expect, test } from "vitest";
import { lineUp, outline } from "../src/lib/waves";

/** A made-up wave, seen from some way into it. */
const wave = (shape: number[], from: number, length: number) =>
  Uint8Array.from({ length }, (_, at) => shape[(at + from) % shape.length]);
const PULSE = [9, 9, 0, 0, 0, 0, 0, 0, 0, 0];
const TRIANGLE = [0, 1, 2, 3, 4, 4, 3, 2, 1, 0];

test("a steady note stands still, wherever in its wave it is", () => {
  for (const shape of [PULSE, TRIANGLE]) {
    const seen = shape.map((_, from) => lineUp(wave(shape, from, 60), 30).levels.join());
    expect(new Set(seen).size).toBe(1);
  }
  // It begins where the wave starts to climb.
  expect([...lineUp(wave(PULSE, 4, 60), 30).levels].slice(0, 4)).toEqual([9, 9, 0, 0]);
});

test("says how far into the first wave the chip is", () => {
  expect(PULSE.map((_, from) => lineUp(wave(PULSE, from, 60), 30).now)).toEqual([0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
});

test("a wave that doesn't come round is shown from now on", () => {
  const flat = new Uint8Array(60).fill(7);
  expect(lineUp(flat, 30)).toEqual({ levels: flat.subarray(0, 30), now: null });
  // It climbs once, too late to fill the picture from there.
  const late = new Uint8Array(60).fill(9, 45);
  expect(lineUp(late, 30)).toEqual({ levels: late.subarray(0, 30), now: null });
});

test("draws the level on every step, from the top for the highest", () => {
  expect(outline(Uint8Array.of(15, 15, 0, 0, 3), 15)).toBe("M0 0H2V15H4V12H5");
  expect(outline(Uint8Array.of(0, 0), 15)).toBe("M0 15H2");
  expect(outline(new Uint8Array(0), 15)).toBe("");
});
