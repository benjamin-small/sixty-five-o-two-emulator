import { programs } from "emu6502-wasm";
import { beforeEach, expect, test } from "vitest";
import { layOut } from "../src/lib/listing";
import { Machine } from "../src/lib/machine.svelte";
import { describeStretches, HOLDS, PART, PARTS, stretches, whatIsWhere } from "../src/lib/strip";

let machine: Machine;
beforeEach(() => {
  machine = new Machine();
});

function start(id: string) {
  machine.start(programs().find((it) => it.id === id)!);
  machine.computer.run(2_000_000);
}

function parts() {
  return whatIsWhere(machine, layOut(machine.computer, machine.names));
}

const at = (address: number) => HOLDS[parts()[Math.floor(address / PART)]];

test("says what each part of a C64's memory holds", () => {
  start("turnip-patrol");
  expect([at(0x1174), at(0x0100), at(0x0400), at(0xd020), at(0xdc00), at(0x9000)]).toEqual([
    "code", "stack", "screen", "chips", "chips", "nothing",
  ]);
  expect(at(machine.names.find("raider_spot")!)).toBe("variables");
});

test("says what each part of an NES's memory holds", () => {
  start("night-train");
  expect([at(0xe0a4), at(0x0100), at(0x2000), at(0x4015)]).toEqual(["code", "stack", "chips", "chips"]);
  expect(at(machine.names.find("frame")!)).toBe("variables");
});

test("memory that has been written shows as used", () => {
  start("turnip-patrol");
  expect(at(0x9000)).toBe("nothing");
  machine.computer.poke(0x9000, 1);
  expect(at(0x9000)).toBe("used");
});

test("stretches cover all of memory once", () => {
  for (const { id } of programs()) {
    start(id);
    const list = stretches(parts());
    expect(parts()).toHaveLength(PARTS);
    let next = 0;
    for (const { start, end } of list) {
      expect(start).toBe(next);
      next = end + 1;
    }
    expect(next).toBe(0x10000);
    expect(list.every(({ holds }, index) => holds !== list[index + 1]?.holds)).toBe(true);
  }
});

test("the same is said in words", () => {
  expect(describeStretches([
    { holds: "stack", start: 0x100, end: 0x1ff },
    { holds: "nothing", start: 0x200, end: 0x7ff },
    { holds: "code", start: 0x800, end: 0xfff },
  ])).toBe("Code: 2 KB from 0800. Stack: 256 bytes from 0100.");
});
