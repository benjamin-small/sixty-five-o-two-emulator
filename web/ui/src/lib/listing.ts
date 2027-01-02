import { C64, type Line } from "emu6502-wasm";
import type { Computer } from "./computers";
import { hex2 } from "./hex";
import type { Names } from "./names";
import type { Listing } from "./panels";

export interface ListingLine {
  address: number;
  /** What starts here, or nothing. */
  label: string;
  bytes: Uint8Array;
  /** The instruction, with names in place of addresses where there are any. */
  text: string;
}

/** A line of the code panel: a name, an instruction, or up to eight bytes of data. */
export interface Row extends ListingLine {
  /** Whether this is only the name of what is on the next row. */
  isName: boolean;
  /** For data, `text` is its characters. */
  isCode: boolean;
  /** The address the instruction names, if it does. */
  target: number | null;
  /** What someone wrote about it. */
  comment: string;
}

/** What `findCode` calls the first byte of an instruction, and data. */
export const START = 1;
export const DATA = 0;

const ALL = 0x10000;
/** How many bytes of data go on a row. */
const ACROSS = 8;
const PAGE = 0x100;

/** Where each row of the code panel begins, for all of memory. */
export class Layout implements Listing {
  /** The first address of each row. A name's row has that of the row it is for. */
  readonly starts: Uint16Array;
  /** How many rows before each one aren't names. */
  readonly lines: Uint32Array;
  /** The banks it is for. */
  readonly banks: string;
  readonly note = "";
  /** It is all of memory. */
  has = () => true;
  /** Where the jumps and branches in it go. Up to date after each `layOut`. */
  jumpedTo = new Set<number>();

  constructor(readonly kinds: Uint8Array, readonly names: Names) {
    this.banks = names.banks;
    const starts: number[] = [];
    const lines: number[] = [];
    let count = 0;
    for (let address = 0; address < ALL; ) {
      if (names.at(address)) {
        starts.push(address);
        lines.push(count);
      }
      starts.push(address);
      lines.push(count++);
      if (kinds[address] === START) {
        do address++;
        while (address < ALL && kinds[address] !== START && kinds[address] !== DATA);
        continue;
      }
      // A name or a comment starts a new row, so that it can stand beside its bytes. So does
      // a multiple of $100, to get back to round numbers.
      const end = Math.min(address + ACROSS, address - (address % PAGE) + PAGE);
      do address++;
      while (address < end && kinds[address] !== START && !names.at(address) && !names.comment(address));
    }
    this.starts = Uint16Array.from(starts);
    this.lines = Uint32Array.from(lines);
  }

  get rows(): number {
    return this.starts.length;
  }

  /** Whether a row is only the name of what is on the next. */
  isName(row: number): boolean {
    return this.starts[row] === this.starts[row + 1];
  }

  /** The row an address is on, which is never a name's. */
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
    if (this.isName(row)) {
      const label = this.names.at(address);
      return { address, label, bytes: new Uint8Array(), text: "", isName: true, isCode: false, target: null, comment: "" };
    }
    const comment = this.names.comment(address);
    if (this.kinds[address] === START) {
      const line = computer.disassemble(address, 1)[0];
      return { ...named(line, this.names), isName: false, isCode: true, target: targetOf(line), comment };
    }
    const next = row + 1 < this.rows ? this.starts[row + 1] : ALL;
    const bytes = computer.peekRange(address, next - address);
    const text = Array.from(bytes, characterOf(computer)).join("");
    return { address, label: this.names.at(address), bytes, text, isName: false, isCode: false, target: null, comment };
  }
}

/** Lay out memory as it is now. The same as `last`, if nothing has moved. */
export function layOut(computer: Computer, names: Names, last?: Layout): Layout {
  const kinds = computer.findCode();
  const same = last?.names === names && last.banks === names.banks && last.kinds.every((kind, address) => kind === kinds[address]);
  const layout = same ? last! : new Layout(kinds, names);
  layout.jumpedTo = findJumps(computer.peekRange(0, ALL), kinds);
  return layout;
}

const JSR = 0x20;
const JMP = 0x4c;

/** Every address that an instruction names to go on from. */
function findJumps(memory: Uint8Array, kinds: Uint8Array): Set<number> {
  const found = new Set<number>();
  // This happens several times a second, for all of memory.
  for (let address = 0; address < ALL; address++) {
    if (kinds[address] !== START) continue;
    const opcode = memory[address];
    const low = memory[(address + 1) % ALL];
    // Branches say how far to go, up to 128 back or 127 on, from the instruction below.
    if ((opcode & 0x1f) === 0x10) found.add((address + 2 + ((low ^ 0x80) - 0x80) + ALL) % ALL);
    else if (opcode === JSR || opcode === JMP) found.add(low | (memory[(address + 2) % ALL] << 8));
  }
  return found;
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

/** How a computer's bytes read as characters. */
export const characterOf = (computer: Computer) => (byte: number) => (computer instanceof C64 ? character : plainCharacter)(byte);

/** An instruction with its label, and names in place of addresses. */
export function named({ address, bytes, text }: Line, names: Names): ListingLine {
  return {
    address,
    label: names.at(address),
    bytes,
    text: withNames(text, names, names.inProgram(address)),
  };
}

/** An address in an instruction. Plain numbers, `#$8D`, aren't one. */
const ADDRESS = /(?<!#)\$([0-9A-F]+)/;

/** The address that an instruction names, if it does. */
export function targetOf({ text }: Line): number | null {
  const digits = ADDRESS.exec(text)?.[1];
  return digits === undefined ? null : parseInt(digits, 16);
}

/** `JSR $148D` as `JSR copy_behind`. Other programs don't use this one's variables, but what someone names is so everywhere. */
function withNames(text: string, names: Names, isOurs: boolean): string {
  return text.replace(ADDRESS, (digits, hex) => {
    const address = parseInt(hex, 16);
    return (isOurs || names.isOwn(address)) && names.at(address) ? names.at(address) : digits;
  });
}

/** Which flag each branch looks at, and what that has to be for it to jump. */
export const BRANCHES: Record<string, [flag: string, value: number]> = {
  BPL: ["N", 0], BMI: ["N", 1], BVC: ["V", 0], BVS: ["V", 1], BCC: ["C", 0], BCS: ["C", 1], BNE: ["Z", 0], BEQ: ["Z", 1],
};

/** Instructions that can make the program go on somewhere else. */
const FLOW = /^(JMP|JSR|RTS|RTI|BRK|BPL|BMI|BVC|BVS|BCC|BCS|BNE|BEQ)/;
const STORES = /^(STA|STX|STY|SAX|SHA|SHX|SHY|TAS)/;
const COMPARES = /^(CMP|CPX|CPY)/;

/** What part of an instruction is, for its color. Punctuation and most mnemonics are plain. */
export type Kind = "" | "flow" | "number" | "routine" | "variable" | "place";

/** Part of an instruction that has one color. */
export interface Part {
  text: string;
  kind: Kind;
}

/** Cut an instruction into parts that each have one color. The first is the mnemonic. */
export function colored(text: string): Part[] {
  const flow = FLOW.test(text);
  const parts: Part[] = [{ text: text.slice(0, 3), kind: flow ? "flow" : "" }];
  const [, before, what, after] = /^(\s*\(?)(#?\$[0-9A-F]+|[A-Za-z_@.][\w@.]+)(.*)$/.exec(text.slice(3)) ?? [];
  if (what === undefined) return text.length > 3 ? [...parts, { text: text.slice(3), kind: "" }] : parts;
  const kind = what.startsWith("#") ? "number" : what.startsWith("$") ? "place" : flow ? "routine" : "variable";
  parts.push({ text: before, kind: "" }, { text: what, kind });
  if (after) parts.push({ text: after, kind: "" });
  return parts;
}

/** What a branch asks straight after a comparison. */
const COMPARED: Record<string, string> = { BCC: "less", BCS: "not less", BEQ: "equal", BNE: "not equal" };

/**
 * Something worth knowing about an instruction, if it is certain: a number in decimal,
 * the value of a variable, or what a branch goes by. `before` is the row above.
 */
export function noteFor(row: Row, before: Row | null, computer: Computer, { jumpedTo }: Pick<Layout, "jumpedTo">): string {
  if (!row.isCode) return "";
  const [, number] = /#\$([0-9A-F]+)/.exec(row.text) ?? [];
  if (number !== undefined) {
    const value = parseInt(number, 16);
    return value > 9 ? `${value}` : "";
  }
  const name = row.text.slice(0, 3);
  if (name in BRANCHES) {
    const [flag, value] = BRANCHES[name];
    // What comes from elsewhere didn't compare. A name says that something may.
    const isAfter = before?.isCode && COMPARES.test(before.text) && !jumpedTo.has(row.address);
    const compared = isAfter ? COMPARED[name] : undefined;
    return compared ? `if ${compared}, ${flag} = ${value}` : `if ${flag} = ${value}`;
  }
  // What it is about to write over says little, and with X or Y it is another byte.
  if (row.target === null || FLOW.test(row.text) || STORES.test(row.text) || /[,(]/.test(row.text)) return "";
  return `= $${hex2(computer.peek(row.target))}`;
}

/**
 * Which byte the instruction the processor is at will use, if it adds X or Y to an address:
 * `raider_spot+2 = $04`. Nothing for other instructions.
 */
export function describeItem(computer: Computer, names: Names): string {
  const { cpu } = computer;
  const at = computer.nextInstruction();
  if (at === undefined) return "";
  const line = computer.disassemble(at, 1)[0];
  const [, digits, index] = /^\*?\w{3} \$([0-9A-F]+),([XY])$/.exec(line.text) ?? [];
  if (digits === undefined) return "";
  const added = index === "X" ? cpu.x : cpu.y;
  const start = parseInt(digits, 16);
  // On the zero page it goes around, back to 0000.
  const address = digits.length === 2 ? (start + added) & 0xff : (start + added) & 0xffff;
  return `${names.at(start) || `$${digits}`}+${added.toString(16).toUpperCase()} = $${hex2(computer.peek(address))}`;
}

/** An arrow beside the code, from a jump or branch to where it goes. */
export interface Arrow {
  from: number;
  to: number;
  /** How far from the code it is drawn. Shorter ones are nearer. */
  lane: number;
}

const jumps = (text: string) => /^(B..|JMP) [^(]/.test(text) && !text.startsWith("BIT");

/**
 * Arrows for those of the rows that jump to another. `first` is the row number of the first,
 * and `isJump` tells by an instruction's text whether it may go on somewhere else for good.
 */
export function arrowsFor(rows: Row[], first: number, layout: Pick<Listing, "rowOf" | "starts">, isJump = jumps): Arrow[] {
  const arrows = rows.flatMap(({ isCode, text, target }, index) => {
    if (!isCode || target === null || !isJump(text)) return [];
    const to = layout.rowOf(target);
    // Not into the middle of something, and not to itself.
    if (to < first || to >= first + rows.length || layout.starts[to] !== target || to === first + index) return [];
    return [{ from: first + index, to, lane: 0 }];
  });
  const length = ({ from, to }: Arrow) => Math.abs(to - from);
  const placed: Arrow[] = [];
  for (const arrow of arrows.sort((one, other) => length(one) - length(other))) {
    const [top, bottom] = ends(arrow);
    const crosses = (other: Arrow) => {
      const [start, end] = ends(other);
      // Several can come to one place on the same line.
      return other.to === arrow.to ? false : start <= bottom && top <= end;
    };
    while (placed.some((other) => other.lane === arrow.lane && crosses(other))) arrow.lane++;
    placed.push(arrow);
  }
  return placed;
}

const ends = ({ from, to }: Arrow) => [Math.min(from, to), Math.max(from, to)];
