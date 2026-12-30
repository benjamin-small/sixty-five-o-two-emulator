import { C64, programs } from "emu6502-wasm";
import { beforeEach, expect, test } from "vitest";
import { arrowsFor, character, colored, describeItem, layOut, noteFor, type Layout } from "../src/lib/listing";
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

/** Rows from an address on, without those that are only names. */
function rowsFrom(layout: Layout, address: number, count: number) {
  const rows = Array.from({ length: count * 2 }, (_, row) => layout.read(c64, layout.rowOf(address) + row));
  return rows.filter(({ isName }) => !isName).slice(0, count);
}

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
      const { address, bytes, isCode, isName } = layout.read(machine.computer, row);
      expect(address).toBe(next);
      if (isName) continue;
      // One instruction can start inside another.
      next = isCode ? (layout.starts[row + 1] ?? 0x10000) : address + bytes.length;
    }
    expect(next).toBe(0x10000);
    expect(layout.rowOf(0xffff)).toBe(layout.rows - 1);
    expect(layout.starts[layout.rowOf(0)]).toBe(0);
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

test("a name has a row of its own, above what it is for", () => {
  const layout = layOut(c64, names);
  const row = layout.rowOf(0xc002);
  expect([layout.isName(row), layout.isName(row - 1), layout.isName(row - 2)]).toEqual([false, true, false]);
  expect(layout.read(c64, row - 1)).toMatchObject({ address: 0xc002, label: "loop", text: "", isName: true, target: null });
  expect(layout.read(c64, row)).toMatchObject({ address: 0xc002, label: "loop", text: "STX lives", isName: false });
  // Names don't count as lines.
  expect(layout.lines[row] - layout.lines[layout.rowOf(0xc000)]).toBe(1);
  expect(layout.lines[layout.rows - 1] + 1).toBeLessThan(layout.rows);
});

/** Each part that has a color, with which. */
const kinds = (text: string) => colored(text).filter(({ kind }) => kind).map(({ text, kind }) => `${kind} ${text}`);

test("each part of an instruction has a color, and nothing is lost", () => {
  expect(kinds("LDA #$27")).toEqual(["number #$27"]);
  expect(kinds("LDA raider_time,X")).toEqual(["variable raider_time"]);
  expect(kinds("JSR take_turnip")).toEqual(["flow JSR", "routine take_turnip"]);
  expect(kinds("JMP ($FFFC)")).toEqual(["flow JMP", "place $FFFC"]);
  expect(kinds("BNE $1181")).toEqual(["flow BNE", "place $1181"]);
  expect(kinds("RTS")).toEqual(["flow RTS"]);
  expect(kinds("BIT $D011")).toEqual(["place $D011"]);
  expect(kinds("LSR A")).toEqual([]);
  for (const text of ["LDA ($FB),Y", "LDA (from,X)", "STA $D020", "TXA", "ROL A", "LDA list+1,X"]) {
    expect(colored(text).map(({ text }) => text).join("")).toBe(text);
  }
});

test("every instruction of every program keeps its text when colored", () => {
  const machine = new Machine();
  for (const program of programs()) {
    machine.start(program);
    const layout = layOut(machine.computer, machine.names);
    for (let row = 0; row < layout.rows; row++) {
      const { text, isCode } = layout.read(machine.computer, row);
      if (isCode && colored(text).map(({ text }) => text).join("") !== text) expect(colored(text)).toEqual(text);
    }
  }
});

/** What is said beside each instruction of a program at C100. */
function notes(...bytes: number[]) {
  c64.loadProgram(new Uint8Array([0x00, 0xc1, ...bytes]));
  c64.jumpTo(0xc100);
  const layout = layOut(c64, names);
  const lines = c64.disassemble(0xc100, 8).filter(({ address }) => address < 0xc100 + bytes.length);
  return lines.map(({ address }) => noteFor(layout.read(c64, layout.rowOf(address)), layout.read(c64, layout.rowOf(address) - 1), c64, layout));
}

test("says what a number is in decimal, unless it reads the same", () => {
  expect(notes(0xa9, 0x28, 0xa9, 0x09, 0xa9, 0xff)).toEqual(["40", "", "255"]);
});

test("says what a variable holds now, but not one that is about to change or that X or Y picks", () => {
  c64.poke(0x02, 0x52);
  expect(notes(0xa5, 0x02, 0x85, 0x02, 0xb5, 0x02, 0xb1, 0x02, 0xe6, 0x02)).toEqual(["= $52", "", "", "", "= $52"]);
});

test("says what a branch goes by, in words only straight after a comparison", () => {
  // CMP #1 / BCC / BEQ, LDA #2 / BNE, CPX #3 / BCS, DEX / BMI
  expect(notes(0xc9, 1, 0x90, 0, 0xf0, 0, 0xa9, 2, 0xd0, 0)).toEqual(["", "if less, C = 0", "if Z = 1", "", "if Z = 0"]);
  expect(notes(0xe0, 3, 0xb0, 0, 0xca, 0x30, 0)).toEqual(["", "if not less, C = 1", "", "if N = 1"]);
  // BEQ C104 / CMP #1 / BCC: what jumps past the comparison didn't compare.
  expect(notes(0xf0, 2, 0xc9, 1, 0x90, 0)[2]).toBe("if C = 0");
  expect(notes(0xc9, 1, 0x90, 0xfe)[1]).toBe("if C = 0");
  // Something else may jump to a branch that has a name.
  names = new Names([{ address: 0xc102, name: "check" }], prg);
  expect(notes(0xc9, 1, 0x90, 0)[1]).toBe("if C = 0");
});

test("while paused at an instruction that uses X or Y, says which byte that is", () => {
  names = new Names([{ address: 0x49, name: "raider_spot" }], prg);
  const at = (...bytes: number[]) => {
    bytes.forEach((byte, index) => c64.poke(0xc100 + index, byte));
    c64.jumpTo(0xc100);
    return describeItem(c64, names);
  };
  c64.change({ cpu: { x: 2, y: 0xfe } });
  c64.poke(0x4b, 4);
  c64.poke(0x47, 9);
  expect(at(0xb4, 0x49)).toBe("raider_spot+2 = $04");
  // The zero page goes around.
  expect(at(0xb6, 0x49)).toBe("raider_spot+FE = $09");
  c64.poke(0x12fe, 7);
  expect(at(0xb9, 0x00, 0x12)).toBe("$1200+FE = $07");
  expect([at(0xa5, 0x49), at(0xa9, 0x49), at(0xb1, 0x49), at(0xe8)]).toEqual(["", "", "", ""]);
});

test("draws an arrow for each jump to a row in view, the shortest nearest the code", () => {
  // C100: BNE C106 / BEQ C104 / INX / DEX / JMP C100
  c64.loadProgram(new Uint8Array([0x00, 0xc1, 0xd0, 4, 0xf0, 0, 0xe8, 0xca, 0x4c, 0x00, 0xc1]));
  c64.jumpTo(0xc100);
  const layout = layOut(c64, new Names([], prg));
  const first = layout.rowOf(0xc100);
  const rows = Array.from({ length: 5 }, (_, row) => layout.read(c64, first + row));
  const drawn = (count: number) =>
    arrowsFor(rows.slice(0, count), first, layout).map(({ from, to, lane }) => [from - first, to - first, lane]);
  expect(drawn(5)).toEqual([[1, 2, 0], [0, 4, 1], [4, 0, 2]]);
  // Not to a row that isn't there.
  expect(drawn(4)).toEqual([[1, 2, 0]]);
});
