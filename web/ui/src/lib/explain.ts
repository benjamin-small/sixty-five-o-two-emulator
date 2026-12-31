import type { BankWindow } from "emu6502-wasm";
import { describeIfNext, describeNext, FLAG_LETTERS, onCopyAt, plural } from "./ahead";
import { describeBoard } from "./cartridge";
import { type Entry, entryOf } from "./facts";
import { hex2, hex4 } from "./hex";
import { BRANCHES, named } from "./listing";
import type { Machine } from "./machine.svelte";
import { describeMeasured, measure } from "./measure";

/** Something on the page that can be explained. */
export type Subject =
  | { kind: "entry"; id: string }
  /** The instruction at an address, or what it works on. */
  | { kind: "instruction" | "operand"; at: number }
  /** A byte of memory. */
  | { kind: "byte"; at: number }
  /** A bank of one of a cartridge's chips: where it shows, or its number. */
  | { kind: "bank"; chip: BankWindow["chip"]; start?: number; number?: number };

export interface Explanation {
  name: string;
  meaning: string;
  entry: Entry | null;
  /** What an instruction costs and changes. */
  measured: string;
  /** How things are at this moment. */
  now: { title: string; says: string[] } | null;
  /** What a register holds, to go with its bits. */
  value: number | null;
  /** Other things to explain, the nearest first. */
  links: { subject: Subject; name: string }[];
}

/** The way an instruction names what it works on, by the entry about it. */
const MODES: [RegExp, id: string, name: string][] = [
  [/^\*?\w{3} \$\w\w$/, "mode/zero-page", "Zero page"],
  [/^\*?\w{3} \$\w{4},X$/, "mode/absolute-x", "Address plus X"],
  [/^\*?\w{3} #/, "mode/immediate", "A byte in the program"],
  [/^\*?\w{3} \$\w\w,X$/, "mode/zero-page-x", "Zero page plus X"],
  [/^\*?\w{3} \$\w\w,Y$/, "mode/zero-page-y", "Zero page plus Y"],
  [/^\*?\w{3} \$\w{4},Y$/, "mode/absolute-y", "Address plus Y"],
  [/^\*?\w{3} \(\$\w\w\),Y$/, "mode/indirect-y", "Through a pointer, plus Y"],
  [/^\*?\w{3} \(\$\w\w,X\)$/, "mode/indirect-x", "Through a pointer in a list"],
  [/^\*?\w{3} \(/, "mode/indirect", "Through a pointer"],
  [/^B(?!IT)\w\w /, "mode/relative", "A nearby address"],
  [/^\*?\w{3} \$\w{4}$/, "mode/absolute", "An address"],
];

/** Explain something. Null if there is nothing to say, as this is a sample. */
export function explain(machine: Machine, subject: Subject): Explanation | null {
  switch (subject.kind) {
    case "instruction":
      return explainInstruction(machine, subject.at);
    case "operand":
      return explainOperand(machine, subject.at);
    case "byte":
      return explainByte(machine, subject.at);
    case "bank":
      return from("nes/bank", nowOf(machine, bankNow(machine, subject)));
  }
  const now = subject.id === "c64/d011" ? registerNow(machine, 0xd011) : nowOf(machine, entryNow(machine, subject.id));
  return from(subject.id, now, subject.id === "c64/d011" ? machine.computer.peek(0xd011) : null);
}

function from(id: string, now: Explanation["now"] = null, value: number | null = null): Explanation | null {
  const entry = entryOf(id);
  if (!entry) return null;
  return { name: entry.name, meaning: entry.meaning, entry, measured: "", now, value: now ? value : null, links: linksOf(entry) };
}

const linksOf = (entry: Entry | null) =>
  (entry?.see ?? []).flatMap((id) => {
    const other = entryOf(id);
    return other ? [{ subject: { kind: "entry", id } as Subject, name: other.name }] : [];
  });

/** What is so at this moment, unless it changes too fast to read. */
const nowOf = (machine: Machine, says: string[], title = "Right now") =>
  machine.readable && says.length > 0 ? { title, says } : null;

const capital = (words: string) => words[0].toUpperCase() + words.slice(1);

function explainInstruction(machine: Machine, at: number): Explanation {
  const { computer, names, look } = machine;
  const line = computer.disassemble(at, 1)[0];
  const mnemonic = line.text.replace("*", "").slice(0, 3);
  const entry = entryOf(mnemonic.toLowerCase());
  const measured = measure(line.bytes[0]);
  let now: Explanation["now"] = null;
  if (machine.readable && machine.lookingAt === null) {
    const isNext = at === look.at;
    const { begun, says } = isNext ? describeNext(machine) : describeIfNext(machine, at);
    const code = named(line, names).text;
    // It always takes as long, and that is said below.
    const isUsual = (it: string) => !begun && measured?.cycles.every((count) => it === plural(count, "cycle"));
    // Whether the video chip would be in the way depends on when, and that isn't now.
    const isTimely = (it: string) => isNext || !it.startsWith("waits ");
    now = { title: isNext ? `${code}, ${begun ? "running now" : "next"}` : `${code}, if it ran now`, says: says.filter((it) => isTimely(it) && !isUsual(it)).map(capital) };
  }
  const operand = operandId(machine, line.text);
  const nearest = operand && entryOf(operand.id) ? [{ subject: { kind: "operand", at } as Subject, name: operand.name }] : [];
  const links = [...nearest, ...linksOf(entry).filter(({ name }) => name !== operand?.name)];
  return {
    name: mnemonic, meaning: entry?.meaning ?? "", entry, value: null, now, links,
    measured: describeMeasured(measured),
  };
}

/** The entry about what an instruction works on: a chip's register, or else the way it names it. */
function operandId(machine: Machine, text: string): { id: string; name: string } | null {
  const address = addressIn(text);
  const register = address !== null && !/[,(]/.test(text) ? registerAt(machine, address) : null;
  if (register) return { id: register, name: entryOf(register)!.name };
  const mode = MODES.find(([pattern]) => pattern.test(text));
  return mode ? { id: mode[1], name: entryOf(mode[1])?.name ?? mode[2] } : null;
}

function addressIn(text: string): number | null {
  const [, digits] = /(?<!#)\$([0-9A-F]+)/.exec(text) ?? [];
  return digits === undefined ? null : parseInt(digits, 16);
}

/** The entry for the chip register that the processor sees at an address. This sample has one, on the C64. */
function registerAt({ nes, computer }: Machine, address: number): string | null {
  const isVideoChip = !nes && computer.regions().some(({ name, start, end }) => name === "Video chip" && start <= address && address <= end);
  // Its registers come round again every 64 addresses.
  return isVideoChip && (address & 0x3f) === 0x11 ? "c64/d011" : null;
}

function explainOperand(machine: Machine, at: number): Explanation | null {
  const { text } = machine.computer.disassemble(at, 1)[0];
  const operand = operandId(machine, text);
  if (!operand) return null;
  if (operand.id === "c64/d011") return explain(machine, { kind: "entry", id: operand.id });
  const now = nowOf(machine, machine.lookingAt === null ? operandNow(machine, at, text) : []);
  const known = from(operand.id, now);
  if (known || !now) return known;
  return { name: operand.name, meaning: "", entry: null, measured: "", now, value: null, links: [] };
}

/** Which byte an instruction would use, if it ran now. */
function operandNow(machine: Machine, at: number, text: string): string[] {
  const { cpu } = machine.computer;
  const [, digits, index] = /^\*?\w{3} \$([0-9A-F]+),([XY])$/.exec(text) ?? [];
  if (digits !== undefined) {
    const by = index === "X" ? cpu.x : cpu.y;
    const start = parseInt(digits, 16);
    const address = (start + by) & (digits.length === 2 ? 0xff : 0xffff);
    return [`${index} is ${hex2(by)}, so this is ${hex4(address)}`, holds(machine, address)];
  }
  if (text.includes("(")) {
    return onCopyAt(machine, at, (copy) => {
      const used = copy.lookAhead().cycles.find(({ stage }) => stage === "Read" || stage === "Write");
      return used ? [`This leads to ${hex4(used.address)}`, holds(machine, used.address)] : [];
    });
  }
  const address = addressIn(text);
  if (address === null || /^(B(?!IT)|J)/.test(text)) return [];
  return [holds(machine, address)];
}

/** `raider_spot, at 0049, holds 04`. */
function holds({ computer, names }: Machine, address: number): string {
  const name = names.at(address);
  const value = computer.peek(address);
  return `${name ? `${name}, at ${hex4(address)},` : hex4(address)} holds ${hex2(value)}${value > 9 ? `, which is ${value} in decimal` : ""}`;
}

function explainByte(machine: Machine, address: number): Explanation | null {
  const register = registerAt(machine, address);
  if (register) return explain(machine, { kind: "entry", id: register });
  const area = machine.computer.regions().find(({ start, end }) => start <= address && address <= end)?.name;
  // That is about the memory behind the ROM too.
  const isKernal = !machine.nes && address >= 0xe000;
  const id = area === "Zero page" ? "memory/zero-page" : area === "Stack" ? "memory/stack" : isKernal ? "c64/kernal-rom" : null;
  if (!id) return null;
  return from(id, nowOf(machine, [holds(machine, address), ...entryNow(machine, id)]));
}

function registerNow(machine: Machine, address: number): Explanation["now"] {
  // Where an NES has something else.
  if (!machine.is("c64")) return null;
  return nowOf(machine, [`${hex4(address)} reads ${hex2(machine.computer.peek(address))}`]);
}

/** What an entry's subject is up to. */
function entryNow(machine: Machine, id: string): string[] {
  const { computer } = machine;
  const { cpu } = computer;
  const [, letter] = /^flag\/(\w)$/.exec(id) ?? [];
  if (letter) {
    const [name, flag] = FLAG_LETTERS.find(([it]) => it === letter.toUpperCase())!;
    const is = Number(cpu.flags[flag]);
    const jumps = Object.entries(BRANCHES).find(([, [of, value]]) => of === name && value === is);
    return [`${name} is ${is}${jumps ? `, so ${jumps[0]} would jump` : ""}`];
  }
  if (id === "register/sp" || id === "memory/stack") {
    const count = 0xff - cpu.sp;
    return [`${count === 0 ? "Nothing is" : `${plural(count, "byte")} ${count === 1 ? "is" : "are"}`} on the stack, and the next goes to 01${hex2(cpu.sp)}`];
  }
  if (id === "c64/kernal-rom" && machine.is("c64")) {
    const shows = computer.regions().some(({ name }) => name === "KERNAL ROM");
    return [shows ? "The processor sees the ROM here" : "The ROM is switched off, so the processor sees memory here"];
  }
  if (id === "nes/bank") return bankNow(machine, null);
  if (id === "board/mmc1" && machine.nes) return describeBoard(machine.nes).slice(1).map(({ name, text }) => `${name} ${text}`);
  return [];
}

/** Which bank is where. */
function bankNow({ nes }: Machine, subject: Extract<Subject, { kind: "bank" }> | null): string[] {
  if (!nes) return [];
  const chip = subject?.chip ?? "ProgramRom";
  const sees = chip === "ProgramRom" || chip === "ProgramRam" ? "The processor" : "The video chip";
  const windows = [...nes.programWindows(), ...nes.pictureWindows()].filter((it) => it.chip === chip);
  const count = Math.ceil(nes.chipSizes[chip] / windows[0].size);
  const about = windows.filter(({ start, offset, size }) =>
    start === (subject?.start ?? start) && offset / size === (subject?.number ?? offset / size),
  );
  if (about.length === 0) return [`Bank ${subject!.number} of 0 to ${count - 1} isn't in view`];
  return about.map(({ start, bank, fixed }) => `${sees} sees bank ${bank} of 0 to ${count - 1} at ${hex4(start)}${fixed && count > 1 ? ", which always stays" : ""}`);
}
