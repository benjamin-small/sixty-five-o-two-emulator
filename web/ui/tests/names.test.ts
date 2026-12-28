import { expect, test } from "vitest";
import { Names } from "../src/lib/names";

const regions = [
  { name: "Zero page", start: 2, end: 0xff },
  { name: "Program memory", start: 0x800, end: 0x9fff },
  { name: "KERNAL ROM", start: 0xe000, end: 0xffff },
];
// Loads at $0801 and is 16 bytes long.
const prg = new Uint8Array(18);
prg.set([0x01, 0x08]);
const names = new Names(
  [
    { address: 0x02, name: "lives" },
    { address: 0x0805, name: "main" },
    { address: 0x0809, name: "draw" },
  ],
  prg,
);

test("names the routine an address is in", () => {
  expect(names.whereIs(0x0805, regions)).toBe("main");
  expect(names.whereIs(0x0808, regions)).toBe("main");
  expect(names.whereIs(0x0810, regions)).toBe("draw");
});

test("falls back to the area of memory outside the program", () => {
  expect(names.whereIs(0x0803, regions)).toBe("Program memory");
  expect(names.whereIs(0x0811, regions)).toBe("Program memory");
  expect(names.whereIs(0x0010, regions)).toBe("Zero page");
  expect(names.whereIs(0xe5cd, regions)).toBe("KERNAL ROM");
  expect(names.whereIs(0xc000, regions)).toBe("");
});

test("knows names both ways", () => {
  expect(names.at(0x0805)).toBe("main");
  expect(names.at(0x0806)).toBe("");
  expect(names.at(0x02)).toBe("lives");
  expect(names.find("lives")).toBe(0x02);
  expect(names.find("LIVES")).toBe(0x02);
  expect(names.find("nobody")).toBe(null);
  expect(names.routineStart(0x0808)).toBe(0x0805);
  expect(names.routineStart(0xe5cd)).toBe(null);
});

test("goes by the size a variable was given", () => {
  const labels = [
    { address: 0x02, name: "lives", size: 1 },
    { address: 0x8a, name: "last", size: 2 },
    { address: 0x0805, name: "main", code: true },
  ];
  expect(new Names(labels, prg).variables().map(({ size }) => size)).toEqual([1, 2]);
});

test("lists variables with their sizes, but not what is in the program", () => {
  const labels = [
    { address: 0x02, name: "lives" },
    { address: 0x03, name: "score" },
    { address: 0x06, name: "last" },
    { address: 0x0805, name: "main" },
    { address: 0x6000, name: "map" },
    { address: 0x6080, name: "end" },
  ];
  expect(new Names(labels, prg).variables()).toEqual([
    { address: 0x02, name: "lives", size: 1 },
    { address: 0x03, name: "score", size: 3 },
    { address: 0x06, name: "last", size: 1 },
    { address: 0x6000, name: "map", size: 0x80 },
    { address: 0x6080, name: "end", size: 1 },
  ]);
});
