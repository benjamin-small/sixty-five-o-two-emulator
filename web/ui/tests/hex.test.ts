import { expect, test } from "vitest";
import { parseHex } from "../src/lib/hex";

test("reads a number the ways people write one", () => {
  for (const typed of ["1f", "1F", " 1f ", "$1f", "0x1f", "01f"]) expect(parseHex(typed, 4), typed).toBe(0x1f);
  expect(parseHex("10", 2)).toBe(16);
  expect(parseHex("0", 2)).toBe(0);
});

test("refuses what isn't one, or doesn't fit", () => {
  for (const typed of ["", " ", "XYZ", "1g", "-1", "$", "1 2", "1.5"]) expect(parseHex(typed, 2), typed).toBe(null);
  expect(parseHex("100", 2)).toBe(null);
  expect(parseHex("10000", 4)).toBe(null);
  expect(parseHex("ff", 2)).toBe(0xff);
});
