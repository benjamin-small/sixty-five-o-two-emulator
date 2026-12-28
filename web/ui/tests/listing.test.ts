import { Machine } from "../src/lib/machine.svelte";
import { C64, programs } from "emu6502-wasm";
import { beforeEach, expect, test } from "vitest";
import { listing } from "../src/lib/listing";
import { Names } from "../src/lib/names";

let c64: C64;
let names: Names;
// main:  LDX #$00 / loop: STX $02 / LDA $1234 / INX / JMP loop, at $C000
const code = [0xa2, 0x00, 0x86, 0x02, 0xad, 0x34, 0x12, 0xe8, 0x4c, 0x02, 0xc0];

beforeEach(() => {
  c64 = new C64({ kernal: null, basic: null, characters: null });
  c64.writeRam(0xc000, new Uint8Array(code));
  names = new Names(
    [{ address: 0x02, name: "lives" }, { address: 0xc000, name: "main" }, { address: 0xc002, name: "loop" }],
    new Uint8Array([0x00, 0xc0, ...code]),
  );
});

test("lists whole instructions around one, with names", () => {
  const lines = listing(c64, names, 0xc004, 5, null);
  expect(lines.map(({ address, label, text }) => [address, label, text])).toEqual([
    [0xc000, "main", "LDX #$00"],
    [0xc002, "loop", "STX lives"],
    [0xc004, "", "LDA $1234"],
    [0xc007, "", "INX"],
    [0xc008, "", "JMP loop"],
  ]);
});

test("a number that is not an address keeps its digits", () => {
  c64.poke(0xc001, 0x02); // LDX #$02, though $02 has a name
  expect(listing(c64, names, 0xc000, 1, null)[0].text).toBe("LDX #$02");
});

test("without names, still lines up with the current instruction", () => {
  const bare = new Names([], new Uint8Array(2));
  for (const at of [0xc002, 0xc004, 0xc007, 0xc008]) {
    const lines = listing(c64, bare, at, 7, null);
    expect(lines.map(({ address }) => address), at.toString(16)).toContain(at);
    expect(lines).toHaveLength(7);
  }
});

test("stays still while the current instruction is on it", () => {
  const first = listing(c64, names, 0xc002, 5, null);
  const next = listing(c64, names, 0xc007, 5, first[0].address);
  expect(next[0].address).toBe(first[0].address);
  const far = listing(c64, names, 0xc800, 5, first[0].address);
  expect(far.map(({ address }) => address)).toContain(0xc800);
});

test("copes at both ends of memory", () => {
  for (const at of [0, 1, 0xffff]) {
    expect(listing(c64, names, at, 6, null).map(({ address }) => address)).toContain(at);
  }
});

test("reads a long routine right, wherever in it the processor is", () => {
  const [game] = programs();
  c64.loadProgram(game.prg);
  const start = game.labels.find(({ name }) => name === "copy_behind")!.address;
  const end = game.labels.find(({ name }) => name === "copy_character")!.address;
  const real = c64.disassemble(start, end - start).map(({ address }) => address).filter((address) => address < end);
  const named = new Names(game.labels, game.prg);
  const unnamed = new Names([], game.prg);
  for (const at of real) {
    const shown = listing(c64, named, at, 13, null).map(({ address }) => address);
    const inside = shown.filter((address) => address >= start && address < end);
    expect(inside.filter((address) => !real.includes(address)), at.toString(16)).toEqual([]);
    expect(shown.indexOf(at)).toBeGreaterThanOrEqual(5);
  }
  // Without names it can only guess, but nonsense should be rare.
  const wrong = real.slice(10).filter((at) =>
    listing(c64, unnamed, at, 13, null).some(({ address }) => address >= start && address < end && !real.includes(address)),
  );
  expect(wrong.length / real.length).toBeLessThan(0.05);
});

test("whatever the height, no line before a routine starts partway through another", () => {
  const machine = new Machine();
  for (const program of programs().slice(0, 2)) {
    machine.start(program);
    const { c64, names } = machine;
    const code = program.labels.filter(({ address }) => names.inProgram(address));
    for (const [index, { address, name }] of code.entries()) {
      if (index === 0) continue;
      const before = code[index - 1].address;
      for (let rows = 7; rows < 40; rows++) {
        const lines = listing(c64, names, address, rows, null).map((line) => line.address);
        // Once it is past a name, it has to have met it.
        if (lines[0] <= before) expect(lines, `${name}, ${rows} rows`).toContain(before);
        else if (address - before < 60) {
          const right = c64.disassemble(before, 60).map((line) => line.address);
          if (right.includes(address)) expect(right, `${name}, ${rows} rows`).toContain(lines[0]);
        }
      }
    }
  }
});
