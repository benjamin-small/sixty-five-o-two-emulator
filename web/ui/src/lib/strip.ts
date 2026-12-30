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

/** How many parts the strip has, and how many bytes are in each. */
export const PARTS = 1024;
export const PART = 0x10000 / PARTS;

/** What the names of areas of memory say about what is in them. */
const AREAS: [RegExp, Holds][] = [
  [/ROM$/, "rom"],
  [/^Stack$/, "stack"],
  [/^Screen memory$/, "screen"],
  [/chip|^Color memory$|^Sound and controllers$|^Processor port$|^Expansion$/, "chips"],
  [/^(Nothing|The same memory again)$/, "nothing"],
];

/** Where two things share a part, the one that is harder to find elsewhere shows. */
const RANK: Holds[] = ["nothing", "used", "rom", "chips", "screen", "stack", "data", "variables", "code"];

/** What each part of memory holds now, as places in `HOLDS`. */
export function whatIsWhere({ computer, names }: Machine, { kinds }: Layout): Uint8Array {
  const memory = computer.peekRange(0, 0x10000);
  const ranks = new Uint8Array(PARTS);
  const add = (address: number, rank: number) => {
    const part = Math.floor(address / PART);
    if (ranks[part] < rank) ranks[part] = rank;
  };
  const rank = (holds: Holds) => RANK.indexOf(holds);
  const [used, code, data, variable] = (["used", "code", "data", "variables"] as const).map(rank);
  for (const { name, start, end } of computer.regions()) {
    const area = AREAS.find(([pattern]) => pattern.test(name))?.[1];
    for (let address = start; address <= end; address++) {
      if (area) add(address, rank(area));
      else if (kinds[address] !== DATA) add(address, code);
      else if (memory[address] !== 0) add(address, names.inProgram(address) ? data : used);
    }
  }
  for (const { address, size } of names.variables()) {
    // The screen and the chips have names too, but say more as what they are.
    for (let at = address; at < Math.min(address + size, 0x10000); at++) {
      if (ranks[Math.floor(at / PART)] <= used) add(at, variable);
    }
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
