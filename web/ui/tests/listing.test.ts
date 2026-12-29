import { C64, programs } from "emu6502-wasm";
import { beforeEach, expect, test } from "vitest";
import { character, layOut, type Layout } from "../src/lib/listing";
import { Machine } from "../src/lib/machine.svelte";
import { Names } from "../src/lib/names";

let c64: C64;
let names: Names;
// main:  LDX #$00 / loop: STX $02 / LDA $1234 / INX / JMP loop, at $C000,
// then text: ten bytes, and more: one byte.
const code = [0xa2, 0x00, 0x86, 0x02, 0xad, 0x34, 0x12, 0xe8, 0x4c, 0x02, 0xc0];
const data = [0x48, 0x49, 0x21, 0x08, 0x09, 0x00, 0xff, 0x30, 0x31, 0x32, 0x33];
const prg = new Uint8Array([0x00, 0xc0, ...code, ...data]);

beforeEach(() => {
  c64 = new C64({ kernal: null, basic: null, characters: null });
  c64.loadProgram(prg);
  names = new Names(
    [
      { address: 0x02, name: "lives" },
      { address: 0xc000, name: "main" },
      { address: 0xc002, name: "loop" },
      { address: 0xc00b, name: "text" },
      { address: 0xc015, name: "more" },
    ],
    prg,
  );
});

const rowsFrom = (layout: Layout, address: number, count: number) =>
  Array.from({ length: count }, (_, row) => layout.read(c64, layout.rowOf(address) + row));

test("reads instructions where there is code, with names", () => {
  const rows = rowsFrom(layOut(c64, names), 0xc000, 5);
  expect(rows.map(({ address, label, text, target }) => [address, label, text, target])).toEqual([
    [0xc000, "main", "LDX #$00", null],
    [0xc002, "loop", "STX lives", 0x02],
    [0xc004, "", "LDA $1234", 0x1234],
    [0xc007, "", "INX", null],
    [0xc008, "", "JMP loop", 0xc002],
  ]);
  expect(rows.every(({ isCode }) => isCode)).toBe(true);
});

test("a number that is not an address keeps its digits", () => {
  c64.poke(0xc001, 0x02); // LDX #$02, though $02 has a name
  expect(rowsFrom(layOut(c64, names), 0xc000, 1)[0].text).toBe("LDX #$02");
});

test("reads the rest as bytes and characters, with a new row for each name", () => {
  const rows = rowsFrom(layOut(c64, names), 0xc00b, 4);
  expect(rows.map(({ address, label, bytes, text }) => [address, label, bytes.length, text])).toEqual([
    [0xc00b, "text", 8, "HI!HI··0"],
    [0xc013, "", 2, "12"],
    [0xc015, "more", 8, "3·······"],
    [0xc01d, "", 8, "········"],
  ]);
  const layout = layOut(c64, names);
  expect(layout.starts[layout.rowOf(0xc1ff) + 1]).toBe(0xc200);
  expect(rows.some(({ isCode }) => isCode)).toBe(false);
});

test("has every byte of memory once, and ends with the last", () => {
  const machine = new Machine();
  for (const program of programs()) {
    machine.start(program);
    const layout = layOut(machine.computer, machine.names);
    let next = 0;
    for (let row = 0; row < layout.rows; row++) {
      const { address, bytes, isCode } = layout.read(machine.computer, row);
      expect(address).toBe(next);
      // One instruction can start inside another.
      next = isCode ? (layout.starts[row + 1] ?? 0x10000) : address + bytes.length;
    }
    expect(next).toBe(0x10000);
    expect(layout.rowOf(0xffff)).toBe(layout.rows - 1);
    expect(layout.rowOf(0)).toBe(0);
  }
});

test("shows a game's routines as code and its pictures as data", () => {
  const machine = new Machine();
  for (const program of programs()) {
    machine.start(program);
    const layout = layOut(machine.computer, machine.names);
    for (const { address, name, code } of machine.names.labels().filter(({ address }) => machine.names.inProgram(address))) {
      const row = layout.read(machine.computer, layout.rowOf(address));
      expect([row.label, row.isCode], name).toEqual([machine.names.at(address), code]);
    }
  }
});

test("finds the row that an address is on, wherever in it", () => {
  const layout = layOut(c64, names);
  expect(layout.starts[layout.rowOf(0xc006)]).toBe(0xc004);
  expect(layout.starts[layout.rowOf(0xc00d)]).toBe(0xc00b);
});

test("is the same one until something moves", () => {
  const first = layOut(c64, names);
  c64.poke(0xd020, 5);
  c64.poke(0xc001, 9);
  expect(layOut(c64, names, first)).toBe(first);
  c64.poke(0xc007, 0xa9);
  expect(layOut(c64, names, first)).not.toBe(first);
  expect(layOut(c64, new Names([], prg), first)).not.toBe(first);
});

test("shows both of the C64's ways to number letters", () => {
  expect([0x01, 0x1a, 0x41, 0x5a, 0x20, 0x39].map(character).join("")).toBe("AZAZ 9");
  expect([0x00, 0x1b, 0x7f, 0x80, 0xff].map(character).join("")).toBe("·····");
});
