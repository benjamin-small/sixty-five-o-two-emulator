import { expect, test } from "vitest";
import { FADE, MOST, SoundQueue, TARGET } from "../src/lib/sound-queue";

const RATE = 48_000;
const seconds = (count: number) => Math.round(count * RATE);

/** A note of 440 waves a second, carrying on from any sample. */
const note = (from: number, count: number) =>
  Float32Array.from({ length: count }, (_, at) => 0.5 * Math.cos(((from + at) * 440 * 2 * Math.PI) / RATE));

/** What a speaker is given for a while, in the pieces a browser asks for. */
function play(queue: SoundQueue, count: number): Float32Array {
  const heard = new Float32Array(Math.ceil(count / 128) * 128);
  for (let at = 0; at < heard.length; at += 128) queue.fill(heard.subarray(at, at + 128));
  return heard;
}

/** The furthest the speaker is ever told to jump. The note alone moves by 0.029 at most. */
function sharpest(heard: Float32Array): number {
  let most = Math.abs(heard[0]);
  for (let at = 1; at < heard.length; at++) most = Math.max(most, Math.abs(heard[at] - heard[at - 1]));
  return most;
}
const NO_CLICK = 0.035;

const lastHeard = (heard: Float32Array) => heard.findLastIndex((sample) => sample !== 0);

/** A queue with a note playing, and how much of the note it has been given. */
function playing() {
  const queue = new SoundQueue(RATE);
  queue.add(note(0, seconds(TARGET)));
  const heard = play(queue, seconds(0.02));
  return { queue, heard, given: seconds(TARGET) };
}

test("waits until there is enough, then plays every sample in order", () => {
  const queue = new SoundQueue(RATE);
  queue.add(note(0, seconds(TARGET) - 1));
  expect(play(queue, 1000).every((sample) => sample === 0)).toBe(true);
  expect(queue.playing).toBe(false);
  queue.add(note(seconds(TARGET) - 1, 1000));
  const heard = play(queue, 2000);
  expect(queue.playing).toBe(true);
  expect(sharpest(heard)).toBeLessThan(NO_CLICK);
  const from = seconds(FADE) + 10;
  expect([...heard.slice(from, from + 1000)]).toEqual([...note(from, 1000)]);
  expect(queue.waiting).toBe(seconds(TARGET) + 999 - heard.length);
});

test("fades within 5 ms when it is told to stop, and forgets the rest", () => {
  const { queue, heard } = playing();
  queue.stop();
  const after = play(queue, seconds(0.1));
  expect(sharpest(Float32Array.of(...heard, ...after))).toBeLessThan(NO_CLICK);
  expect(lastHeard(after)).toBeLessThan(seconds(FADE));
  expect(lastHeard(after)).toBeGreaterThan(seconds(FADE) / 2);
  expect(queue.waiting).toBe(0);
  expect(queue.playing).toBe(false);
});

test("a note doesn't hang when no more comes", () => {
  const { queue, heard } = playing();
  const after = play(queue, seconds(0.2));
  expect(sharpest(Float32Array.of(...heard, ...after))).toBeLessThan(NO_CLICK);
  expect(lastHeard(after) + heard.length).toBeLessThan(seconds(TARGET + FADE) + 1);
  // It fills up again before going on, or it would only run dry again.
  queue.add(note(0, seconds(TARGET) / 2));
  expect(play(queue, 1000).every((sample) => sample === 0)).toBe(true);
});

test("starting again at once is free of clicks, and nothing old is heard", () => {
  const { queue, heard } = playing();
  queue.stop();
  // Something quite different, as another game would be.
  queue.add(new Float32Array(seconds(TARGET)).fill(-0.25));
  const after = play(queue, seconds(0.03));
  expect(sharpest(Float32Array.of(...heard, ...after))).toBeLessThan(NO_CLICK);
  expect(after.slice(seconds(2 * FADE) + 1).every((sample) => sample === -0.25)).toBe(true);
});

test("stopping twice in the middle of a fade is free of clicks", () => {
  const { queue, heard } = playing();
  queue.stop();
  const first = play(queue, 128);
  queue.add(note(5000, seconds(TARGET)));
  const second = play(queue, 128);
  queue.stop();
  const third = play(queue, 1000);
  expect(sharpest(Float32Array.of(...heard, ...first, ...second, ...third))).toBeLessThan(NO_CLICK);
  expect(lastHeard(third)).toBeLessThan(seconds(FADE));
});

test("drops the extra when too much is waiting, without a click", () => {
  const { queue, heard, given } = playing();
  queue.add(note(given, seconds(MOST)));
  expect(queue.waiting).toBe(seconds(TARGET));
  const after = play(queue, seconds(0.03));
  expect(sharpest(Float32Array.of(...heard, ...after))).toBeLessThan(NO_CLICK * 2);
  // It goes on with the newest.
  const newest = given + seconds(MOST) - seconds(TARGET);
  expect(after[1000]).toBeCloseTo(note(newest + 1000, 1)[0], 5);
});

test("a whole second arriving at once doesn't make it late", () => {
  const queue = new SoundQueue(RATE);
  queue.add(note(0, RATE));
  expect(queue.waiting).toBe(seconds(TARGET));
});

test("adding nothing changes nothing", () => {
  const { queue, given } = playing();
  queue.add(new Float32Array(0));
  queue.add(note(given, 500));
  expect(play(queue, seconds(TARGET)).some(Number.isNaN)).toBe(false);
});
