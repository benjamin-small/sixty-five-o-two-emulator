import { expect, test } from "vitest";
import { SoundClock } from "../src/lib/sound-clock";
import { TARGET } from "../src/lib/sound-queue";

const RATE = 48_000;

interface Run {
  /** How far the sound card's clock is from the page's, in parts per million. */
  apart: number;
  refreshes: number;
  steer?: boolean;
}

/**
 * Twenty minutes of a page that makes samples on every refresh, by its own clock, and
 * a card that plays them by another. One refresh in 500 is late.
 */
function twentyMinutes({ apart, refreshes, steer = true }: Run) {
  const clock = new SoundClock();
  const card = RATE * (1 + apart / 1_000_000);
  let waiting = (TARGET + 1 / refreshes) * RATE;
  let [least, most, furthest, seed] = [Infinity, 0, 0, 1];
  const chance = () => (seed = (seed * 48_271) % 2_147_483_647) / 2_147_483_647;
  for (let time = 0; time < 20 * 60; ) {
    const passed = (chance() < 0.002 ? 1 + Math.floor(chance() * 3) : 1) / refreshes;
    time += passed;
    waiting -= card * passed;
    least = Math.min(least, waiting);
    const share = steer ? clock.share(waiting / RATE, passed) : 1;
    waiting += Math.round(RATE * share) * passed;
    most = Math.max(most, waiting);
    furthest = Math.max(furthest, Math.abs(share - 1));
  }
  return { least: least / RATE, most: most / RATE, furthest };
}

test("two clocks stay together for twenty minutes, and nobody hears it steer", () => {
  for (const apart of [0, 200, -200, 1000, -1000]) {
    for (const refreshes of [60, 144]) {
      const { least, most, furthest } = twentyMinutes({ apart, refreshes });
      const run = `${apart} parts per million, ${refreshes} refreshes a second`;
      expect(least, run).toBeGreaterThan(0);
      expect(most, run).toBeLessThan(0.1);
      // From one piano key to the next is 6%.
      expect(furthest, run).toBeLessThanOrEqual(0.005);
    }
  }
});

test("without steering they drift apart", () => {
  expect(twentyMinutes({ apart: 200, refreshes: 60, steer: false }).least).toBeLessThan(-0.1);
});

test("asks for more when little is waiting and fewer when there is a lot, but never by much", () => {
  const settled = (waiting: number) => {
    const clock = new SoundClock();
    let share = 1;
    for (let i = 0; i < 600; i++) share = clock.share(waiting, 1 / 60);
    return share;
  };
  expect(settled(TARGET)).toBeCloseTo(1, 6);
  expect(settled(TARGET * 0.98)).toBeGreaterThan(1);
  expect(settled(TARGET * 1.02)).toBeLessThan(1);
  expect(settled(0)).toBe(1.005);
  expect(settled(10)).toBe(0.995);
});

test("one late refresh hardly matters, and starting again forgets it", () => {
  const clock = new SoundClock();
  clock.share(TARGET, 1 / 60);
  expect(Math.abs(clock.share(0, 1 / 60) - 1)).toBeLessThan(0.002);
  clock.restart();
  expect(clock.share(TARGET, 1 / 60)).toBe(1);
});
