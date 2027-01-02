import { type BankWindow, describeNow, type Entry, type Line } from "emu6502-wasm";
import { describeIfNext, describeNext, onCopyAt, plural } from "./ahead";
import { describeBoard, describeScreens, viewsOf } from "./cartridge";
import { COLORS } from "./chips";
import { nameOf } from "./computers";
import { decimal, hex2, hex4 } from "./hex";
import { measure, theLibrary, waysToWrite } from "./library.svelte";
import { named } from "./listing";
import type { Machine } from "./machine.svelte";
import { usuallyHolds } from "./strip";

/** Something on the page that can be explained. */
export type Subject =
  /** An entry, and for one about several registers, the address of the one that is meant. */
  | { kind: "entry"; id: string; at?: number }
  /** The instruction at an address, or what it works on. */
  | { kind: "instruction" | "operand"; at: number; /** What ran there, if it is about that. */ ran?: Ran }
  /** A byte of memory. */
  | { kind: "byte"; at: number }
  /** What the name of an address stands for. Without a bank, the one that shows. */
  | { kind: "name"; at: number; bank?: number; /** Which one, if it has several. */ name?: string }
  /** A register of the sound chip, even while a program has something else at its address. */
  | { kind: "sound"; at: number }
  /** The board in the cartridge. */
  | { kind: "board" }
  /** A bank of one of a cartridge's chips: where it shows, or its number. */
  | { kind: "bank"; chip: BankWindow["chip"]; start?: number; number?: number };

/** An instruction as it was when it ran. */
export interface Ran {
  text: string;
  bytes: number[];
}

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

/** What to call an entry in a link. The registers of a board all have the board's name. */
const titleOf = ({ id, name, meaning }: Entry) =>
  meaning && theLibrary()!.entries.some((it) => it.name === name && it.id !== id) ? `${name}: ${meaning}` : name;

/** The name of what is at an address now. */
const areaAt = ({ computer }: Machine, address: number) =>
  computer.regions().find(({ start, end }) => start <= address && address <= end)?.name ?? "";

/** The entry for what a program reads at an address. */
export function entryAt(machine: Machine, address: number): Entry | null {
  // On the MMC5, which has registers that can be read, each has its own.
  const register = machine.computer.registerAt(address) ? heardAt(machine, address) : null;
  if (register) return register;
  const id = theLibrary()?.facts.at(nameOf(machine.computer), areaAt(machine, address), address)?.id;
  return id ? entryOf(id) : null;
}

/** Something that was looked up, and which byte it is if someone gave an address. */
export interface Found {
  entry: Entry;
  at: number | null;
}

/** The entries for what someone typed, the best first: an address on this computer, a name, or words in them. */
export function lookUp(machine: Machine, text: string): Found[] {
  const library = theLibrary();
  if (!library || text.trim() === "") return [];
  const address = parseAddress(text);
  const named = library.facts.entry(text);
  const there = address === null ? null : entryAt(machine, address);
  const rest = library.facts.search(text).map(({ id }) => library.entry(id));
  const all = new Set([there, named && library.entry(named.id), ...rest].filter((entry) => entry !== null));
  return [...all].map((entry) => ({ entry, at: entry === there ? address : null }));
}

/** An address as people write one: `$D011`, or four digits. Fewer without the sign could be a name. */
export function parseAddress(text: string): number | null {
  const [, digits] = /^(?:\$(?=[0-9a-f]{1,4}$)|(?=[0-9a-f]{4}$))([0-9a-f]+)$/i.exec(text.trim()) ?? [];
  return digits === undefined ? null : parseInt(digits, 16);
}

/** The entry for the register of a cartridge's board that hears what a program stores at an address. */
export function heardAt({ nes }: Machine, address: number): Entry | null {
  const id = nes && theLibrary()?.facts.part("nes", nes.boardName, address)?.id;
  return id ? entryOf(id) : null;
}

/** A register on this computer. */
interface Held extends Register {
  address: number;
  isBoard: boolean;
}

interface Register {
  /** What reading it gives, or what it was last told if a program can't read it. */
  value: number;
  /** The same, but with what it was told in those bits that no chip answers for. */
  bits: number;
  /** What it was last told, if it is known and isn't what reading gives. */
  told: number | null;
  canRead: boolean;
}

/** The register at an address, or any other byte. The bits that do nothing don't matter. */
export function registerAt(machine: Machine, address: number, bits: Entry["bits"]): Register {
  const register = machine.computer.registerAt(address);
  if (register && register.reads === null) return { value: register.stored!, bits: register.stored!, told: null, canRead: false };
  const value = machine.computer.peek(address);
  const stored = register?.stored ?? value;
  const answers = register?.answers ?? 0xff;
  const counts = bits.reduce((all, { high, low }) => all | ((2 << high) - (1 << low)), 0);
  // What is left on the wires can be the same by chance.
  const says = (((stored ^ value) | ~answers) & counts) === 0;
  return { value, bits: (value & answers) | (stored & ~answers), told: says || register?.stored == null ? null : stored, canRead: true };
}

/** What a register says, for the card: on one line if it is one of several. */
function saysOf(address: number, { value, told, canRead }: Register, isOneOfSeveral = false): string[] {
  const says = `${hex4(address)} ${canRead ? "reads" : "was set to"} ${decimal(value)}`;
  if (told === null) return [says];
  return isOneOfSeveral ? [`${says}, and was set to ${decimal(told)}`] : [says, `It was set to ${decimal(told)}`];
}

/**
 * What a register has led to, if that takes more than the byte that was last stored there. Two of an NES's
 * video chip take a pair of bytes, and a slide changes a pulse's pitch.
 */
export function ledTo({ nes }: Machine, address: number): string[] {
  if (!nes) return [];
  if ([0x4002, 0x4003, 0x4006, 0x4007].includes(address)) {
    const now = nes.apu.voices[(address - 0x4000) >> 2].registers[address & 3];
    return now === nes.registerAt(address)!.stored ? [] : [`A slide has changed that to ${hex2(now)}`];
  }
  if (address < 0x2000 || address > 0x3fff) return [];
  const { next_address: place, fine_x, address: aim } = nes.ppu;
  if ((address & 7) === 5) {
    const across = (place & 0x1f) * 8 + fine_x + (place & 0x400 ? 256 : 0);
    const down = ((place >> 5) & 0x1f) * 8 + ((place >> 12) & 7) + (place & 0x800 ? 240 : 0);
    return [`The next picture starts ${across} dots across and ${down} down`];
  }
  return (address & 7) > 5 ? [`The video chip's address is ${hex4(aim & 0x3fff)}`] : [];
}

/** The name of a color, for a register that holds one. */
const colorOf = ({ bits, id }: Entry, value: number): string[] =>
  id.startsWith("c64/") && bits.length === 1 && bits[0].name === "Color" ? [`Color ${value & 15} is ${COLORS[value & 15].toLowerCase()}`] : [];

/**
 * The registers that an entry is about, and what each holds: those that are on this computer at the moment.
 * With an address, only the one that is there.
 */
export function heldBy(machine: Machine, { bits, places }: Entry, at?: number): Held[] {
  if (bits.length === 0) return [];
  const { nes, computer } = machine;
  return places.flatMap(({ computer: on, area, first, last, by }): Held[] => {
    if (on !== nameOf(computer) || last - first === 0xffff) return [];
    if (at !== undefined && (at < first || at > last || (at - first) % by !== 0)) return [];
    // A few of the MMC5's can be read, and then say something else.
    if (nes?.boardName === area && nes.registerAt(first)?.reads == null) {
      const value = nes.boardRegister(first);
      return value === undefined ? [] : [{ address: first, value, bits: value, told: null, canRead: false, isBoard: true }];
    }
    // The chips repeat their registers, and someone may mean any of those.
    const address = at ?? first;
    return nes?.boardName === area || areaAt(machine, address) === area ? [{ address, ...registerAt(machine, address, bits), isBoard: false }] : [];
  });
}

/** Explain something. Null if there is nothing to say, or the entries haven't arrived. */
export function explain(machine: Machine, subject: Subject): Explanation | null {
  const about = explainIt(machine, subject);
  if (!about || (subject.kind !== "instruction" && subject.kind !== "byte" && subject.kind !== "name")) return about;
  const comment = machine.names.comment(subject.at, subject.kind === "name" ? subject.bank : null);
  if (!comment) return about;
  return { ...about, now: { title: about.now?.title ?? hex4(subject.at), says: [`You wrote: ${comment}`, ...(about.now?.says ?? [])] } };
}

function explainIt(machine: Machine, subject: Subject): Explanation | null {
  switch (subject.kind) {
    case "instruction":
      return explainInstruction(machine, subject.at, subject.ran);
    case "operand":
      return explainOperand(machine, subject.at, subject.ran);
    case "byte":
      return explainByte(machine, subject.at);
    case "name":
      return explainName(machine, subject.at, subject.bank, subject.name);
    case "sound": {
      if (!machine.is("c64")) return explainByte(machine, subject.at);
      const register = theLibrary()?.facts.at("c64", "Sound chip", subject.at);
      return register ? explain(machine, { kind: "entry", id: register.id, at: subject.at }) : null;
    }
    case "board": {
      const board = machine.nes && theLibrary()?.facts.at("nes", machine.nes.boardName, 0);
      return board ? explain(machine, { kind: "entry", id: board.id }) : null;
    }
    case "bank":
      return from("nes/bank", nowOf(machine, bankNow(machine, subject)));
  }
  const entry = entryOf(subject.id);
  if (!entry) return null;
  const says = entryNow(machine, entry, subject.at);
  const isOneOfSeveral = heldBy(machine, entry).length > 1;
  const held = heldBy(machine, entry, subject.at);
  const [only] = held.length === 1 ? held : [];
  says.unshift(...held.flatMap((it) =>
    it.isBoard ? `${isOneOfSeveral ? hex4(it.address) : "It"} holds ${decimal(it.value)}` : saysOf(it.address, it, !only)));
  if (only) says.push(...colorOf(entry, only.value), ...ledTo(machine, only.address));
  // The table of bits has room for one.
  return from(subject.id, nowOf(machine, says), only?.bits ?? null);
}

function from(id: string, now: Explanation["now"] = null, value: number | null = null): Explanation | null {
  const entry = entryOf(id);
  if (!entry) return null;
  return { name: entry.name, meaning: entry.meaning, entry, ...costOf(id), now, value: now ? value : null, links: linksOf(entry) };
}

/** What an entry says whatever runs, with links only to those that `isTrue` too. */
export function explainPlainly(id: string, isTrue: (id: string) => boolean): Explanation | null {
  const entry = entryOf(id);
  if (!entry) return null;
  const links = linksOf({ ...entry, see: entry.see.filter(isTrue) });
  return { name: entry.name, meaning: entry.meaning, entry, measured: "", ways: [], now: null, value: null, links };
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
    return other ? [linkTo(other)] : [];
  });

const linkTo = (entry: Entry, at?: number) => ({ subject: { kind: "entry", id: entry.id, at } as Subject, name: titleOf(entry) });

/** Links with some more before them, each only once. */
const nearer = (more: (Entry | null)[], links: Explanation["links"], at?: number) => {
  const first = more.flatMap((entry) => (entry ? [linkTo(entry, at)] : []));
  return [...first, ...links.filter(({ name }) => !first.some((it) => it.name === name))];
};

/** What is so at this moment, unless it changes too fast to read. */
const nowOf = (machine: Machine, says: string[], title = "Right now") =>
  machine.readable && says.length > 0 ? { title, says } : null;

const capital = (words: string) => words[0].toUpperCase() + words.slice(1);

/** The instruction at an address, or the one that ran there, if something else is there by now. */
function lineAt({ computer }: Machine, at: number, ran?: Ran): { line: Line; isGone: boolean; there: Line } {
  const [there] = computer.disassemble(at, 1);
  const isGone = ran !== undefined && ran.text !== there.text;
  return { line: isGone ? { ...there, text: ran.text, bytes: Uint8Array.from(ran.bytes) } : there, isGone, there };
}

function explainInstruction(machine: Machine, at: number, ran?: Ran): Explanation | null {
  const { names, look } = machine;
  const { line, isGone, there } = lineAt(machine, at, ran);
  const mnemonic = line.text.replace("*", "").slice(0, 3);
  const entry = entryOf(mnemonic.toLowerCase());
  if (!entry) return null;
  const measured = measure(line.bytes[0]);
  let now: Explanation["now"] = null;
  if (isGone) {
    now = nowOf(machine, [`${hex4(at)} holds something else now: ${named(there, names).text}`], `${named(line, names).text}, as it ran`);
  } else if (machine.readable && machine.lookingAt === null) {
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
  const nearest = operand ? [{ subject: { kind: "operand", at, ran } as Subject, name: titleOf(operand) }] : [];
  const links = [...nearest, ...linksOf(entry).filter(({ name }) => name !== nearest[0]?.name)];
  return {
    name: entry.name, meaning: entry.meaning, entry, value: null, now, links, ways: [],
    measured: measured ? `${measured.cost} ${measured.changes}` : NEVER_ENDS,
  };
}

/** What an instruction names: how, and if that is one address that it uses, what is there. */
function operandOf(machine: Machine, { text, bytes }: Line) {
  const mode = theLibrary()?.facts.forOpcode(bytes[0]).mode;
  // A jump goes there, and an index could lead anywhere.
  const address = /[,(]/.test(text) || JUMPS.test(text) ? null : addressIn(text);
  const there = address === null ? null : entryAt(machine, address);
  return {
    address,
    mode: mode ? entryOf(mode.id) : null,
    there,
    heard: address !== null && STORES.test(text) ? heardAt(machine, address) : null,
    isChip: address !== null && (usuallyHolds(areaAt(machine, address)) === "chips" || (there?.bits.length ?? 0) > 0),
  };
}

const JUMPS = /^(B(?!IT|RK)|J)/;
/** Those that store something, undocumented ones too. */
const STORES = /^\*?(ST[AXY]|INC|DEC|ASL|LSR|ROL|ROR|SAX|SLO|RLA|SRE|RRA|DCP|ISC)/;

/** The entry about what an instruction works on: a chip or one of its registers, or else the way it names it. */
function operandEntry(machine: Machine, line: Line): Entry | null {
  const { mode, there, heard, isChip } = operandOf(machine, line);
  return heard ?? (isChip ? there : null) ?? mode;
}

function addressIn(text: string): number | null {
  const [, digits] = /(?<!#)\$([0-9A-F]+)/.exec(text) ?? [];
  return digits === undefined ? null : parseInt(digits, 16);
}

function explainOperand(machine: Machine, at: number, ran?: Ran): Explanation | null {
  const { line, isGone } = lineAt(machine, at, ran);
  // What it would use now is no longer what it used.
  const canSay = machine.lookingAt === null && !isGone;
  const { address, mode, there } = operandOf(machine, line);
  const entry = operandEntry(machine, line);
  if (!entry) return null;
  if (entry !== mode) {
    const about = explain(machine, { kind: "entry", id: entry.id, at: address ?? undefined });
    if (!about) return null;
    const now = about.value === null ? nowOf(machine, canSay && entry === there ? operandNow(machine, at, line.text) : []) : about.now;
    return { ...about, now, links: nearer([mode, there === entry ? null : there], about.links) };
  }
  const about = from(entry.id, nowOf(machine, canSay ? operandNow(machine, at, line.text) : []));
  return about && { ...about, links: nearer([there], about.links) };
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
  if (address === null || JUMPS.test(text)) return [];
  return [holds(machine, address)];
}

/** `raider_spot, at 0049, holds 04`. */
function holds({ computer, names }: Machine, address: number): string {
  const name = names.at(address);
  const value = computer.peek(address);
  return `${name ? `${name}, at ${hex4(address)},` : hex4(address)} holds ${decimal(value)}`;
}

function explainByte(machine: Machine, address: number): Explanation | null {
  const entry = entryAt(machine, address);
  if (!entry) return null;
  const heard = heardAt(machine, address);
  const register = entry.bits.length > 0 ? registerAt(machine, address, entry.bits) : null;
  const says = [
    ...(register ? [...saysOf(address, register), ...colorOf(entry, register.value), ...ledTo(machine, address)] : [holds(machine, address)]),
    ...bankOf(machine, address),
    ...(entry.id === "memory/stack" || entry.id === "c64/0001" ? entryNow(machine, entry) : []),
  ];
  const about = from(entry.id, nowOf(machine, says), register?.bits ?? null);
  return about && { ...about, links: nearer([heard === entry ? null : heard], about.links, address) };
}

/** How many of a variable's bytes there is room to say. */
const MOST_BYTES = 8;

/** What a name stands for: a routine, a variable, or a table in the program. */
function explainName(machine: Machine, address: number, bank: number | null = null, asked = ""): Explanation | null {
  const { names, computer } = machine;
  const label = names.label(address, bank, asked);
  if (!label) return explainByte(machine, address);
  const { name } = label;
  if (!names.isShowing({ address, bank })) {
    return from(label.code ? "idea/routine" : "idea/code", { title: name, says: [`It is at ${hex4(address)}, in bank ${bank}`] });
  }
  const isRoutine = label.code ?? false;
  // Outside the program, nothing says where it ends.
  const routine = isRoutine ? names.routineAt(address) : null;
  const isInside = routine !== null && routine.first !== address;
  const size = !isRoutine ? (label.size ?? names.sizeOf(address)) : routine && !isInside ? routine.last + 1 - address : 1;
  const says = [
    isInside ? `It is at ${hex4(address)}, in ${names.at(routine.first)}`
    : size === 1 ? `It is at ${hex4(address)}` : `It is ${size.toLocaleString("en")} bytes from ${hex4(address)}`,
  ];
  if (!isRoutine && machine.readable) {
    const bytes = computer.peekRange(address, Math.min(size, MOST_BYTES, 0x10000 - address));
    says.push(`It holds ${bytes.length === 1 ? decimal(bytes[0]) : Array.from(bytes, hex2).join(" ")}${size > bytes.length ? " and more" : ""}`);
  }
  const about = from(isRoutine ? "idea/routine" : names.inProgram(address) ? "idea/code" : "idea/variable", { title: name, says });
  return about && { ...about, links: nearer([isRoutine ? null : entryAt(machine, address)], about.links) };
}

/** Which bank an address is in, if there are several. */
function bankOf({ nes }: Machine, address: number): string[] {
  const window = nes?.programWindows().find(({ start, size }) => start <= address && address < start + size);
  if (!nes || !window) return [];
  const count = Math.ceil(nes.chipSizes[window.chip] / window.size);
  return count > 1 ? [`It is in bank ${window.bank} of 0 to ${count - 1}`] : [];
}

/** What an entry's subject is up to, besides what it holds. */
function entryNow(machine: Machine, { id, places, bits }: Entry, at = places[0]?.first): string[] {
  const { computer, nes } = machine;
  // As the registers and the flags on the page are.
  const says = describeNow(id, machine.look.cpu);
  if (says !== null) return [says];
  if (id === "nes/bank") return bankNow(machine, null);
  if (id === "nes/screens" && nes) return [describeScreens(nes)];
  if (id === "memory/vectors") {
    const [nmi, reset, irq] = [0xfffa, 0xfffc, 0xfffe].map((at) => hex4(computer.peek(at) | (computer.peek(at + 1) << 8)));
    return [`An NMI goes to ${nmi}, a reset to ${reset}, and an IRQ to ${irq}`];
  }
  if (nes) return places.some(({ area }) => area === nes.boardName) && id.startsWith("board/") ? describeBoard(nes).slice(1).map(({ name, text }) => `${name} ${text}`) : [];
  if (id === "c64/processor-port" || id === "c64/0001") {
    const [first, second, third] = [0xa000, 0xd000, 0xe000].map((at) => {
      const area = areaAt(machine, at);
      return area === "RAM" ? area : `the ${area.replace(/^[VCST](?=[a-z])/, (letter) => letter.toLowerCase())}`;
    });
    return [`A000 leads to ${first}, D000 to ${second} and E000 to ${third}`];
  }
  const [area] = places.filter((it) => it.computer === "c64").map(({ area }) => area);
  if (!area) return [];
  const isThere = computer.regions().some(({ name }) => name === area);
  if (area === "Character ROM" && !isThere && areaAt(machine, 0xd000) !== "RAM") {
    return ["The chips are in front of it, so the processor sees their registers here"];
  }
  // These are what a program can switch off.
  if (area.endsWith("ROM")) return [isThere ? "The processor sees it here" : "The program has switched it off, so the processor sees memory here"];
  return isThere || bits.length === 0 ? [] : [`The program has switched the chips off here, so ${hex4(at)} is something else`];
}

/** Which bank is where. */
function bankNow({ nes }: Machine, subject: Extract<Subject, { kind: "bank" }> | null): string[] {
  if (!nes) return [];
  const chip = subject?.chip ?? "ProgramRom";
  const windows = viewsOf(nes).flatMap(({ who, sees, windows }) => windows.map((it) => ({ ...it, seen: `${who} ${sees}` }))).filter((it) => it.chip === chip);
  // Another cartridge may have come since, without that chip.
  if (windows.length === 0) return [];
  const count = Math.ceil(nes.chipSizes[chip] / windows[0].size);
  const about = windows.filter(({ start, offset, size }) =>
    start === (subject?.start ?? start) && offset / size === (subject?.number ?? offset / size),
  );
  if (about.length === 0) return [`Bank ${subject!.number} of 0 to ${count - 1} isn't in view`];
  return about.map(({ start, bank, fixed, seen }) => `${seen} bank ${bank} of 0 to ${count - 1} at ${hex4(start)}${fixed && count > 1 ? ", which always stays" : ""}`);
}
