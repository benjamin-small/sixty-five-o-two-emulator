import { expect, test } from "vitest";
import { readAddress, writeAddress } from "../src/lib/address";

test("reads the view and program from an address", () => {
  expect(readAddress("#view=inside&program=pellet-eater")).toEqual({ view: "inside", program: "pellet-eater" });
  expect(readAddress("#program=pellet-eater")).toEqual({ view: "play", program: "pellet-eater" });
});

test("anything unknown means the usual page", () => {
  for (const hash of ["", "#", "#view=sideways", "#nonsense", "#view=constructor", "#%E0%A4%A"]) {
    expect(readAddress(hash), hash).toEqual({ view: "play", program: null });
  }
});

test("writes an address that reads back the same", () => {
  const place = { view: "split", program: "pellet-eater" } as const;
  expect(writeAddress(place)).toBe("#view=split&program=pellet-eater");
  expect(readAddress(writeAddress(place))).toEqual(place);
  expect(writeAddress({ view: "inside", program: null })).toBe("#view=inside");
});
