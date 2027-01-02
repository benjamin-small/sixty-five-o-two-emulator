import type { CodeLine, Pc } from "emu6502-wasm-pc";
import { DATA, START, type Row } from "./listing";
import type { Listing } from "./panels";

/** How many rows to have before and after the place someone looks at. */
const BEFORE = 200;
const AFTER = 400;
/** With fewer than this left on one side, it moves on. */
const MARGIN = 60;
const SEGMENT = 0x10000;

/** What `PcListing` goes by. */
interface Place {
  address: number;
  segment: number;
  /** Where instructions are known to start. */
  known: number[];
}

/**
 * The code around one place. A PC has too much memory to lay out all of it, and nothing in
 * there says where an instruction starts. So this is a window that moves along with whoever
 * reads, and what it has before the first place that is known is a guess.
 */
export class PcListing implements Listing {
  readonly starts: number[];
  readonly lines: number[];
  readonly kinds: { [address: number]: number } = {};
  readonly segment: number;
  readonly note: string;
  /** Whether someone could have read it, as the PC wasn't running. */
  wasRead = false;
  #rows: CodeLine[];
  #bytes: Uint8Array;
  #first: number;

  constructor(pc: Pc, { address, segment, known }: Place, note = "") {
    this.segment = segment;
    this.note = note;
    this.#rows = pc.codeAround(address, BEFORE, AFTER, segment, Uint32Array.from(known));
    this.starts = this.#rows.map((row) => row.address);
    this.lines = this.#rows.map((_, index) => index);
    for (const { address, is_code } of this.#rows) this.kinds[address] = is_code ? START : DATA;
    this.#first = this.starts[0];
    this.#bytes = pc.peekRange(this.#first, this.#end - this.#first);
  }

  /** The address after the last. */
  get #end(): number {
    const last = this.#rows.at(-1)!;
    return last.address + last.bytes.length;
  }

  get rows(): number {
    return this.#rows.length;
  }

  isName(): boolean {
    return false;
  }

  rowOf(address: number): number {
    let [low, high] = [0, this.rows];
    while (low < high) {
      const middle = (low + high) >> 1;
      if (this.starts[middle] <= address) low = middle + 1;
      else high = middle;
    }
    return Math.max(low - 1, 0);
  }

  has(address: number): boolean {
    return this.#first <= address && address < this.#end;
  }

  read(row: number, characterOf: (byte: number) => string): Row {
    const { address, bytes, text, is_code, target } = this.#rows[row];
    return {
      address, bytes, target, label: "", comment: "", isName: false, isCode: is_code,
      text: is_code ? text : Array.from(bytes, characterOf).join(""),
    };
  }

  /** Whether it is still right for a place: that is well inside it, and no byte or start has moved. */
  suits(pc: Pc, { address, segment, known }: Place): boolean {
    if (segment !== this.segment || !this.has(address) || this.isWrong(known)) return false;
    const row = this.rowOf(address);
    if (this.starts[row] !== address) return false;
    const start = segment * 16;
    const hasBefore = row >= MARGIN || this.#first === start;
    const hasAfter = this.rows - row >= MARGIN || this.#end === start + SEGMENT;
    return hasBefore && hasAfter && pc.peekRange(this.#first, this.#bytes.length).every((byte, index) => byte === this.#bytes[index]);
  }

  /** Whether an instruction starts where this has the middle of another. */
  isWrong(known: number[]): boolean {
    return known.some((address) => this.has(address) && this.kinds[address] === undefined);
  }
}

const CORRECTED = "Some of this was read from the wrong byte before, as nothing in memory says where an instruction starts. Now one has run, so it is right.";

/** The code around a place: the same as `last` if that still suits. */
export function layOutPc(pc: Pc, place: Place, last: Listing | undefined, isPaused: boolean): PcListing {
  const before = last instanceof PcListing && last.segment === place.segment ? last : null;
  const listing = before?.suits(pc, place) ? before : new PcListing(pc, place, isPaused && before?.wasRead && before.isWrong(place.known) ? CORRECTED : "");
  listing.wasRead ||= isPaused;
  return listing;
}
