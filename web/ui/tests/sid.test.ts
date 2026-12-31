import type { C64 } from "emu6502-wasm";
import { beforeEach, expect, test } from "vitest";
import { describeChips } from "../src/lib/chips";
import { drawEnvelope } from "../src/lib/envelope";
import { Machine } from "../src/lib/machine.svelte";
import { describeFilter, outlineFilter } from "../src/lib/sid";
import { describeVoices, describeWrites } from "../src/lib/sound-chip";
import { bundled } from "./bundled";

let machine: Machine;
let c64: C64;

beforeEach(() => {
  machine = new Machine(() => 0);
  machine.start(bundled("pellet-eater"));
  machine.pause();
  c64 = machine.c64;
  // Its interrupts mustn't write over what a test puts in the chip.
  c64.writeRam(0xc000, new Uint8Array([0x78, 0x4c, 0x01, 0xc0])); // SEI, JMP to itself
  c64.jumpTo(0xc000);
  c64.change({ sid: { registers: new Uint8Array(32), writes: [] } });
  write([0xd418, 15]);
});

function write(...writes: [number, number][]) {
  for (const [address, value] of writes) c64.busWrite(address, value);
}
const voice = (name: string) => describeVoices(c64).find((it) => it.name === name)!;
const said = (...writes: [number, number][]) => {
  c64.change({ sid: { writes: [] } });
  write(...writes);
  return describeWrites(c64.sid.writes).map(({ words }) => words).reverse();
};
/** A G at half loudness on the first voice, started a while ago. */
const G4: [number, number][] = [[0xd400, 0x13], [0xd401, 0x1a], [0xd405, 0x24], [0xd406, 0x86], [0xd404, 0x21]];

test("says what a voice plays and where its note is, in plain words with the chip's own beside them", () => {
  write(...G4);
  c64.run(10_000);
  expect(voice("Voice 1")).toMatchObject({ note: "G4", pitch: "392 Hz", volume: null, isSilent: false, words: "Sawtooth. Rising (attack)." });
  c64.run(20_000);
  expect(voice("Voice 1").words).toBe("Sawtooth. Falling to level 136 (decay).");
  c64.run(300_000);
  expect(voice("Voice 1")).toMatchObject({ level: 136, words: "Sawtooth. Held (sustain)." });
  write([0xd402, 0], [0xd403, 0x0c], [0xd404, 0x40]);
  c64.run(5000);
  expect(voice("Voice 1").words).toBe("Pulse, high for 25% of each wave. Fading (release).");
  c64.run(1_000_000);
  expect(voice("Voice 1")).toMatchObject({ note: "", pitch: "", level: 0, isSilent: true, words: "Silent. It has no note to play." });
});

test("says which voice changes another, and that noise has no pitch", () => {
  write(...G4, [0xd40f, 0x10], [0xd404, 0x17], [0xd414, 0xf0], [0xd412, 0x81]);
  c64.run(300_000);
  expect(voice("Voice 1").words).toBe("Triangle. Started and turned over by Voice 3 (sync, ring). Held (sustain).");
  write([0xd404, 0x15]);
  expect(voice("Voice 1").words).toBe("Triangle. Turned over by Voice 3 (ring). Held (sustain).");
  expect(voice("Voice 3")).toMatchObject({ note: "", pitch: "", level: 255, words: "Noise. Held (sustain)." });
});

test("says why a voice is silent", () => {
  write(...G4);
  expect(voice("Voice 1").words).toBe("Silent. Its note was just started, and will be heard in a moment.");
  c64.run(100_000);
  write([0xd418, 0]);
  expect(voice("Voice 1").words).toBe("Silent. The chip's volume is 0.");
  write([0xd417, 1], [0xd418, 15]);
  expect(voice("Voice 1").words).toBe("Silent. It goes into the filter, which lets nothing through.");
  write([0xd417, 0], [0xd404, 1]);
  expect(voice("Voice 1").words).toBe("Silent. No wave is chosen.");
});

test("says what the filter does, and to which voices", () => {
  expect(describeFilter(c64)).toEqual({ words: "No voice goes through it. Volume 15 of 15.", isUsed: false });
  write([0xd416, 100], [0xd417, 0x81], [0xd418, 0x1f]);
  expect(describeFilter(c64)).toEqual({
    words: "Voice 1 goes through it. Lets through what is below 6,012 Hz (low-pass), at strength 8 of 15 (resonance). Volume 15 of 15.",
    isUsed: true,
  });
  write([0xd417, 0x07], [0xd418, 0x5c]);
  expect(describeFilter(c64).words).toBe(
    "All three voices go through it. Lets through what is below and above 6,012 Hz (low-pass, high-pass), at strength 0 of 15 (resonance). Volume 12 of 15.",
  );
  write([0xd418, 0x0f]);
  expect(describeFilter(c64).words).toContain("Lets nothing through.");
});

test("draws which pitches get through the filter", () => {
  const heights = () => [...outlineFilter(c64, 100, 28).matchAll(/ ([\d.]+)/g)].map(([, y]) => Number(y));
  write([0xd416, 60], [0xd417, 1], [0xd418, 0x1f]);
  const low = heights();
  expect(low).toHaveLength(101);
  expect(low[0]).toBeLessThan(10);
  expect(low[100]).toBeGreaterThan(27);
  write([0xd418, 0x4f]);
  const high = heights();
  expect(high[0]).toBeGreaterThan(27);
  expect(high[100]).toBeLessThan(10);
  write([0xd418, 0x0f]);
  expect(new Set(heights())).toEqual(new Set([28]));
});

test("writes are orders, latest first, that say only what was written", () => {
  expect(said(...G4, [0xd404, 0x20], [0xd404, 0x21], [0xd404, 0x41])).toEqual([
    "Voice 1: the fine part of its pitch",
    "Voice 1: the coarse part of its pitch, which makes G4",
    "Voice 1: rise in 16 ms, and fall in 114 ms",
    "Voice 1: hold at level 136, and fade in 204 ms",
    // The write before that was never seen, so there is no telling whether it starts one.
    "Voice 1: play a note, sawtooth",
    "Voice 1: let go of its note, sawtooth",
    "Voice 1: start a note, sawtooth",
    "Voice 1: go on with a note, pulse",
  ]);
  expect(said([0xd409, 0], [0xd40a, 8], [0xd40b, 0x47], [0xd40b, 0x08], [0xd40b, 0x08])).toEqual([
    "Voice 2: the fine part of its pulse's width",
    "Voice 2: make its pulse high for 50% of each wave",
    "Voice 2: play a note, pulse, started over by Voice 1",
    "Voice 2: let go of its note, no wave, held at the start of its wave",
    "Voice 2: no note, no wave, held at the start of its wave",
  ]);
  expect(said([0xd415, 3], [0xd416, 100], [0xd417, 0xf3], [0xd417, 0], [0xd418, 0x9f], [0xd418, 5], [0xd41b, 0], [0xd438, 7])).toEqual([
    "Filter: the fine part of its edge",
    "Filter: put its edge at 100 of 255",
    "Filter: take Voice 1 and Voice 2, at strength 15 of 15",
    "Filter: take no voice, at strength 0 of 15",
    "Volume 15 of 15, and let through what is below the filter's edge, with Voice 3 switched off",
    "Volume 5 of 15",
    "Nothing in the chip listens here",
    // The chip's addresses come round again.
    "Volume 7 of 15",
  ]);
});

test("the Chips panel says the same as the Sound panel", () => {
  write(...G4);
  c64.run(300_000);
  const { facts } = describeChips(c64).find(({ name }) => name === "Sound chip")!;
  expect(facts[0]).toEqual({ name: "Voice 1", about: { id: "c64/voice" }, text: "G4, 392 Hz, level 136 of 255. Sawtooth. Held (sustain)." });
  expect(facts.at(-1)!.name).toBe("Filter");
});

/** The points of a drawn line, as `[x, y]`. */
const points = (path: string) => path.slice(1).split("L").map((point) => point.split(" ").map(Number));
/** How high the line is at a place, between two of its points. */
function heightAt(path: string, x: number): number {
  const line = points(path);
  const next = line.findIndex(([at]) => at >= x);
  if (next <= 0) return line[Math.max(next, 0)][1];
  const [[x1, y1], [x2, y2]] = [line[next - 1], line[next]];
  return x2 === x1 ? Math.min(y1, y2) : y1 + ((x - x1) / (x2 - x1)) * (y2 - y1);
}

test("a note's dot follows its curve from beginning to end, as fast as the chip goes", () => {
  for (const [riseAndFall, holdAndFade] of [[0x24, 0x86], [0x00, 0xf0], [0x59, 0x00], [0x88, 0x58], [0x0a, 0x1a]]) {
    write([0xd404, 0], [0xd405, 0], [0xd406, 0]);
    c64.run(40_000);
    write([0xd401, 0x1a], [0xd405, riseAndFall], [0xd406, holdAndFade], [0xd404, 0x21]);
    let last = 0;
    const look = () => {
      const { registers, voices } = c64.sid;
      const { path, x, y } = drawEnvelope(registers.subarray(5), voices[0].envelope, 100, 100);
      const what = `${riseAndFall} ${holdAndFade}: ${x} ${y} on ${path}`;
      expect(x, what).toBeGreaterThanOrEqual(last - 0.01);
      expect(x, what).toBeLessThanOrEqual(100.01);
      // On a very steep part, a place that is a little off is far up or down.
      const near = [-0.3, 0, 0.3].map((by) => heightAt(path, Math.min(Math.max(x + by, 0), 100)));
      expect(y, what).toBeGreaterThan(Math.min(...near) - 2);
      expect(y, what).toBeLessThan(Math.max(...near) + 2);
      last = x;
    };
    for (let i = 0; i < 100; i++) (c64.run(12_000), look());
    write([0xd404, 0x20]);
    c64.run(10);
    for (let i = 0; i < 100; i++) (c64.run(30_000), look());
    expect(c64.sid.voices[0].envelope.level).toBe(0);
    expect(last).toBeCloseTo(100);
  }
});

test("equal times are equally wide on a note's curve", () => {
  // It falls from the top to nothing in 114 ms, more slowly the further down it is.
  const [, top, bend, next] = points(drawEnvelope(new Uint8Array([0x04, 0]), { level: 0, stage: "Release" }, 1000, 255).path);
  // From 255 to 93 takes 162 steps, and from there to 54 takes 39 of twice as long.
  expect((bend[0] - top[0]) / (next[0] - bend[0])).toBeCloseTo(162 / 78, 1);
});

test("a dot comes down past a level that it was let go above", () => {
  // It is let go near the top, though it was meant to fall to a quarter first.
  const chip = new Uint8Array([0x0a, 0x4a]);
  const at = (level: number) => drawEnvelope(chip, { level, stage: "Release" }, 100, 100);
  const places = [255, 200, 150, 100, 68, 30, 5, 0].map((level) => at(level).x);
  expect(places).toEqual([...places].sort((one, other) => one - other));
  expect(places[0]).toBeGreaterThan(points(at(255).path)[1][0] - 0.1);
  expect(places.at(-1)).toBeCloseTo(100);
});
