import { type Note, readNotes, writeNotes } from "emu6502-wasm";
import { hex4 } from "./hex";
import type { Place } from "./names";
import { numberOf, type Store } from "./saves";

/** The library's messages are parts of sentences. */
export const sentence = (message: string) => `${message[0].toUpperCase()}${message.slice(1)}${message.endsWith(".") ? "" : "."}`;

/** `10F3`, or `3:8123` for one bank. */
export const placeName = ({ address, bank = null }: { address: number; bank?: number | null }) => `${bank === null ? "" : `${bank}:`}${hex4(address)}`;

/** Whether both can show at once. What names no bank is there with any. */
export const isSameBank = (one: number | null | undefined, other: number | null | undefined) =>
  (one ?? null) === null || (other ?? null) === null || one === other;

/** Whether something is about a place, in the bank that the place is in. */
export const isAt = (it: { address: number; bank?: number | null }, { address, bank }: Place) =>
  it.address === address && isSameBank(it.bank, bank);

/** In the order of memory, without any that say nothing. */
export const inOrder = (notes: Note[]): Note[] =>
  notes.filter(({ name, comment }) => name || comment).sort((one, other) => one.address - other.address || (one.bank ?? -1) - (other.bank ?? -1));

/** Whether both say the same, also if one of them was kept in the meantime. */
const isSameNote = (one: Note | undefined, other: Note | undefined) =>
  one === other || (one !== undefined && other !== undefined && one.name === other.name && one.comment === other.comment
    && Boolean(one.code) === Boolean(other.code) && (one.size ?? null) === (other.size ?? null));

/**
 * Take back what a change did, by what there was before and after it. Whatever is different by
 * now, as another tab can change things too, stays as it is.
 */
export function undo(now: Note[], before: Note[], after: Note[]): Note[] {
  const [notes, old, made] = [now, before, after].map((all) => new Map(all.map((it) => [placeName(it), it])));
  for (const place of new Set([...old.keys(), ...made.keys()])) {
    const was = old.get(place);
    if (isSameNote(was, made.get(place)) || !isSameNote(notes.get(place), made.get(place))) continue;
    notes.delete(place);
    if (!was) continue;
    // Two places can't have the same name.
    const isTaken = was.name && [...notes.values()].some((it) => it.name.toLowerCase() === was.name.toLowerCase() && isSameBank(it.bank, was.bank));
    const { code, size, ...rest } = was;
    notes.set(place, isTaken ? { ...rest, name: "" } : was);
  }
  return [...notes.values()];
}

/**
 * Keeps the names and comments that people give, for each file they open. Each is under a number
 * worked out from its file, so that they are found again whatever the file is called.
 */
export class Notebook {
  /** Those that the browser wouldn't take, by their key. They are here until the page closes. */
  #refused = new Map<string, string>();

  constructor(readonly store: Store | null) {}

  /** What the browser's storage has them under. Without a file, there is only the computer itself. */
  keyOf(file: Uint8Array | null): string {
    return `emu6502 names ${numberOf(file ?? new Uint8Array())}`;
  }

  load(file: Uint8Array | null): Note[] {
    const key = this.keyOf(file);
    try {
      return readNotes(this.#refused.get(key) ?? this.store?.getItem(key) ?? "");
    } catch {
      // Whatever is there, it isn't ours, or the browser won't say.
      return [];
    }
  }

  /** Whether the browser has all there is for a file, as far as it was asked. */
  keeps(file: Uint8Array | null): boolean {
    return this.store !== null && !this.#refused.has(this.keyOf(file));
  }

  /** Returns whether the browser took them. It may be full, or refuse. */
  keep(file: Uint8Array | null, notes: Note[]): boolean {
    const key = this.keyOf(file);
    const text = writeNotes(notes);
    try {
      if (!this.store) throw new Error("There is nowhere to keep them.");
      this.store.setItem(key, text);
      this.#refused.delete(key);
      return true;
    } catch {
      this.#refused.set(key, text);
      return false;
    }
  }
}
