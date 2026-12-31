import { beforeAll, beforeEach, describe, expect, test } from "vitest";
import { FLAG_LETTERS } from "../src/lib/ahead";
import { explain, type Subject } from "../src/lib/explain";
import { type Library, loadLibrary } from "../src/lib/library.svelte";
import { Machine } from "../src/lib/machine.svelte";
import { placeBy } from "../src/lib/place";
import { bundled } from "./bundled";

let library: Library;

test("explains nothing until the entries have arrived", async () => {
  const machine = new Machine(() => 0);
  machine.start(bundled("turnip-patrol"));
  expect(explain(machine, { kind: "entry", id: "flag/z" })).toBeNull();
  library = await loadLibrary();
  expect(explain(machine, { kind: "entry", id: "flag/z" })?.name).toBe("Z");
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

  test("every flag, register, instruction and way to name something is explained", () => {
    start("turnip-patrol");
    machine.pause();
    for (const [letter] of FLAG_LETTERS) expect(says({ kind: "entry", id: `flag/${letter.toLowerCase()}` })).toHaveLength(1);
    for (const name of ["a", "x", "y", "sp", "pc"]) expect(says({ kind: "entry", id: `register/${name}` })).toHaveLength(1);
    const AT = 0xc000;
    for (let opcode = 0; opcode < 256; opcode++) {
      [opcode, 0x12, 0x34].forEach((byte, index) => machine.setByte(AT + index, byte));
      const { text } = machine.computer.disassemble(AT, 1)[0];
      const about = explain(machine, { kind: "instruction", at: AT })!;
      expect(about.name, text).toBe(text.replace("*", "").slice(0, 3));
      expect(about.measured, text).toMatch(/^\d bytes?\. \d cycles.*\.$|^It never ends\.$/);
      expect(explain(machine, { kind: "operand", at: AT })?.entry.id, text).toMatch(/^mode\//);
    }
  });

  test("every link on a card leads to another", () => {
    start("turnip-patrol");
    for (const { id, see } of library.entries) {
      const links = explain(machine, { kind: "entry", id })!.links;
      expect(links, id).toHaveLength(see.length);
      for (const { subject } of links) expect(explain(machine, subject), id).not.toBeNull();
    }
  });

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
    // What is there now isn't what the entry is about.
    const screen = explain(machine, { kind: "entry", id: "c64/d011" })!;
    expect([screen.value, screen.now!.says]).toEqual([null, ["The program has switched the chips off here, so D011 is something else"]]);
  });

  test("an instruction that isn't one in the code says what each way to write it takes", () => {
    start("turnip-patrol");
    const beq = explain(machine, { kind: "entry", id: "beq" })!;
    expect([beq.measured, beq.ways]).toEqual(["2 bytes. 2 cycles, 3 if it jumps, 4 if that is into another page. Changes no flags.", []]);
    const lda = explain(machine, { kind: "entry", id: "lda" })!;
    expect(lda.ways).toHaveLength(8);
    expect(lda.ways[4]).toEqual({ example: "LDA $1234,X", cost: "3 bytes. 4 cycles, or 5 into the next page." });
    expect(lda.measured).toBe("Can change N and Z.");
    expect(explain(machine, { kind: "entry", id: "jam" })!.measured).toBe("It never ends.");
    expect(explain(machine, { kind: "entry", id: "flag/z" })!.measured).toBe("");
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
    // A card that stays can be about a chip that only the last cartridge had.
    expect(says({ kind: "bank", chip: "PictureRom", number: 3 })).toBeNull();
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
