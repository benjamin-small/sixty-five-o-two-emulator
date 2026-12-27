import { expect, test } from "vitest";
import { describeSpeed, positionOf, SLIDER_MAX, speedAt } from "../src/lib/speed";

const REAL_TIME = 985_248;

test("the slider goes from one cycle a second to real time", () => {
  expect(speedAt(0, REAL_TIME)).toBe(1);
  expect(speedAt(SLIDER_MAX, REAL_TIME)).toBe(REAL_TIME);
});

test("it never goes backwards, and gives round numbers", () => {
  let last = 0;
  for (let position = 0; position <= SLIDER_MAX; position++) {
    const speed = speedAt(position, REAL_TIME);
    expect(speed).toBeGreaterThanOrEqual(last);
    if (position < SLIDER_MAX) expect(String(speed)).toMatch(/^\d{1,2}0*$/);
    last = speed;
  }
});

test("speeds read as words", () => {
  expect(describeSpeed(1, REAL_TIME)).toBe("1 cycle a second");
  expect(describeSpeed(2000, REAL_TIME)).toBe("2,000 cycles a second");
  expect(describeSpeed(REAL_TIME, REAL_TIME)).toBe("Real time");
});

test("finds the slider position for a speed, so the slider can be put back", () => {
  for (let position = 0; position <= SLIDER_MAX; position++) {
    const speed = speedAt(position, REAL_TIME);
    expect(speedAt(positionOf(speed, REAL_TIME), REAL_TIME)).toBe(speed);
  }
});
