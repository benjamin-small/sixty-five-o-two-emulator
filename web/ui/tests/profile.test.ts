import { expect, test } from "vitest";
import { Profile } from "../src/lib/profile";

test("shares out the time, busiest first", () => {
  const profile = new Profile();
  profile.add("wait", 600);
  profile.add("draw", 300);
  profile.add("wait", 100);
  expect(profile.busiest(2)).toEqual([
    { name: "wait", share: 0.7 },
    { name: "draw", share: 0.3 },
  ]);
  expect(profile.busiest(1)).toHaveLength(1);
});

test("forgets old work, but not while nothing runs", () => {
  const profile = new Profile();
  profile.add("intro", 1000);
  profile.pass(985_248); // A second of the C64's time halves it
  profile.add("play", 1500);
  expect(profile.busiest(9).map(({ name }) => name)).toEqual(["play", "intro"]);
  expect(profile.busiest(9)[0].share).toBeCloseTo(0.75);
  for (let i = 0; i < 30; i++) profile.pass(985_248);
  profile.add("play", 1000);
  expect(profile.busiest(9)).toEqual([{ name: "play", share: 1 }]);
});

test("is empty before anything has run", () => {
  expect(new Profile().busiest(5)).toEqual([]);
});
