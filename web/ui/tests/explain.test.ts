import { beforeAll, beforeEach, describe, expect, test } from "vitest";
import { FLAG_LETTERS } from "../src/lib/ahead";
import { explain, lookUp, type Subject } from "../src/lib/explain";
import { hex4 } from "../src/lib/hex";
import { type Library, loadLibrary } from "../src/lib/library.svelte";
import { Machine } from "../src/lib/machine.svelte";
import { placeBy } from "../src/lib/place";
import { SHORTCUTS } from "../src/lib/shortcuts";
import { EXPLAINED, usuallyHolds } from "../src/lib/strip";
import { ABOUT, TABS } from "../src/lib/views";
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
    // The game has switched the ROMs off.
    expect([0x0001, 0x0049, 0x01f8, 0x0801, 0xd011, 0xd051, 0xd020, 0xe123].map(name)).toEqual([
      "What the processor sees", "The zero page", "The stack", "Program memory", "Screen control", "Screen control",
      "The border's color", "Free memory",
    ]);
    expect(says({ kind: "entry", id: "c64/processor-port" })).toEqual(["A000 leads to RAM, D000 to the video chip and E000 to RAM"]);
    expect(says({ kind: "entry", id: "c64/kernal-rom" })).toEqual(["The program has switched it off, so the processor sees memory here"]);
    machine.setByte(0x01, 0x37);
    expect(name(0xe123)).toBe("The KERNAL ROM");
    expect(says({ kind: "entry", id: "c64/kernal-rom" })).toEqual(["The processor sees it here"]);
    expect(says({ kind: "entry", id: "memory/vectors" })![0]).toMatch(/^An NMI goes to [0-9A-F]{4}, a reset to [0-9A-F]{4}, and an IRQ to [0-9A-F]{4}$/);
    machine.setByte(0x01, 0x34);
    expect(name(0xd011)).toBe("Free memory");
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
    expect(explain(machine, { kind: "byte", at: 0x2011 })!.entry.id).toBe("nes/2001");
    expect(explain(machine, { kind: "byte", at: 0xd011 })!.entry.id).toBe("nes/cartridge-program");
    expect(says({ kind: "entry", id: "c64/d011" })).toBeNull();
    const chip = "ProgramRom" as const;
    expect(says({ kind: "bank", chip, start: 0xc000 })).toEqual(["The processor sees bank 7 of 0 to 7 at C000, which always stays"]);
    const hidden = [0, 1, 2, 3, 4, 5, 6].find((bank) => bank !== machine.nes!.bankAt(0x8000))!;
    expect(says({ kind: "bank", chip, number: hidden })).toEqual([`Bank ${hidden} of 0 to 7 isn't in view`]);
    expect(says({ kind: "entry", id: "board/mmc1" })![0]).toMatch(/^Has heard \d of the 5 bits it needs$/);
    // A card that stays can be about a chip that only the last cartridge had.
    expect(says({ kind: "bank", chip: "PictureRom", number: 3 })).toBeNull();
  });
});

describe("Looking something up", () => {
  let machine: Machine;
  const ids = (text: string) => lookUp(machine, text).map(({ entry }) => entry.id);
  beforeEach(async () => {
    library = await loadLibrary();
    machine = new Machine(() => 0);
    machine.start(bundled("turnip-patrol"));
    machine.pause();
  });

  test("a name comes first, and then what mentions it", () => {
    expect(ids("carry")[0]).toBe("flag/c");
    expect(ids("carry")).toContain("adc");
    expect(ids("lda")[0]).toBe("lda");
    expect(ids("pointer")[0]).toBe("idea/pointer");
    expect(new Set(ids("pointer")).size).toBe(ids("pointer").length);
    expect([ids(" "), ids("zebra")]).toEqual([[], []]);
  });

  test("a name says what it stands for", () => {
    machine.start(bundled("turnip-patrol"));
    const { names } = machine;
    const about = (name: string) => explain(machine, { kind: "name", at: names.find(name)! })!;
    // Where something is stays true at any speed.
    expect([about("patch").entry.id, about("patch").now]).toEqual(["idea/variable", { title: "patch", says: ["It is 8 bytes from " + hex4(names.find("patch")!)] }]);
    machine.pause();
    machine.setByte(names.find("patch")!, 0x2c);
    expect(about("patch").now!.says[1]).toMatch(/^It holds 2C( [0-9A-F]{2}){7}$/);
    expect(about("level").now!.says).toEqual([`It is at ${hex4(names.find("level")!)}`, expect.stringMatching(/^It holds 0\d$/)]);
    expect(about("level").links[0].name).toBe("The zero page");
    const routine = about("take_turnip");
    expect([routine.entry.id, routine.now!.title]).toEqual(["idea/routine", "take_turnip"]);
    expect(routine.now!.says).toEqual([`It is ${names.routineAt(names.find("take_turnip")!)!.last + 1 - names.find("take_turnip")!} bytes from 13DA`]);
    // Without a name there, it is a byte like any other.
    expect(explain(machine, { kind: "name", at: 0x0400 })!.entry.id).toBe("c64/screen-memory");
  });

  test("code that someone named says where it is, in the program or not", () => {
    machine.start(bundled("turnip-patrol"));
    machine.pause();
    // Where the C64 starts, in its ROM, and a line inside a routine
    const inside = machine.names.find("move_raider")! + 2;
    machine.setNotes([
      { address: inside, name: "next_one", code: true, comment: "" },
      { address: 0xfce2, name: "switch_on", code: true, comment: "" },
    ]);
    const about = (at: number) => explain(machine, { kind: "name", at })!.now;
    expect(about(0xfce2)).toEqual({ title: "switch_on", says: ["It is at FCE2"] });
    expect(about(inside)).toEqual({ title: "next_one", says: [`It is at ${hex4(inside)}, in move_raider`] });
  });

  test("of two names for one address, it is the one that was asked about", () => {
    machine.start(bundled("turnip-patrol"));
    const at = machine.names.find("grow_turnip")!;
    expect(machine.names.find("plant_turnip")).toBe(at);
    const titles = ["grow_turnip", "plant_turnip", undefined, "gone"].map((name) => explain(machine, { kind: "name", at, name })!.now!.title);
    // Any other is as good as none.
    expect(titles).toEqual(["grow_turnip", "plant_turnip", machine.names.at(at), machine.names.at(at)]);
  });

  test("an instruction that ran is explained as it was, whatever is there now", () => {
    machine.start(bundled("turnip-patrol"));
    machine.pause();
    [0xa5, 0x09, 0xea].forEach((byte, index) => machine.computer.poke(0x6f00 + index, byte));
    const ran = { text: "LDA $09", bytes: [0xa5, 0x09] };
    const about = (kind: "instruction" | "operand") => explain(machine, { kind, at: 0x6f00, ran })!;
    expect([about("instruction").name, about("instruction").now!.title]).toEqual(["LDA", "LDA $09, if it ran now"]);
    machine.computer.poke(0x6f00, 0xea);
    expect(explain(machine, { kind: "instruction", at: 0x6f00 })!.name).toBe("NOP");
    const was = about("instruction");
    expect([was.name, was.measured]).toEqual(["LDA", "2 bytes. 3 cycles. Can change N and Z."]);
    expect(was.now).toEqual({ title: "LDA $09, as it ran", says: ["6F00 holds something else now: NOP"] });
    expect(was.links[0].subject).toEqual({ kind: "operand", at: 0x6f00, ran });
    expect([about("operand").entry.id, about("operand").now]).toEqual(["mode/zero-page", null]);
  });

  test("a name in a bank that is out of view says which", () => {
    machine.start(bundled("deep-roots"));
    machine.pause();
    const hidden = machine.names.everything.find(({ address, bank, code }) => code && bank !== undefined && machine.computer.bankAt(address) !== bank)!;
    const { entry, now } = explain(machine, { kind: "name", at: hidden.address, bank: hidden.bank })!;
    expect([entry.id, now]).toEqual(["idea/routine", { title: hidden.name, says: [`It is at ${hex4(hidden.address)}, in bank ${hidden.bank}`] }]);
  });

  test("an address leads to what is there on this computer", () => {
    expect([ids("$0400")[0], ids("0400")[0], ids("d011")[0], ids("$d020")[0]]).toEqual(["c64/screen-memory", "c64/screen-memory", "c64/d011", "c64/d020"]);
    // Without the sign, this could be the start of a name.
    expect(ids("40")).not.toContain("memory/zero-page");
    // What is there now comes before the register that has that name.
    machine.setByte(0x01, 0x34);
    expect(ids("d011").slice(0, 2)).toEqual(["c64/ram", "c64/d011"]);
    machine.start(bundled("deep-roots"));
    expect(ids("$2000")[0]).toBe("nes/2000");
    expect(ids("$d011")[0]).toBe("nes/cartridge-program");
  });

  test("only what was found by its address is about that byte", () => {
    const found = lookUp(machine, "$0400");
    expect(found.map(({ at }) => at)).toEqual([0x0400, ...found.slice(1).map(() => null)]);
    expect(lookUp(machine, "carry").every(({ at }) => at === null)).toBe(true);
  });

  test("the list has everything once, under what it is about", () => {
    const all = library.subjects.flatMap(({ entries }) => entries);
    expect(all).toHaveLength(library.entries.length);
    expect(library.subjects[0].title).toBe("Ideas");
    expect(library.subjects.map(({ title }) => title)).toEqual([...new Set(library.subjects.map(({ title }) => title))]);
  });

  test("every entry that the page asks for by its id is there", () => {
    const sources = Object.values(import.meta.glob<string>("../src/components/*.svelte", { query: "?raw", import: "default", eager: true })).join("\n");
    const kinds = new Set(library.entries.map(({ id }) => id.split("/")[0]));
    const ids = [...sources.matchAll(/"([a-z0-9]+\/[a-z0-9-]+)"/g)].map(([, id]) => id).filter((id) => kinds.has(id.split("/")[0]));
    expect(ids.length).toBeGreaterThan(4);
    for (const id of ids) expect(library.entry(id), id).not.toBeNull();
    // Any other has to be put together from names that are tested elsewhere.
    const made = [...sources.matchAll(/data-explain="([^"]*\{[^"]*)"/g)].map(([, id]) => id);
    expect(made).toEqual(["debugger/{command}", "flag/{letter.toLowerCase()}", "register/{id}"]);
  });

  test("every tab says what its pane is for", () => {
    expect(Object.keys(ABOUT).sort()).toEqual(Object.keys(TABS).sort());
    const steps = SHORTCUTS.flatMap(({ command }) => (command ? [`debugger/${command}`] : []));
    expect(steps).toHaveLength(7);
    for (const id of [...Object.values(ABOUT), ...steps]) expect(library.entry(id), id).not.toBeNull();
  });

  /**
   * An explanation is a card, which a keyboard and a finger can get to as well. A `title` is only for
   * the name of a button that is a picture, or for words that may not fit.
   */
  test("no tooltip explains anything", () => {
    const NAMES = ["Remove", "Mute", "Only this", "Back to where you were", "Forward again", "Smaller", "Larger"];
    const CUT_OFF = ["why || undefined", "exactly", "comment", "yours", "machine.names.comment(address)"];
    const files = import.meta.glob<string>("../src/**/*.svelte", { query: "?raw", import: "default", eager: true });
    for (const [file, text] of Object.entries(files)) {
      // Those of components, such as a dialog's, are something else.
      for (const [, tag, attributes] of text.matchAll(/<([a-z][a-z0-9]*)\b((?:[^>{"]|"[^"]*"|\{(?:[^{}]|\{[^{}]*\})*\})*)>/g)) {
        const [, title, made] = /\stitle=(?:"([^"]*)"|\{([^}]*)\})/.exec(attributes) ?? [];
        if (title !== undefined) expect(NAMES, `${file}: <${tag} title="${title}">`).toContain(title);
        if (made !== undefined) expect(CUT_OFF, `${file}: <${tag} title={${made}}>`).toContain(made);
      }
    }
  });

  test("the key to the strip of memory leads to entries", () => {
    for (const id of Object.values(EXPLAINED)) expect(library.entry(id), id).not.toBeNull();
  });
});

describe("What an instruction works on", () => {
  let machine: Machine;
  const AT = 0x0300;
  /** Put an instruction somewhere, and explain what it names. */
  function operand(...bytes: number[]) {
    bytes.forEach((byte, index) => machine.setByte(AT + index, byte));
    return explain(machine, { kind: "operand", at: AT })!;
  }
  const linked = ({ links }: { links: { name: string }[] }) => links.map(({ name }) => name);
  beforeEach(async () => {
    library = await loadLibrary();
    machine = new Machine(() => 0);
  });

  test("a chip comes first, and memory after how it is named", () => {
    machine.start(bundled("turnip-patrol"));
    machine.pause();
    const chip = operand(0x8d, 0x20, 0xd0);
    expect(chip.entry.id).toBe("c64/d020");
    expect(linked(chip)[0]).toBe("A whole address");
    expect(operand(0x8d, 0x11, 0xd0).value).toBe(machine.computer.peek(0xd011));
    // It isn't a chip's, but it is a register, and leads to one.
    expect(operand(0x85, 0x01).entry.id).toBe("c64/0001");
    const memory = operand(0xad, 0x00, 0x04);
    expect(memory.entry.id).toBe("mode/absolute");
    expect(linked(memory)[0]).toBe("Screen memory");
    // A jump goes there, and doesn't use what is there.
    expect(linked(operand(0x4c, 0x00, 0x04))).not.toContain("Screen memory");
    // Which byte it is depends on X.
    expect(operand(0x9d, 0x20, 0xd0).entry.id).toBe("mode/absolute-x");
  });

  test("a register that can't be read says what it was set to", () => {
    machine.start(bundled("turnip-patrol"));
    machine.pause();
    machine.c64.busWrite(0xd418, 0x1f);
    const volume = operand(0x8d, 0x18, 0xd4);
    expect([volume.entry.id, volume.value, volume.now!.says]).toEqual(["c64/d418", 0x1f, ["D418 was set to 1F, which is 31 in decimal"]]);
    expect(explain(machine, { kind: "byte", at: 0xd438 })!.now!.says).toEqual(["D438 was set to 1F, which is 31 in decimal"]);
  });

  test("a register that says something else than it was told says both", () => {
    machine.start(bundled("turnip-patrol"));
    machine.pause();
    machine.c64.busWrite(0xd012, 0xfa);
    machine.c64.change({ vic: { line: 0x8f } });
    const line = explain(machine, { kind: "entry", id: "c64/d012" })!;
    expect([line.value, line.now!.says]).toEqual([0x8f, ["D012 reads 8F, which is 143 in decimal", "It was set to FA, which is 250 in decimal"]]);
    // The upper half isn't connected, so that it reads as 1 is no news.
    machine.c64.busWrite(0xd020, 0x06);
    expect(explain(machine, { kind: "entry", id: "c64/d020" })!.now!.says).toEqual(["D020 reads F6, which is 246 in decimal", "Color 6 is blue"]);
  });

  test("one of several registers that do the same can be asked about", () => {
    machine.start(bundled("turnip-patrol"));
    machine.pause();
    [0xd400, 0xd407].forEach((address, index) => machine.c64.busWrite(address, index + 1));
    const all = explain(machine, { kind: "entry", id: "c64/d400" })!;
    expect([all.value, all.now!.says.length]).toEqual([null, 6]);
    const second = explain(machine, { kind: "entry", id: "c64/d400", at: 0xd407 })!;
    expect([second.value, second.now!.says]).toEqual([2, ["D407 was set to 02"]]);
  });

  test("registers that share an entry say what each was told, if that is something else", () => {
    machine.start(bundled("turnip-patrol"));
    machine.pause();
    machine.c64.busWrite(0xdc04, 0x25);
    machine.c64.busWrite(0xdc05, 0x40);
    machine.c64.change({ cia1: { timer_a: { counter: 0x4034 } } });
    const { value, now } = explain(machine, { kind: "entry", id: "c64/dc04" })!;
    expect([value, now!.says.length]).toEqual([null, 4]);
    expect(now!.says.slice(0, 2)).toEqual([
      "DC04 reads 34, which is 52 in decimal, and was set to 25, which is 37 in decimal",
      "DC05 reads 40, which is 64 in decimal",
    ]);
  });

  test("a register is named by the address that was used, wherever it is repeated", () => {
    machine.start(bundled("turnip-patrol"));
    machine.pause();
    machine.c64.busWrite(0xd438, 0x1f);
    expect(operand(0x8d, 0x38, 0xd4).now!.says).toEqual(["D438 was set to 1F, which is 31 in decimal"]);
  });

  test("a write to the sound chip is about that chip, even once memory is there instead", () => {
    machine.start(bundled("turnip-patrol"));
    machine.pause();
    machine.setByte(0x01, 0x35);
    machine.c64.busWrite(0xd438, 0x1f);
    const write = () => explain(machine, { kind: "sound", at: 0xd438 })!;
    expect([write().entry.id, write().value, write().now!.says]).toEqual(["c64/d418", 0x1f, ["D438 was set to 1F, which is 31 in decimal"]]);
    machine.setByte(0x01, 0x34);
    expect(explain(machine, { kind: "byte", at: 0xd438 })!.entry.id).not.toBe("c64/d418");
    expect([write().entry.id, write().value]).toEqual(["c64/d418", null]);
    expect(write().now!.says).toEqual(["The program has switched the chips off here, so D438 is something else"]);
    // An NES's is always there.
    machine.start(bundled("deep-roots"));
    machine.pause();
    expect(explain(machine, { kind: "sound", at: 0x4015 })!.entry.id).toBe(explain(machine, { kind: "byte", at: 0x4015 })!.entry.id);
  });

  test("an NES's registers say what they were told, as a program can't read them", () => {
    machine.start(bundled("night-train"));
    machine.pause();
    const nes = machine.nes!;
    const at = (address: number) => explain(machine, { kind: "byte", at: address })!;
    nes.busWrite(0x2001, 0x1e);
    expect([at(0x2001).entry.id, at(0x2001).value, at(0x2001).now!.says]).toEqual([
      "nes/2001", 0x1e, ["2001 was set to 1E, which is 30 in decimal"],
    ]);
    // Any of its addresses is as good.
    expect(at(0x3ff9).now!.says).toEqual(["3FF9 was set to 1E, which is 30 in decimal"]);
    // A store there is explained in the code too.
    expect(operand(0x8d, 0x01, 0x20).entry.id).toBe("nes/2001");
    nes.busWrite(0x4000, 0xb9);
    nes.busWrite(0x4004, 0x31);
    expect(at(0x4004).value).toBe(0x31);
    expect(explain(machine, { kind: "entry", id: "nes/4000" })!.now!.says).toEqual([
      "4000 was set to B9, which is 185 in decimal", "4004 was set to 31, which is 49 in decimal",
    ]);
    // Reading this one says something else than it was told.
    nes.busWrite(0x4015, 0x0f);
    expect(at(0x4015).now!.says.at(-1)).toBe("It was set to 0F, which is 15 in decimal");
  });

  test("where no chip answers, the bits say what was stored, whatever is on the wires", () => {
    machine.start(bundled("night-train"));
    machine.pause();
    const nes = machine.nes!;
    const settings = () => explain(machine, { kind: "byte", at: 0x4017 })!;
    for (const wires of [0x40, 0x80]) {
      nes.busWrite(0x4017, 0x40);
      nes.change({ bus: wires });
      expect(settings().value! & 0xc0).toBe(0x40);
      expect(settings().now!.says).toEqual([
        `4017 reads ${wires.toString(16)}, which is ${wires} in decimal`, "It was set to 40, which is 64 in decimal",
      ]);
    }
  });

  test("a slide isn't what a pulse was told", () => {
    machine.start(bundled("night-train"));
    machine.pause();
    const nes = machine.nes!;
    for (const [address, value] of [[0x4015, 2], [0x4004, 0xbf], [0x4005, 0x81], [0x4006, 0xf0], [0x4007, 0x08]]) nes.busWrite(address, value);
    const pitch = () => explain(machine, { kind: "byte", at: 0x4006 })!;
    expect(pitch().now!.says).toEqual(["4006 was set to F0, which is 240 in decimal"]);
    // Two slides later
    nes.run(40_000);
    const now = nes.apu.voices[1].registers[2];
    expect(now).not.toBe(0xf0);
    expect(pitch().value).toBe(0xf0);
    expect(pitch().now!.says).toEqual(["4006 was set to F0, which is 240 in decimal", `A slide has changed that to ${now.toString(16).toUpperCase().padStart(2, "0")}`]);
  });

  test("the registers that take a pair of bytes say where those lead", () => {
    machine.start(bundled("night-train"));
    machine.pause();
    const nes = machine.nes!;
    const leads = (address: number) => explain(machine, { kind: "byte", at: address })!.now!.says.at(-1);
    nes.busRead(0x2002);
    for (const [address, value] of [[0x2000, 0x03], [0x2005, 0x4d], [0x2005, 0x83]]) nes.busWrite(address, value);
    expect(leads(0x2005)).toBe("The next picture starts 333 dots across and 371 down");
    for (const value of [0x21, 0x0c]) nes.busWrite(0x2006, value);
    expect(leads(0x2006)).toBe("The video chip's address is 210C");
    expect(leads(0x2007)).toBe("The video chip's address is 210C");
  });

  test("a store in a cartridge is for its board, and a load is not", () => {
    machine.start(bundled("deep-roots"));
    machine.pause();
    const store = operand(0x8d, 0x00, 0xe0);
    expect(store.entry.id).toBe("mmc1/program");
    expect(store.value).toBe(machine.nes!.boardRegister(0xe000));
    expect(store.now!.says[0]).toMatch(/^It holds [0-9A-F]{2}/);
    expect(operand(0xad, 0x00, 0xe0).entry.id).toBe("mode/absolute");
    // INC loads, and then stores.
    expect(operand(0xee, 0x00, 0xe0).entry.id).toBe("mmc1/program");
    const byte = explain(machine, { kind: "byte", at: 0xe000 })!;
    expect(byte.entry.id).toBe("nes/cartridge-program");
    expect(byte.now!.says[1]).toBe("It is in bank 7 of 0 to 7");
    expect(linked(byte)[0]).toBe("MMC1: which program");
  });

  test("the board that is in there says what it is up to, and others don't", () => {
    machine.start(bundled("deep-roots"));
    machine.pause();
    expect(explain(machine, { kind: "board" })!.entry.id).toBe("board/mmc1");
    expect(explain(machine, { kind: "entry", id: "mmc1/control" })!.value).toBe(machine.nes!.boardRegister(0x8000));
    for (const id of ["board/mmc3", "mmc3/select", "board/uxrom"]) expect(explain(machine, { kind: "entry", id })!.now, id).toBeNull();
    expect(explain(machine, { kind: "entry", id: "nes/screens" })!.now!.says[0]).toMatch(/^(Two|Only)/);
    machine.start(bundled("turnip-patrol"));
    machine.pause();
    expect(explain(machine, { kind: "board" })).toBeNull();
    expect(explain(machine, { kind: "entry", id: "mmc1/control" })!.now).toBeNull();
  });

  test("registers that share an entry each say what they hold", async () => {
    const bytes = new Uint8Array(16 + 0x20000 + 0x20000);
    bytes.set([0x4e, 0x45, 0x53, 0x1a, 8, 16, 0x90, 0]);
    await machine.openFile(new File([bytes], "mine.nes"));
    machine.pause();
    machine.nes!.busWrite(0xb000, 3);
    machine.nes!.busWrite(0xc000, 5);
    const first = operand(0x8d, 0x00, 0xb0);
    const second = operand(0x8d, 0x23, 0xc1);
    expect([first.entry.id, second.entry.id]).toEqual(["mmc2/shapes", "mmc2/shapes"]);
    expect([first.value, second.value]).toEqual([3, 5]);
    expect([first.now!.says[0], second.now!.says[0]]).toEqual(["B000 holds 03", "C000 holds 05"]);
    // The entry by itself is about all four.
    const all = explain(machine, { kind: "entry", id: "mmc2/shapes" })!;
    expect([all.value, all.now!.says]).toEqual([null, ["B000 holds 03", "C000 holds 05", "D000 holds 00", "E000 holds 00"]]);
    // From a byte, the way leads to the one that is there.
    const { links } = explain(machine, { kind: "byte", at: 0xc000 })!;
    expect(explain(machine, links[0].subject)!.value).toBe(5);
  });

  test("the MMC5's registers are where others have nothing, and some can be read", async () => {
    const bytes = new Uint8Array(16 + 0x8000 + 0x4000);
    bytes.set([0x4e, 0x45, 0x53, 0x1a, 2, 2, 0x50, 0]);
    await machine.openFile(new File([bytes], "mine.nes"));
    machine.pause();
    const nes = machine.nes!;
    const says = (subject: Subject) => explain(machine, subject)?.now?.says ?? null;
    for (const [address, value] of [[0x5105, 0x44], [0x5205, 12], [0x5206, 30], [0x5104, 2]]) nes.busWrite(address, value);
    // One that can't be read says what it was told, whichever way someone gets there.
    const screens = operand(0x8d, 0x05, 0x51);
    expect([screens.entry.id, screens.value]).toEqual(["mmc5/screens", 0x44]);
    expect(explain(machine, { kind: "byte", at: 0x5105 })!.entry.id).toBe("mmc5/screens");
    expect(says({ kind: "byte", at: 0x5105 })).toEqual(["5105 was set to 44, which is 68 in decimal"]);
    expect(linked(explain(machine, { kind: "byte", at: 0x5105 })!)).not.toContain("MMC5: which screen goes where");
    // 360 is 0168.
    expect(says({ kind: "byte", at: 0x5205 })).toEqual(["5205 reads 68, which is 104 in decimal", "It was set to 0C, which is 12 in decimal"]);
    expect(operand(0xad, 0x06, 0x52).entry.id).toBe("mmc5/multiply");
    expect(says({ kind: "entry", id: "mmc5/multiply" })).toEqual([
      "5205 reads 68, which is 104 in decimal, and was set to 0C, which is 12 in decimal", "5206 reads 01, and was set to 1E, which is 30 in decimal",
    ]);
    const idAt = (at: number) => explain(machine, { kind: "byte", at })!.entry.id;
    expect([0x4fff, 0x5001, 0x5c00, 0x6000, 0x8000].map(idAt)).toEqual([
      "nes/nothing", "nes/cartridge-chip", "nes/chip-memory", "nes/cartridge-memory", "nes/cartridge-program",
    ]);
    expect([0x5000, 0x5003, 0x5010, 0x5011, 0x5015, 0x5200, 0x5201, 0x5202].map(idAt)).toEqual([
      "mmc5/pulse", "mmc5/pulse-start", "mmc5/recording-source", "mmc5/recording", "mmc5/voices-on", "mmc5/split", "mmc5/split-scroll", "mmc5/split-shapes",
    ]);
    expect(usuallyHolds("The cartridge's chip")).toBe("chips");
    expect(usuallyHolds("The chip's own memory")).toBeUndefined();
    // A bank can be in view twice, for different things.
    for (const [address, value] of [[0x2000, 0x20], [0x5128, 5]]) nes.busWrite(address, value);
    expect(says({ kind: "bank", chip: "PictureRom", number: 5 })).toEqual([
      "Sprites see bank 5 of 0 to 15 at 1400", "The background sees bank 5 of 0 to 15 at 0000", "The background sees bank 5 of 0 to 15 at 1000",
    ]);
    expect(explain(machine, { kind: "board" })!.now!.says).toContain("Multiplier 12 × 30 = 360");
  });

  test("memory that a cartridge switched off says so, and has nothing to change", async () => {
    const bytes = new Uint8Array(16 + 0x8000 + 0x2000);
    bytes.set([0x4e, 0x45, 0x53, 0x1a, 2, 1, 0x42, 0]);
    await machine.openFile(new File([bytes], "mine.nes"));
    machine.pause();
    const id = () => explain(machine, { kind: "byte", at: 0x6000 })!.entry.id;
    expect(id()).toBe("nes/saved-memory");
    machine.nes!.busWrite(0xa001, 0);
    expect(id()).toBe("nes/memory-off");
    machine.setByte(0x6000, machine.computer.peek(0x6000) ^ 0xff);
    expect(machine.problem).toBe("The program has switched the memory at 6000 off, so there is nothing to change.");
  });

  test("the character ROM says what is there in its place", () => {
    machine.start(bundled("turnip-patrol"));
    machine.pause();
    const says = () => explain(machine, { kind: "entry", id: "c64/character-rom" })!.now!.says;
    machine.setByte(0x01, 0x37);
    expect(says()).toEqual(["The chips are in front of it, so the processor sees their registers here"]);
    machine.setByte(0x01, 0x33);
    expect(says()).toEqual(["The processor sees it here"]);
    machine.setByte(0x01, 0x34);
    expect(says()).toEqual(["The program has switched it off, so the processor sees memory here"]);
  });

  test("every byte that either computer has is explained", () => {
    for (const game of ["turnip-patrol", "deep-roots"] as const) {
      machine.start(bundled(game));
      machine.pause();
      for (let at = 0; at < 0x10000; at += 0x55) expect(explain(machine, { kind: "byte", at }), `${game} ${at}`).not.toBeNull();
    }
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
