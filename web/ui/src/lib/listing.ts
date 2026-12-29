import { C64, type Line } from "emu6502-wasm";
import type { Computer } from "./computers";
import type { Names } from "./names";

export interface ListingLine {
  address: number;
  /** What starts here, or nothing. */
  label: string;
  bytes: Uint8Array;
  /** The instruction, with names in place of addresses where there are any. */
  text: string;
}

/** A line of the code panel: an instruction, or up to eight bytes of data. */
export interface Row extends ListingLine {
  /** For data, `text` is its characters. */
  isCode: boolean;
  /** The address the instruction names, if it does. */
  target: number | null;
}

/** What `findCode` calls the first byte of an instruction, and data. */
const START = 1;
export const DATA = 0;

const ALL = 0x10000;
/** How many bytes of data go on a row. */
const ACROSS = 8;
const PAGE = 0x100;

/** Where each row of the code panel begins, for all of memory. */
export class Layout {
  /** The first address of each row. */
  readonly starts: Uint16Array;
  /** The banks it is for. */
  readonly banks: string;

  constructor(readonly kinds: Uint8Array, readonly names: Names) {
    this.banks = names.banks;
    const starts = new Uint16Array(ALL);
    let rows = 0;
    for (let address = 0; address < ALL; ) {
      starts[rows++] = address;
      if (kinds[address] === START) {
        do address++;
        while (address < ALL && kinds[address] !== START && kinds[address] !== DATA);
        continue;
      }
      // A name starts a new row, so that it can stand beside its bytes. So does
      // a multiple of $100, to get back to round numbers.
      const end = Math.min(address + ACROSS, address - (address % PAGE) + PAGE);
      do address++;
      while (address < end && kinds[address] !== START && !names.at(address));
    }
    this.starts = starts.slice(0, rows);
  }

  get rows(): number {
    return this.starts.length;
  }

  /** The row an address is on. */
  rowOf(address: number): number {
    let [low, high] = [0, this.rows];
    while (low < high) {
      const middle = (low + high) >> 1;
      if (this.starts[middle] <= address) low = middle + 1;
      else high = middle;
    }
    return low - 1;
  }

  read(computer: Computer, row: number): Row {
    const address = this.starts[row];
    if (this.kinds[address] === START) {
      const line = computer.disassemble(address, 1)[0];
      return { ...named(line, this.names), isCode: true, target: targetOf(line) };
    }
    const next = row + 1 < this.rows ? this.starts[row + 1] : ALL;
    const bytes = computer.peekRange(address, next - address);
    const text = Array.from(bytes, computer instanceof C64 ? character : plainCharacter).join("");
    return { address, label: this.names.at(address), bytes, text, isCode: false, target: null };
  }
}

/** Lay out memory as it is now. The same as `last`, if nothing has moved. */
export function layOut(computer: Computer, names: Names, last?: Layout): Layout {
  const kinds = computer.findCode();
  const same = last?.names === names && last.banks === names.banks && last.kinds.every((kind, address) => kind === kinds[address]);
  return same ? last! : new Layout(kinds, names);
}

/**
 * A byte as a character. The C64 has two ways to number letters, one for
 * printing and one for the screen, and memory doesn't say which it uses. They
 * hardly overlap, so show both.
 */
export function character(byte: number): string {
  const LETTERS = 26;
  if (byte >= 1 && byte <= LETTERS) return String.fromCharCode(0x40 + byte);
  return plainCharacter(byte);
}

/** The NES has no letters of its own. Where it has text, this is a common way. */
const plainCharacter = (byte: number) => (byte >= 0x20 && byte < 0x7f ? String.fromCharCode(byte) : "·");

/** An instruction with its label, and names in place of addresses. */
export function named({ address, bytes, text }: Line, names: Names): ListingLine {
  return {
    address,
    label: names.at(address),
    bytes,
    text: names.inProgram(address) ? withNames(text, names) : text,
  };
}

/** An address in an instruction. Plain numbers, `#$8D`, aren't one. */
const ADDRESS = /(?<!#)\$([0-9A-F]+)/;

function targetOf({ text }: Line): number | null {
  const digits = ADDRESS.exec(text)?.[1];
  return digits === undefined ? null : parseInt(digits, 16);
}

/** `JSR $148D` as `JSR copy_behind`. */
function withNames(text: string, names: Names): string {
  return text.replace(ADDRESS, (digits, hex) => names.at(parseInt(hex, 16)) || digits);
}
