import { existsSync, readFileSync } from "node:fs";
import { C64, type FlagsState, Nes } from "emu6502-wasm";
import { beforeEach, describe, expect, test } from "vitest";
import { FLAG_LETTERS } from "../src/lib/ahead";
import { explain, type Subject } from "../src/lib/explain";
import { ENTRIES, entryOf, spans } from "../src/lib/facts";
import { Machine } from "../src/lib/machine.svelte";
import { describeMeasured, measure } from "../src/lib/measure";
import { placeBy } from "../src/lib/place";
import { bundled } from "./bundled";

const HERE = 0x0300;
const flagOf = (letter: string) => FLAG_LETTERS.find(([it]) => it === letter.toUpperCase())?.[1] as keyof FlagsState | undefined;

const empty = () => new C64({ kernal: null, basic: null, characters: null });

/** The bytes of a line of assembly: those that the disassembler turns back into it. */
function assemble(c64: C64, text: string): number[] {
  const [, digits = "0"] = /\$([0-9A-F]+)/.exec(text) ?? [];
  const operand = parseInt(digits, 16);
  const nearby = (operand - HERE - 2) & 0xff;
  for (let opcode = 0; opcode < 256; opcode++) {
    for (const low of [operand & 0xff, nearby]) {
      [opcode, low, operand >> 8].forEach((byte, index) => c64.poke(HERE + index, byte));
      const [line] = c64.disassemble(HERE, 1);
      if (line.text === text) return [...line.bytes];
    }
  }
  throw new Error(`No instruction reads ${text}`);
}

function put(c64: C64, setting: string) {
  const [name, digits] = setting.split(" = ");
  const value = parseInt(digits, 16);
  const flag = flagOf(name);
  if (/^[0-9A-F]{4}$/.test(name)) c64.poke(parseInt(name, 16), value);
  else c64.change({ cpu: flag ? { flags: { [flag]: value === 1 } } : { [name]: value } });
}

function read(c64: C64, name: string): number {
  const flag = flagOf(name);
  if (/^[0-9A-F]{4}$/.test(name)) return c64.peek(parseInt(name, 16));
  return flag ? Number(c64.cpu.flags[flag]) : (c64.cpu[name as "a"] as number);
}

/** Whether the video chip still draws characters. */
function showsText(c64: C64): boolean {
  for (let frame = 0; frame < 3; frame++) c64.runFrame();
  return c64.vic.last_text_frame !== null && c64.vic.last_text_frame >= c64.vic.frame - 1;
}

/** A C64 that has started, with a program that waits. */
function started(): C64 {
  const c64 = new C64(undefined);
  c64.run(3 * c64.cyclesPerSecond);
  return c64;
}

describe("What the entries say", () => {
  test.each(ENTRIES.flatMap(({ id, checks }) => checks.map((check) => [id, check])))("%s: %s", (_, check) => {
    const [, before = "", code, after] = /^(?:with (.*?): )?(.*) gives (.*)$/.exec(check)!;
    if (after === "c64 screen = off") {
      const c64 = started();
      expect(showsText(c64)).toBe(true);
      c64.busWrite(parseInt(/\$(\w+)/.exec(code)![1], 16), parseInt(before.split(" = ")[1], 16));
      expect(showsText(c64)).toBe(false);
      return;
    }
    const c64 = empty();
    const bytes = assemble(c64, code);
    // Not in the way of what the check is about
    for (let index = 0; index < 3; index++) c64.poke(HERE + index, bytes[index] ?? 0xea);
    c64.jumpTo(HERE);
    c64.change({ cpu: { flags: { negative: false, zero: false, carry: false, overflow: false, decimal: false } } });
    for (const setting of before.split(", ").filter(Boolean)) put(c64, setting);
    c64.stepInstruction();
    for (const result of after.split(", ")) {
      const [name, digits] = result.split(" = ");
      expect(read(c64, name), name).toBe(parseInt(digits, 16));
    }
  });

  test.each(ENTRIES.flatMap(({ quicker }) => quicker))("%s is quicker than %s", (quick, slow) => {
    const cyclesOf = (text: string) => {
      const c64 = empty();
      const bytes = assemble(c64, text);
      bytes.forEach((byte, index) => c64.poke(HERE + index, byte));
      c64.jumpTo(HERE);
      c64.change({ cpu: { x: 1 } });
      return c64.lookAhead().cycles.filter(({ stalled }) => !stalled).length;
    };
    expect(cyclesOf(slow) - cyclesOf(quick)).toBe(1);
  });

  test("every link leads somewhere, to a guide too", () => {
    for (const { see, guide } of ENTRIES) {
      for (const id of see) expect(entryOf(id), id).not.toBeNull();
      if (!guide) continue;
      const [file, place] = guide.split("#");
      expect(existsSync(`../../docs/${file}`), guide).toBe(true);
      const headings = [...readFileSync(`../../docs/${file}`, "utf8").matchAll(/^#+ (.*)$/gm)].map(([, heading]) =>
        heading.toLowerCase().replace(/[^\w\s-]/g, "").trim().replace(/\s/g, "-"));
      expect(headings, guide).toContain(place);
    }
  });

  test("the first words are short, and nothing is left of the marks in the text", () => {
    expect(ENTRIES).toHaveLength(15);
    for (const { id, short, more } of ENTRIES) {
      expect(short.length, id).toBeLessThan(130);
      expect(more.length, id).toBeGreaterThan(0);
      for (const text of [short, ...more]) expect(spans(text).map((it) => it.text).join(""), id).not.toMatch(/[`*]/);
    }
  });

  test("the bits of D011 do what they say", () => {
    const { bits } = entryOf("c64/d011")!;
    expect(bits.flatMap(({ high, low }) => Array.from({ length: high - low + 1 }, (_, index) => high - index))).toEqual([7, 6, 5, 4, 3, 2, 1, 0]);
    const c64 = started();
    expect(c64.peek(0xd011) & 0x7f).toBe(0x1b);
    // A black border, to tell it from what is inside.
    c64.busWrite(0xd020, 0);
    /** The first and last line that isn't the border's color down the middle of the picture. */
    const edges = (value: number) => {
      c64.busWrite(0xd011, value);
      for (let frame = 0; frame < 3; frame++) c64.runFrame();
      const { picture } = c64.vic;
      const column = Array.from({ length: c64.height }, (_, line) => picture[line * c64.width + 330]);
      return [column.findIndex((it) => it !== column[0]), column.findLastIndex((it) => it !== column[0])];
    };
    const [top, bottom] = edges(0x1b);
    expect(bottom - top + 1).toBe(25 * 8);
    expect(edges(0x13)).toEqual([top + 4, bottom - 4]);
    // The ninth bit of the line it is drawing.
    c64.busWrite(0xd011, 0x1b);
    while (c64.vic.line !== 300) c64.tick();
    expect(c64.peek(0xd011)).toBe(0x9b);
    // Scrolling by one line, with a white block in the middle of the column as the witness.
    const cell = 12 * 40 + 37;
    c64.poke(0x0400 + cell, 0xa0);
    c64.busWrite(0xd800 + cell, 1);
    const blockAt = (value: number) => {
      c64.busWrite(0xd011, value);
      for (let frame = 0; frame < 3; frame++) c64.runFrame();
      const { picture } = c64.vic;
      return Array.from({ length: c64.height }, (_, line) => picture[line * c64.width + 330]).indexOf(1);
    };
    expect(blockAt(0x1b)).toBe(top + 12 * 8);
    expect(blockAt(0x1c)).toBe(top + 12 * 8 + 1);
  });

  test("there is memory behind the KERNAL, and FFD2 prints", () => {
    const c64 = started();
    const rom = c64.peek(0xe000);
    c64.busWrite(0xe000, rom ^ 0xff);
    expect(c64.peek(0xe000)).toBe(rom);
    expect(c64.ram[0xe000]).toBe(rom ^ 0xff);
    // LDA #'!', JSR $FFD2, JMP to itself
    [0xa9, 0x21, 0x20, 0xd2, 0xff, 0x4c, 0x05, 0xc0].forEach((byte, index) => c64.poke(0xc000 + index, byte));
    const before = c64.text().join("").split("!").length;
    c64.jumpTo(0xc000);
    c64.run(20_000);
    expect(c64.text().join("").split("!").length).toBe(before + 1);
    c64.busWrite(1, 0x35);
    expect(c64.peek(0xe000)).toBe(rom ^ 0xff);
  });

  test("an MMC1 switches on the fifth bit", () => {
    const nes = new Nes(bundled("deep-roots").file);
    nes.run(100_000);
    const bank = () => nes.bankAt(0x8000);
    const before = bank();
    // The top bit has it forget what it heard, so the next five are an order: bank 5, lowest bit first.
    nes.busWrite(0x8000, 1);
    nes.tick();
    nes.tick();
    nes.busWrite(0x8000, 0x80);
    [1, 0, 1, 0, 0].forEach((bit, index) => {
      nes.jumpTo(0xc000);
      nes.tick();
      nes.tick();
      expect(bank(), `before bit ${index + 1}`).toBe(before);
      nes.busWrite(0xe000, bit);
    });
    expect(before).not.toBe(5);
    expect(bank()).toBe(5);
  });
});

describe("What is worked out", () => {
  test("bytes, cycles and flags come from running it", () => {
    const words = (opcode: number) => describeMeasured(measure(opcode));
    expect(words(0xa9)).toBe("2 bytes. 2 cycles. Can change N and Z.");
    expect(words(0xbd)).toBe("3 bytes. 4 cycles, or 5 into the next page. Can change N and Z.");
    expect(words(0x9d)).toBe("3 bytes. 5 cycles. Changes no flags.");
    expect(words(0xb1)).toBe("2 bytes. 5 cycles, or 6 into the next page. Can change N and Z.");
    expect(words(0xf0)).toBe("2 bytes. 2 cycles, 3 if it jumps, 4 if that is into another page. Changes no flags.");
    expect(words(0x20)).toBe("3 bytes. 6 cycles. Changes no flags.");
    expect(words(0x69)).toBe("2 bytes. 2 cycles. Can change N, V, Z and C.");
    expect(words(0x28)).toBe("1 byte. 4 cycles. Can change N, V, D, I, Z and C.");
    expect(words(0x24)).toBe("2 bytes. 3 cycles. Can change N, V and Z.");
    expect(words(0x02)).toBe("Locks up the processor");
  });

  test("it can measure every opcode", () => {
    for (let opcode = 0; opcode < 256; opcode++) {
      const measured = measure(opcode);
      if (measured) expect(measured.cycles[0], opcode.toString(16)).toBeGreaterThan(1);
    }
  });
});

describe("On a running machine", () => {
  let machine: Machine;
  let now = 0;
  beforeEach(() => {
    now = 0;
    machine = new Machine(() => 0);
  });
  function start(game: "turnip-patrol" | "deep-roots", seconds = 2) {
    machine.start(bundled(game));
    machine.refresh(now);
    for (let i = 0; i < seconds * 60; i++) machine.refresh((now += 1000 / 60));
  }
  const says = (subject: Subject) => explain(machine, subject)?.now?.says ?? null;

  test("an instruction says what it would do, and nothing changes", () => {
    start("turnip-patrol");
    machine.pause();
    const { names, computer } = machine;
    const store = names.find("set_spot")!;
    const before = computer.cpu;
    const about = explain(machine, { kind: "instruction", at: store })!;
    expect(about.name).toBe("STA");
    expect(about.now!.title).toMatch(/^STA patch,Y, if it ran now$/);
    expect(about.now!.says.some((it) => it.startsWith("Writes "))).toBe(true);
    expect(computer.cpu).toEqual(before);
    // What is next is told by the same words as under the code.
    expect(explain(machine, { kind: "instruction", at: machine.look.at })!.now!.title).toMatch(/, (next|running now)$/);
  });

  test("at full speed there are no values to read", () => {
    start("turnip-patrol");
    expect(says({ kind: "entry", id: "flag/z" })).toBeNull();
    machine.pause();
    expect(says({ kind: "entry", id: "flag/z" })![0]).toMatch(/^Z is [01], so B(EQ|NE) would jump$/);
  });

  test("a byte is explained by where it is", () => {
    start("turnip-patrol");
    machine.pause();
    const name = (at: number) => explain(machine, { kind: "byte", at })?.name;
    expect([0x0049, 0x01f8, 0xd011, 0xd051, 0xe123, 0x0801].map(name)).toEqual([
      "The zero page", "The stack", "Screen control", "Screen control", "The KERNAL ROM", undefined,
    ]);
    machine.setByte(0x01, 0x34);
    expect(name(0xd011)).toBeUndefined();
  });

  test("an NES has no D011, and its banks say where they are", () => {
    start("deep-roots");
    machine.pause();
    expect(explain(machine, { kind: "byte", at: 0x2011 })).toBeNull();
    expect(explain(machine, { kind: "byte", at: 0xd011 })).toBeNull();
    const chip = "ProgramRom" as const;
    expect(says({ kind: "bank", chip, start: 0xc000 })).toEqual(["The processor sees bank 7 of 0 to 7 at C000, which always stays"]);
    const hidden = [0, 1, 2, 3, 4, 5, 6].find((bank) => bank !== machine.nes!.bankAt(0x8000))!;
    expect(says({ kind: "bank", chip, number: hidden })).toEqual([`Bank ${hidden} of 0 to 7 isn't in view`]);
    expect(says({ kind: "entry", id: "board/mmc1" })![0]).toMatch(/^Has heard \d of the 5 bits it needs$/);
  });
});

describe("Where a card goes", () => {
  const card = { width: 300, height: 200 };
  const window = { width: 1000, height: 700 };
  const covers = (clear: { left: number; top: number; width: number; height: number }, at: { left: number; top: number }) =>
    at.left < clear.left + clear.width && clear.left < at.left + card.width && at.top < clear.top + clear.height && clear.top < at.top + card.height;

  test("it never covers what it is about, or leaves the window", () => {
    for (let left = 0; left < 980; left += 35) for (let top = 0; top < 690; top += 23) for (const beside of [true, false]) {
      const clear = { left, top, width: 20, height: 18 };
      const at = placeBy(clear, card, window, beside);
      expect(covers(clear, at), `${left} ${top}`).toBe(false);
      expect(at.left >= 8 && at.top >= 8 && at.left + card.width <= 992 && at.top + card.height <= 692).toBe(true);
    }
  });

  test("a line in a list gets it to the side, and a button below", () => {
    expect(placeBy({ left: 200, top: 300, width: 300, height: 20 }, card, window, true)).toEqual({ left: 506, top: 300 });
    expect(placeBy({ left: 650, top: 300, width: 300, height: 20 }, card, window, true)).toEqual({ left: 344, top: 300 });
    expect(placeBy({ left: 200, top: 300, width: 30, height: 20 }, card, window, false)).toEqual({ left: 200, top: 326 });
  });
});
