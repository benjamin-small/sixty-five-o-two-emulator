import { C64 } from "emu6502-wasm";
import { bankOf, whereItReads } from "./chips";
import type { Computer } from "./computers";
import { DATA } from "./listing";
import type { Layout } from "./listing";
import type { Machine } from "./machine.svelte";

/** What a part of memory can hold, in the order the key lists them. */
export const HOLDS = ["code", "data", "variables", "stack", "screen", "used", "chips", "rom", "nothing"] as const;
export type Holds = (typeof HOLDS)[number];

export const TITLES: Record<Holds, string> = {
  code: "Code", data: "Data", variables: "Variables", stack: "Stack", screen: "Screen",
  used: "Used", chips: "Chips", rom: "ROM", nothing: "Nothing",
};

/** The entry about each. */
export const EXPLAINED: Partial<Record<Holds, string>> = {
  code: "idea/code", data: "idea/code", variables: "idea/variable", stack: "memory/stack", screen: "c64/screen-memory",
  used: "memory/plain", chips: "idea/chip-register", rom: "idea/rom",
};

/** How many parts the strip has, and how many bytes are in each. */
export const PARTS = 1024;
export const PART = 0x10000 / PARTS;

/** What the names of areas of memory say about what is in them. */
const AREAS: [RegExp, Holds][] = [
  [/ROM$/, "rom"],
  [/^Stack$/, "stack"],
  [/chip(?!'s own memory)|^Color memory$|^Sound, sprites and controllers$|^Processor port$|^Expansion$/, "chips"],
  [/^(Nothing in this cartridge|Cartridge memory switched off|The same memory again)$/, "nothing"],
];

/** What an area is for, going by its name alone. Undefined for memory that a program can use as it likes. */
export const usuallyHolds = (area: string): Holds | undefined => AREAS.find(([pattern]) => pattern.test(area))?.[1];

/** Where two things share a part, the one that is harder to find elsewhere shows. */
const RANK: Holds[] = ["nothing", "used", "rom", "chips", "stack", "data", "variables", "screen", "code"];

/** Some memory that a C64's video chip draws from. */
interface Picture {
  start: number;
  size: number;
}

/** Where it draws from now: 40 by 25 characters, and a bitmap if it shows one. */
function picturesNow({ vic, cia2 }: C64): Picture[] {
  const { screen, dots, isBitmap } = whereItReads(vic, bankOf(cia2));
  return [{ start: screen, size: 1000 }, ...(isBitmap ? [{ start: dots, size: 8000 }] : [])];
}

/** How long after it was last shown something still counts as the screen, in frames. */
const RECENT = 250;

/**
 * Where a C64's screens are. A program can draw on one while it shows another and then swap
 * them, many times a second, so this keeps those it has seen lately.
 */
export class Screens {
  /** Which frame each was last seen in. */
  #seen = new Map<number, Picture & { frame: number }>();

  /** Have a look, and return all of them. */
  see(computer: Computer): Picture[] {
    if (!(computer instanceof C64)) return [];
    const { frame } = computer.vic;
    for (const [start, seen] of this.#seen) {
      // It is later than now if someone went back.
      if (seen.frame > frame || frame - seen.frame > RECENT) this.#seen.delete(start);
    }
    for (const picture of picturesNow(computer)) this.#seen.set(picture.start, { ...picture, frame });
    return [...this.#seen.values()];
  }
}

/** What each part of memory holds now, as places in `HOLDS`. */
export function whatIsWhere(
  { computer, names }: Machine, { kinds }: Layout, screens = new Screens().see(computer),
): Uint8Array {
  const memory = computer.peekRange(0, 0x10000);
  const ranks = new Uint8Array(PARTS);
  const add = (address: number, rank: number) => {
    const part = Math.floor(address / PART);
    if (ranks[part] < rank) ranks[part] = rank;
  };
  const rank = (holds: Holds) => RANK.indexOf(holds);
  const [used, code, data, variable] = (["used", "code", "data", "variables"] as const).map(rank);
  for (const { name, start, end } of computer.regions()) {
    const area = usuallyHolds(name);
    for (let address = start; address <= end; address++) {
      if (area) add(address, rank(area));
      else if (kinds[address] !== DATA) add(address, code);
      else if (memory[address] !== 0) add(address, names.inProgram(address) ? data : used);
    }
  }
  for (const { address, size } of names.variables()) {
    // The chips have names too, but say more as what they are.
    for (let at = address; at < Math.min(address + size, 0x10000); at++) {
      if (ranks[Math.floor(at / PART)] <= used) add(at, variable);
    }
  }
  for (const { start, size } of screens) {
    for (let at = start; at < start + size; at++) add(at, rank("screen"));
  }
  return ranks.map((rank) => HOLDS.indexOf(RANK[rank]));
}

/** Parts next to each other that hold the same. */
export interface Stretch {
  holds: Holds;
  start: number;
  /** Its last address. */
  end: number;
}

export function stretches(parts: Uint8Array): Stretch[] {
  const found: Stretch[] = [];
  parts.forEach((kind, part) => {
    const last = found.at(-1);
    const end = (part + 1) * PART - 1;
    if (last?.holds === HOLDS[kind]) last.end = end;
    else found.push({ holds: HOLDS[kind], start: part * PART, end });
  });
  return found;
}

/** The same in words, for those who can't see it. */
export function describeStretches(list: Stretch[]): string {
  return HOLDS.filter((holds) => holds !== "nothing").flatMap((holds) => {
    const of = list.filter((it) => it.holds === holds);
    if (of.length === 0) return [];
    const bytes = of.reduce((sum, { start, end }) => sum + end + 1 - start, 0);
    const size = bytes < 1024 ? `${bytes} bytes` : `${Math.round(bytes / 1024)} KB`;
    return `${TITLES[holds]}: ${size} from ${of[0].start.toString(16).toUpperCase().padStart(4, "0")}.`;
  }).join(" ");
}
