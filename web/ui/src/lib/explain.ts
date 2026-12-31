import { type BankWindow, describeNow, type Entry, type Line } from "emu6502-wasm";
import { describeIfNext, describeNext, onCopyAt, plural } from "./ahead";
import { describeBoard } from "./cartridge";
import { hex2, hex4 } from "./hex";
import { measure, theLibrary, waysToWrite } from "./library.svelte";
import { named } from "./listing";
import type { Machine } from "./machine.svelte";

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
  entry: Entry;
  /** What an instruction costs and changes. */
  measured: string;
  /** The ways to write it and what each costs, if this isn't about one of them. */
  ways: { example: string; cost: string }[];
  /** How things are at this moment. */
  now: { title: string; says: string[] } | null;
  /** What a register holds, to go with its bits. */
  value: number | null;
  /** Other things to explain, the nearest first. */
  links: { subject: Subject; name: string }[];
}

const NEVER_ENDS = "It never ends.";

const entryOf = (id: string) => theLibrary()?.entry(id) ?? null;

/** Explain something. Null if there is nothing to say, or the entries haven't arrived. */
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
  if (subject.id === "c64/d011") return explainRegister(machine, subject.id, 0xd011);
  return from(subject.id, nowOf(machine, entryNow(machine, subject.id)));
}

function from(id: string, now: Explanation["now"] = null, value: number | null = null): Explanation | null {
  const entry = entryOf(id);
  if (!entry) return null;
  return { name: entry.name, meaning: entry.meaning, entry, ...costOf(id), now, value: now ? value : null, links: linksOf(entry) };
}

/** What an instruction costs in each way to write it, as `emu6502 explain` has it. */
function costOf(id: string): Pick<Explanation, "measured" | "ways"> {
  const ways = waysToWrite(id);
  const [first] = ways;
  if (!first) return { measured: "", ways: [] };
  if (!first.measured) return { measured: NEVER_ENDS, ways: [] };
  if (ways.length === 1) return { measured: `${first.measured.cost} ${first.measured.changes}`, ways: [] };
  return { measured: first.measured.changes, ways: ways.map(({ example, undocumented, measured }) => ({ example: `${undocumented ? "*" : ""}${example}`, cost: measured?.cost ?? "" })) };
}

const linksOf = (entry: Entry) =>
  entry.see.flatMap((id) => {
    const other = entryOf(id);
    return other ? [{ subject: { kind: "entry", id } as Subject, name: other.name }] : [];
  });

/** What is so at this moment, unless it changes too fast to read. */
const nowOf = (machine: Machine, says: string[], title = "Right now") =>
  machine.readable && says.length > 0 ? { title, says } : null;

const capital = (words: string) => words[0].toUpperCase() + words.slice(1);

function explainInstruction(machine: Machine, at: number): Explanation | null {
  const { computer, names, look } = machine;
  const line = computer.disassemble(at, 1)[0];
  const mnemonic = line.text.replace("*", "").slice(0, 3);
  const entry = entryOf(mnemonic.toLowerCase());
  if (!entry) return null;
  const measured = measure(line.bytes[0]);
  let now: Explanation["now"] = null;
  if (machine.readable && machine.lookingAt === null) {
    const isNext = at === look.at;
    const { begun, says } = isNext ? describeNext(machine) : describeIfNext(machine, at);
    const code = named(line, names).text;
    // It always takes as long, and that is said below.
    const isUsual = (it: string) => !begun && measured !== null && measured.fewest === measured.most && it === plural(measured.most, "cycle");
    // Whether the video chip would be in the way depends on when, and that isn't now.
    const isTimely = (it: string) => isNext || !it.startsWith("waits ");
    now = { title: isNext ? `${code}, ${begun ? "running now" : "next"}` : `${code}, if it ran now`, says: says.filter((it) => isTimely(it) && !isUsual(it)).map(capital) };
  }
  const operand = operandEntry(machine, line);
  const nearest = operand ? [{ subject: { kind: "operand", at } as Subject, name: operand.name }] : [];
  const links = [...nearest, ...linksOf(entry).filter(({ name }) => name !== operand?.name)];
  return {
    name: entry.name, meaning: entry.meaning, entry, value: null, now, links, ways: [],
    measured: measured ? `${measured.cost} ${measured.changes}` : NEVER_ENDS,
  };
}

/** The entry about what an instruction works on: a chip's register, or else the way it names it. */
function operandEntry(machine: Machine, { text, bytes }: Line): Entry | null {
  const address = addressIn(text);
  const register = address !== null && !/[,(]/.test(text) ? registerAt(machine, address) : null;
  return register ? entryOf(register) : (theLibrary()?.facts.forOpcode(bytes[0]).mode ?? null);
}

function addressIn(text: string): number | null {
  const [, digits] = /(?<!#)\$([0-9A-F]+)/.exec(text) ?? [];
  return digits === undefined ? null : parseInt(digits, 16);
}

/** The entry for the chip register that the processor sees at an address. So far there is one, on the C64. */
function registerAt({ nes, computer }: Machine, address: number): string | null {
  const isVideoChip = !nes && computer.regions().some(({ name, start, end }) => name === "Video chip" && start <= address && address <= end);
  // Its registers come round again every 64 addresses.
  return isVideoChip && (address & 0x3f) === 0x11 ? "c64/d011" : null;
}

function explainOperand(machine: Machine, at: number): Explanation | null {
  const [line] = machine.computer.disassemble(at, 1);
  const operand = operandEntry(machine, line);
  if (!operand) return null;
  if (operand.id === "c64/d011") return explain(machine, { kind: "entry", id: operand.id });
  return from(operand.id, nowOf(machine, machine.lookingAt === null ? operandNow(machine, at, line.text) : []));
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

function explainRegister(machine: Machine, id: string, address: number): Explanation | null {
  // Where an NES has something else.
  if (!machine.is("c64")) return from(id);
  if (registerAt(machine, address) !== id) return from(id, nowOf(machine, [`The program has switched the chips off here, so ${hex4(address)} is something else`]));
  const value = machine.computer.peek(address);
  return from(id, nowOf(machine, [`${hex4(address)} reads ${hex2(value)}`]), value);
}

/** What an entry's subject is up to. */
function entryNow(machine: Machine, id: string): string[] {
  const { computer } = machine;
  // As the registers and the flags on the page are.
  const says = describeNow(id, machine.look.cpu);
  if (says !== null) return [says];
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
  // Another cartridge may have come since, without that chip.
  if (windows.length === 0) return [];
  const count = Math.ceil(nes.chipSizes[chip] / windows[0].size);
  const about = windows.filter(({ start, offset, size }) =>
    start === (subject?.start ?? start) && offset / size === (subject?.number ?? offset / size),
  );
  if (about.length === 0) return [`Bank ${subject!.number} of 0 to ${count - 1} isn't in view`];
  return about.map(({ start, bank, fixed }) => `${sees} sees bank ${bank} of 0 to ${count - 1} at ${hex4(start)}${fixed && count > 1 ? ", which always stays" : ""}`);
}
