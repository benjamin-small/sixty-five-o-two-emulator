import type { Next } from "./ahead";
import type { Range, Stops, When } from "./breakpoints";
import type { Chip } from "./chips";
import type { Explanation, Ran, Subject } from "./explain";
import type { Arrow, Part, Row } from "./listing";
import type { Machine } from "./machine.svelte";
import type { PcMachine } from "./pc.svelte";
import type { Step } from "./trail";

/** How the addresses of a computer read, and how people can write them. Inside the page they are always numbers. */
export interface Addresses {
  /** How many there are. */
  readonly size: number;
  /** The most characters that one takes. */
  readonly width: number;
  /** What the boxes for an address say while they are empty. */
  readonly hint: string;
  /** What someone can type, for those who typed something else. */
  readonly rule: string;
  write(address: number): string;
  /** The same for an address in code, where that reads otherwise. */
  writeCode(address: number): string;
  /** The same for one on the stack. */
  writeStack(address: number): string;
  /** Read a name, an address, or the first and last of several. Throws an `Error` that says what is wrong with it. */
  read(text: string): Range;
}

export interface RegisterShown {
  id: string;
  name: string;
  value: number;
  /** How many hexadecimal digits it has. */
  digits: number;
  /** How many of those, from the left, say nothing just now. */
  quiet: number;
  /** Something about it, where there is room. */
  note: string;
  /** Whether it is different from when the computer last stopped. */
  changed: boolean;
}

export interface FlagShown {
  id: string;
  letter: string;
  name: string;
  on: boolean;
  changed: boolean;
}

/** What is where in a stretch of memory, row by row, as the code panel has it. */
export interface Listing {
  /** The first address of each row. A name's row has that of the row it is for. */
  readonly starts: ArrayLike<number>;
  /** How many rows before each one aren't names. */
  readonly lines: ArrayLike<number>;
  /** What is at an address: the start of an instruction, data, or neither. Nothing for an address that it doesn't have. */
  readonly kinds: { readonly [address: number]: number };
  readonly rows: number;
  isName(row: number): boolean;
  /** The row an address is on, or the nearest, which is never a name's. */
  rowOf(address: number): number;
  /** Whether it goes as far as an address. */
  has(address: number): boolean;
  /** Something to tell people about what they see, or nothing. */
  readonly note: string;
  /** The segment that its addresses count from, where there are segments. */
  readonly segment?: number;
}

/** Somewhere in the code. On a PC the same byte can be in many segments, and it is null for whichever is likely. */
export interface CodePlace {
  address: number;
  segment: number | null;
}

export interface StackRow {
  address: number;
  /** Its bytes, the lowest first. */
  values: string;
  /** Where it goes back to, if a call or an interrupt left this. */
  returnsTo: { address: number; name: string } | null;
  /** What else is known about it, and the entry that explains that. */
  note: string;
  about?: string;
}

export interface RanRow {
  address: number;
  text: string;
  /** What it was before its names, to explain it. */
  ran?: Ran;
}

export interface BreakpointRow {
  name: string;
  /** What it waits for, in words. */
  when: string;
  enabled: boolean;
  hits: number;
  /** Where that is, or null if it can be anywhere. */
  place: { address: number; bank: number | null; isCode: boolean } | null;
}

/** What the last clock cycle did. */
export interface CycleShown {
  did: string;
  value: string;
  way: string;
  address: string;
  why: string;
}

/**
 * What one kind of computer has to say in the panels. The panels are the same for all of them: each
 * asks this, and so knows nothing about processors. A computer without something says so with null.
 */
export interface Panels {
  readonly addresses: Addresses;

  // The processor
  registers(): RegisterShown[];
  flags(): FlagShown[];
  setRegister(id: string, value: number): void;
  flipFlag(id: string): void;
  /** What the next instruction will do. */
  next(): Next;
  /** Whether it goes cycle by cycle, for the line about the last one. */
  readonly hasCycles: boolean;
  lastCycle(): CycleShown | null;
  /** The latest instructions that ran, last one last. */
  ran(count: number): RanRow[];
  /** What is running now, what called that, and so on. */
  calls(): Step[];
  stack(): { rows: StackRow[]; size: string };

  // Where it is
  /** An address, and what it is in. */
  describePlace(address: number): string;
  /** What is at an address, in a few words. */
  describeByte(address: number): string;
  /** Why it paused, or what a long step is waiting for. Empty if there is nothing to say. */
  why(): string;
  /** Why it stopped by itself, when that is all there is to say. */
  stopped(): string;
  /** What to do once it can't go on. */
  readonly stuck: string;
  /** How far the picture is, or nothing if that isn't known. */
  drawing(): string;
  /** How long it has run. */
  time(): string;
  /** When it is, to tell whether it has moved. */
  readonly moment: number;

  // Code
  /** Lay out the code, at least around a place. The same as `last` if nothing has moved. */
  layOut(last: Listing | undefined, place: () => CodePlace): Listing;
  row(listing: Listing, row: number): Row;
  /** The address of a row. */
  writeRow(listing: Listing, address: number): string;
  /** Something worth knowing about a row, if it is certain. `before` is the row above. */
  noteFor(listing: Listing, row: Row, before: Row | null): string;
  /** What the instruction that the processor is at will use, if its text doesn't say. */
  exactly(): string;
  arrows(listing: Listing, rows: Row[], first: number): Arrow[];
  /** An instruction in parts that each have one color. The first is its name. */
  colored(text: string): Part[];
  /** The address that an instruction names, if it does. */
  targetOf(address: number, segment: number | null): CodePlace | null;
  /** How lately an address ran, from 0 to 1. */
  ranLately(address: number): number;
  /** Why an address can't be shown as code, or nothing if it can. */
  whyNoCode(address: number): string;
  /** Someone goes to an address in the code, so an instruction starts there. */
  visit(address: number, segment: number | null): void;

  // Memory
  /** The first byte that the memory panel shows. */
  readonly firstByte: number;
  characterOf(byte: number): string;
  /** What has just happened to a byte, or nothing. */
  useOf(address: number): "ran" | "written" | "read" | "";

  // Breakpoints
  /** What a breakpoint can wait for, in words that finish "Pause…". */
  readonly whens: Record<When, string>;
  /** What the boxes for a new one say while they are empty. */
  readonly examples: { place: string; condition: string };
  breakpoints(): BreakpointRow[];
  turnBreakpoint(index: number, enabled: boolean): void;
  removeBreakpoint(index: number): void;
  /** Add one. Throws a `Wrong` if it can't read one of them. */
  addBreakpoint(place: string, when: When, condition: string): void;
  /** What those from one address to another come to, and where a click takes one away. */
  stopsAt(first: number, last?: number): { stop: Stops; stopsAt: number | undefined };

  chips(): Chip[];
  explain(subject: Subject): Explanation | null;
}

/** Any computer that the page can show. */
export type Shown = Machine | PcMachine;

/** What someone typed can't be read. */
export class Wrong extends Error {
  constructor(readonly box: "place" | "condition", message: string) {
    super(message);
  }
}

/** Read what was typed in a box, and say which one if that fails. */
export function reading<T>(box: Wrong["box"], read: () => T): T {
  try {
    return read();
  } catch (error) {
    throw new Wrong(box, error instanceof Error ? error.message : String(error));
  }
}
