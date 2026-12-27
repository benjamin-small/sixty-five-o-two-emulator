import { expect, test } from "vitest";
import { Clock } from "../src/lib/clock";

const REAL_TIME = 985_248;

/** Total cycles after refreshing `hz` times a second for some seconds. */
function runAt(hz: number, seconds: number, speed = REAL_TIME) {
  const clock = new Clock();
  let total = clock.advance(0, speed);
  for (let i = 1; i <= hz * seconds; i++) total += clock.advance((i * 1000) / hz, speed);
  return total;
}

test("keeps real speed at any refresh rate", () => {
  for (const hz of [30, 60, 75, 144, 240]) {
    expect(Math.abs(runAt(hz, 10) - REAL_TIME * 10)).toBeLessThanOrEqual(1);
  }
});

test("keeps very slow speeds too, carrying the fractions", () => {
  expect(runAt(60, 10.5, 1)).toBe(10);
  expect(runAt(144, 4, 7)).toBeGreaterThanOrEqual(27);
});

test("makes up for a short hiccup but not for a long absence", () => {
  const clock = new Clock();
  clock.advance(0, 1000);
  expect(clock.advance(400, 1000)).toBe(400);
  expect(clock.advance(60_400, 1000)).toBe(0);
  expect(clock.advance(60_500, 1000)).toBe(100);
});

test("restarting forgets the time that passed", () => {
  const clock = new Clock();
  clock.advance(0, 1000);
  clock.restart();
  expect(clock.advance(300, 1000)).toBe(0);
  expect(clock.advance(310, 1000)).toBe(10);
});

test("a changed speed applies from then on", () => {
  const clock = new Clock();
  clock.advance(0, 1000);
  expect(clock.advance(100, 1000)).toBe(100);
  expect(clock.advance(200, 10)).toBe(1);
});
