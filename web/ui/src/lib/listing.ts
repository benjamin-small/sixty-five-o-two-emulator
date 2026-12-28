import type { C64, Line } from "emu6502-wasm";
import type { Names } from "./names";

export interface ListingLine {
  address: number;
  /** The routine that starts here, or nothing. */
  label: string;
  bytes: Uint8Array;
  /** The instruction, with names in place of addresses where there are any. */
  text: string;
}

const LONGEST_INSTRUCTION = 3;
/** How many extra bytes to read first, to fall into step. */
const RUN_UP = 24;

/**
 * The instructions around one address. Keeps starting at `previous`, if given,
 * for as long as the address is still in view, so the list doesn't jump about.
 */
export function listing(
  c64: C64,
  names: Names,
  at: number,
  rows: number,
  previous: number | null,
): ListingLine[] {
  const has = (lines: Line[]) => lines.some(({ address }) => address === at);
  let lines = previous === null ? [] : c64.disassemble(previous, rows);
  if (!has(lines)) lines = c64.disassemble(startBefore(c64, names, at, Math.floor(rows / 2)), rows);
  return lines.map((line) => named(line, names));
}

/** An instruction with its label, and names in place of addresses. */
export function named({ address, bytes, text }: Line, names: Names): ListingLine {
  return {
    address,
    label: names.at(address),
    bytes,
    text: names.inProgram(address) ? withNames(text, names) : text,
  };
}

/**
 * Where to start so that `at` comes a few lines down. Instructions vary in
 * length and can only be read forwards, so a wrong start reads nonsense. The
 * start of a routine is always right. Failing that, reading from too early
 * usually falls into step before long, and nonsense tends to look like
 * undocumented instructions, so take the reading with the fewest.
 */
function startBefore(c64: C64, names: Names, at: number, lines: number): number {
  const furthest = Math.max(0, at - lines * LONGEST_INSTRUCTION);
  const read = (start: number) => {
    const all = c64.disassemble(start, at - start + 1);
    const found = all.findIndex(({ address }) => address === at);
    return found < 0 ? null : all.slice(0, found + 1);
  };

  const firstOf = (all: Line[]) => all[Math.max(0, all.length - 1 - lines)].address;

  // From the routine that holds the first line wanted, or a later one if data
  // sits between them.
  const routines = [names.routineStart(furthest)];
  for (let address = furthest + 1; address <= at; address++) if (names.at(address)) routines.push(address);
  const starts = routines.filter((start) => start !== null);
  for (const [index, start] of starts.entries()) {
    const found = read(start);
    if (!found) continue;
    // Running through the middle of a later label means this went wrong.
    const met = (label: number) => found.some(({ address }) => address === label);
    if (starts.slice(index).every(met)) return firstOf(found);
  }

  const strange = (all: Line[]) => all.slice(-lines - 1).filter(({ undocumented }) => undocumented).length;
  let best = [c64.disassemble(at, 1)[0]];
  for (let start = Math.max(0, furthest - RUN_UP); start < at; start++) {
    const found = read(start);
    if (found && (best.length === 1 || strange(found) < strange(best))) best = found;
  }
  return firstOf(best);
}

/** `JSR $148D` as `JSR copy_behind`. Leaves plain numbers, `#$8D`, alone. */
function withNames(text: string, names: Names): string {
  if (text.startsWith(".")) return text;
  return text.replace(/(?<!#)\$([0-9A-F]+)/, (digits, hex) => names.at(parseInt(hex, 16)) || digits);
}
