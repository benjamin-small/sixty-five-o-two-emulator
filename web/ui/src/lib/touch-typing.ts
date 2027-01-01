import { keyForCharacter } from "emu6502-wasm";

/** What stands for the Delete key in typed text. */
export const DELETE = "\b";
/**
 * What the text box starts with. Phones say nothing when someone deletes from
 * an empty box, and take these for blank lines, not a word to correct.
 */
const BLANK = "\n\n\n\n";

/** What phones put in place of plain characters. */
const PLAIN: Record<string, string> = {
  "\u201c": '"', "\u201d": '"', "\u201e": '"', "\u00ab": '"', "\u00bb": '"',
  "\u2018": "'", "\u2019": "'", "\u2013": "-", "\u2014": "--", "\u2026": "...",
  "\u00a0": " ",
};

/** Whether a C64 has a key for a character. */
const onC64 = (character: string) => keyForCharacter(character) !== undefined;

/**
 * Works out what someone typed on a phone's own keyboard.
 *
 * Those don't report keys. They change a text box, and may go back and change a
 * whole word. So this compares what the box held with what it holds now.
 */
export class TouchTyping {
  #before = BLANK;
  #hasKey: (character: string) => boolean;

  /** `hasKey` says whether the computer can type a character. */
  constructor(hasKey = onC64) {
    this.#hasKey = hasKey;
  }

  /** The text as the computer could have it. */
  #typeable(text: string): string {
    const plain = [...text].map((character) => PLAIN[character] ?? character).join("");
    return [...plain].filter(this.#hasKey).join("");
  }

  /** Start a new line. Returns what to put in the box. */
  start(): string {
    this.#before = BLANK;
    return BLANK;
  }

  /** Whether the box should be started again, as nothing in it can change now. */
  get finished(): boolean {
    return !this.#before.startsWith(BLANK) || this.#before.indexOf("\n", BLANK.length) >= 0;
  }

  /** What was typed to change the box to this, with DELETE for a deletion. */
  changed(box: string): string {
    const before = this.#before;
    const now = this.#typeable(box);
    this.#before = now;
    // Phones make a full stop of a second space, which a program wouldn't want.
    if (before.endsWith(" ") && now === `${before.slice(0, -1)}. `) return " ";

    let same = 0;
    while (same < before.length && before[same] === now[same]) same++;
    // Deleting any of the blank lines means Delete, once.
    const deleted = before.length - Math.max(same, BLANK.length) + (same < BLANK.length ? 1 : 0);
    return DELETE.repeat(deleted) + now.slice(same);
  }
}
