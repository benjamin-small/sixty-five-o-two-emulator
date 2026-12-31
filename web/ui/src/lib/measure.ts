import { C64 } from "emu6502-wasm";
import { FLAG_LETTERS, plural } from "./ahead";

/** What an instruction costs and changes, found out by running it. */
export interface Measured {
  bytes: number;
  /** The fewest cycles, and the most. */
  cycles: [number, number];
  /** If it is a branch that jumps, but stays in its page. */
  jumps: number | null;
  /** The flags that it can change. */
  flags: string[];
}

// In a C64 of its own, that nothing else sees.
const HERE = 0x20f0;
const POINTER = 0xf0;
const VALUES = [0x00, 0x01, 0x7f, 0x80, 0xff];
const known = new Map<number, Measured | null>();
let machine: C64 | undefined;

/** Measure an opcode. Null for one that locks up the processor. */
export function measure(opcode: number): Measured | null {
  let measured = known.get(opcode);
  if (measured === undefined) known.set(opcode, (measured = run(opcode)));
  return measured;
}

function run(opcode: number): Measured | null {
  machine ??= new C64({ kernal: null, basic: null, characters: null });
  const c64 = machine;
  // As an address this is 40F0. A branch goes this far on, into the next page.
  const isBranch = (opcode & 0x1f) === 0x10;
  const [low, high] = [POINTER, 0x40];
  const counts = new Set<number>();
  const flags = new Set<string>();
  let bytes = 0;
  const attempt = (operand: number, index: number, a: number, value: number, set: boolean) => {
    c64.jumpTo(HERE);
    [opcode, operand, high].forEach((byte, at) => c64.poke(HERE + at, byte));
    // A pointer to 40F0, wherever X says to look for it, and the value wherever that leads.
    for (const at of [POINTER, (POINTER + index) & 0xff]) [low, high].forEach((byte, half) => c64.poke((at + half) & 0xff, byte));
    for (const at of [0x40f0, 0x40f0 + index]) c64.poke(at, value);
    const all = Object.fromEntries(FLAG_LETTERS.map(([, flag]) => [flag, set]));
    c64.change({ cpu: { a, x: index, y: index, sp: 0x80, flags: all } });
    const ahead = c64.lookAhead();
    if (ahead.cpu.current.stage === "Jammed") return null;
    bytes = ahead.instruction!.bytes.length;
    for (const [letter, flag] of FLAG_LETTERS) if (ahead.cpu.flags[flag] !== set) flags.add(letter);
    const count = ahead.cycles.filter(({ stalled }) => !stalled).length;
    counts.add(count);
    return { count, jumped: ahead.takes_branch };
  };
  for (const index of [0x00, 0x20]) {
    for (const a of VALUES) for (const value of VALUES) for (const set of [false, true]) {
      if (!attempt(isBranch ? 0x20 : low, index, a, value, set)) return null;
    }
  }
  // A short jump, for a branch. One of these jumps.
  const short = [false, true].map((set) => attempt(0x02, 0, 0, 0, set)).find((it) => it?.jumped);
  return {
    bytes,
    cycles: [Math.min(...counts), Math.max(...counts)],
    jumps: short?.count ?? null,
    flags: FLAG_LETTERS.map(([letter]) => letter).filter((letter) => flags.has(letter)),
  };
}

/** The same in words. */
export function describeMeasured(measured: Measured | null): string {
  if (!measured) return "Locks up the processor";
  const { bytes, cycles: [fewest, most], jumps, flags } = measured;
  const cycles = jumps !== null ? `${fewest} cycles, ${jumps} if it jumps, ${most} if that is into another page`
    : most > fewest ? `${fewest} cycles, or ${most} into the next page`
    : plural(fewest, "cycle");
  const changes = flags.length === 0 ? "Changes no flags" : `Can change ${flags.join(", ").replace(/, (\w)$/, " and $1")}`;
  return `${plural(bytes, "byte")}. ${cycles}. ${changes}.`;
}
