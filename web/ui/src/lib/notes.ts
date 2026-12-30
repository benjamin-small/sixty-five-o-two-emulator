import type { RegisterWrite } from "emu6502-wasm";

/** What one of the sound chip's voices is doing, in words. */
export interface VoiceNow {
  name: string;
  /** The nearest note, such as `G4`, or nothing if it has none. */
  note: string;
  /** How many waves a second, as `392 Hz`, or nothing. */
  pitch: string;
  /** From 0 to 15. Null if it has none, as recorded sound. */
  volume: number | null;
  /** Whether it plays nothing. It has nothing to do with muting. */
  isSilent: boolean;
  /** How loud its note is, from 0 to 255, on a chip that counts so finely. */
  level?: number;
  /** The rest, in sentences. */
  words: string;
}

const NOTES = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
/** People hear waves from the first of these to the second, or fewer. */
export const [LOWEST_HEARD, HIGHEST_HEARD] = [20, 20_000];

/** The nearest note. The number after it is its octave, and C4 is the middle of a piano. */
export function nameNote(hertz: number): string {
  // A4 has 440 waves a second, and is the 57th note up from C0. Twelve notes up is twice as many.
  const note = Math.round(57 + 12 * Math.log2(hertz / 440));
  return `${NOTES[((note % 12) + 12) % 12]}${Math.floor(note / 12)}`;
}

/** What a voice's pitch is called, and whether people can hear it. A note that they can't has no name. */
export function describePitch(hertz: number | null): Pick<VoiceNow, "note" | "pitch"> & { unheard: string | null } {
  if (hertz === null) return { note: "", pitch: "", unheard: null };
  const unheard = hertz < LOWEST_HEARD ? "Too low to hear" : hertz > HIGHEST_HEARD ? "Too high to hear" : null;
  return { note: unheard ? "" : nameNote(hertz), pitch: `${Math.round(hertz).toLocaleString("en-US")} Hz`, unheard };
}

/** A write to the sound chip, and what it told the chip to do. */
export interface Order {
  write: RegisterWrite;
  words: string;
}

/**
 * Up to this many cycles apart, two writes are taken for the halves of one number. Something
 * else could change the first half in between, but hardly in so short a time.
 */
export const TOGETHER = 1000;
