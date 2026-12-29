import type { Nes, NoteState, RegisterWrite, SilenceName } from "emu6502-wasm";
import { hex4 } from "./hex";

/** What one of the sound chip's voices is doing, in words. */
export interface VoiceNow {
  name: string;
  /** The nearest note, such as `G4`, or nothing if it has none. */
  note: string;
  /** How many waves a second, as `392 Hz`, or nothing. */
  pitch: string;
  /** From 0 to 15. Null for recorded sound, which has none. */
  volume: number | null;
  /** Whether it plays nothing. It has nothing to do with muting. */
  isSilent: boolean;
  /** The rest, in sentences. */
  words: string;
}

const NOTES = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
/** People hear waves from the first of these to the second, or fewer. */
const [LOWEST_HEARD, HIGHEST_HEARD] = [20, 20_000];

/** How much of each wave of a pulse is high, by the first two bits of its first register. */
const SHAPES = ["an eighth", "a quarter", "half", "three quarters"];

/** The nearest note. The number after it is its octave, and C4 is the middle of a piano. */
export function nameNote(hertz: number): string {
  // A4 has 440 waves a second, and is the 57th note up from C0. Twelve notes up is twice as many.
  const note = Math.round(57 + 12 * Math.log2(hertz / 440));
  return `${NOTES[((note % 12) + 12) % 12]}${Math.floor(note / 12)}`;
}

const WHY_SILENT: Record<SilenceName, string> = {
  Off: "It is switched off.",
  Over: "It has no note to play.",
  Starting: "Its note was just started, and will be heard in a moment.",
  Stopped: "Its note is over: the triangle's second timer (linear counter) ran out.",
  TooHigh: "That note is too high for the chip.",
  TooLow: "A slide (sweep) from here would go too low for the chip, which silences it even if it isn't sliding.",
  Quiet: "Its volume is 0.",
  Stuck: "The bits behind the noise are all 0, so nothing can come of them.",
};

/** What each voice plays now, in the order of `nes.voices`. */
export function describeVoices(nes: Nes): VoiceNow[] {
  const { voices, recording } = nes.apu;
  const names = nes.voices.map(({ name }) => name);
  const notes = nes.notes.map((note, index) => describeNote(names[index], index, note, voices[index].registers));
  const isPlaying = recording.left > 0 || recording.buffer !== null || !recording.silent;
  return [
    ...notes,
    {
      name: names[notes.length],
      note: "",
      pitch: "",
      volume: null,
      isSilent: !isPlaying,
      words: isPlaying ? `Playing. ${recording.left} bytes left to read.` : "No recording is playing.",
    },
  ];
}

function describeNote(name: string, index: number, note: NoteState, registers: number[]): VoiceNow {
  const { hertz, volume, holds, slides_to: slidesTo, silent } = note;
  if (silent) return { name, note: "", pitch: "", volume: 0, isSilent: true, words: `Silent. ${WHY_SILENT[silent]}` };
  const [how, , speed] = registers;
  const facts: string[] = [];
  if (index < NOISE && index !== TRIANGLE) facts.push(`High for ${SHAPES[how >> 6]} of each wave (duty)`);
  if (index === NOISE) facts.push(`${speed & 0x80 ? "Buzzes" : "Hisses"} at speed ${speed & 15}, of 0 for highest to 15 for lowest`);
  if (index === TRIANGLE) facts.push("It has only one volume");
  else facts.push(`Volume ${volume} of 15${how & 0x10 ? "" : ", fading by itself (envelope)"}`);
  const canHear = hertz !== null && hertz >= LOWEST_HEARD && hertz <= HIGHEST_HEARD;
  if (hertz !== null && !canHear) facts.push(`Too ${hertz < LOWEST_HEARD ? "low" : "high"} to hear`);
  if (hertz !== null && slidesTo !== null) facts.push(`Slides ${slidesTo > hertz ? "up" : "down"} (sweep)`);
  facts.push(holds ? "Goes on until told to stop" : "Ends by itself");
  return {
    name,
    note: canHear ? nameNote(hertz) : "",
    pitch: hertz === null ? "" : `${Math.round(hertz).toLocaleString("en-US")} Hz`,
    volume,
    isSilent: false,
    words: facts.map((fact) => `${fact}.`).join(" "),
  };
}

const TRIANGLE = 2;
const NOISE = 3;
const NAMES = ["Pulse 1", "Pulse 2", "Triangle", "Noise", "Recording"];

/** A write to the sound chip, and what it told the chip to do. */
export interface Order {
  write: RegisterWrite;
  words: string;
}

/**
 * Up to this many cycles apart, two writes are taken for the halves of one pitch. A slide
 * could change the first half in between, but hardly in so short a time.
 */
const TOGETHER = 1000;

/** What the chip was told, latest first. `writes` are oldest first, as the chip keeps them. */
export function describeWrites(writes: RegisterWrite[]): Order[] {
  return writes.map((write, index) => ({ write, words: describeWrite(write, writes.slice(0, index)) })).reverse();
}

/**
 * A write is an order. What it leads to depends on the rest of the chip, which may have
 * changed since, so this says no more than what was written.
 */
function describeWrite({ address, value, cycle }: RegisterWrite, before: RegisterWrite[]): string {
  if (address === 0x4015) return describeSwitches(value);
  if (address === 0x4017) return value & 0xc0 ? "Keep time, without interrupting" : "Keep time, and interrupt 60 times a second";
  const [index, register] = [(address - 0x4000) >> 2, address & 3];
  const order = [describePulse, describePulse, describeTriangle, describeNoise, describeRecording][index]?.(register, value);
  if (!order) return "Nothing in the chip listens here";
  const name = NAMES[index];
  if (order !== START || index >= NOISE) return `${name}: ${order}`;
  const low = before.findLast((it) => it.address === address - 1);
  if (!low || cycle - low.cycle > TOGETHER) return `${name}: ${order} a note`;
  const period = low.value | ((value & 7) << 8);
  const hertz = NES_CLOCK / ((index === TRIANGLE ? 32 : 16) * (period + 1));
  return `${name}: ${order} a note, ${nameNote(hertz)}`;
}

const NES_CLOCK = 1_789_773;
const START = "start";

function describeSwitches(value: number): string {
  const on = NAMES.filter((_, bit) => value & (1 << bit));
  if (on.length === 0) return "Switch every voice off";
  if (on.length === NAMES.length) return "Switch every voice on";
  const list = on.length === 1 ? on[0] : `${on.slice(0, -1).join(", ")} and ${on.at(-1)}`;
  return `Switch on ${list}, and the rest off`;
}

const volumeOf = (value: number) => (value & 0x10 ? `at volume ${value & 15}` : "and fade by itself");

function describePulse(register: number, value: number): string {
  if (register === 0) return `high for ${SHAPES[value >> 6]} of each wave, ${volumeOf(value)}`;
  if (register === 1) return value & 0x80 && value & 7 ? `slide ${value & 8 ? "up" : "down"}` : "keep to one pitch";
  return register === 2 ? "the fine part of its pitch" : START;
}

function describeTriangle(register: number, value: number): string | null {
  if (register === 0) {
    const quarters = value & 0x7f;
    if (quarters === 0) return "stop";
    return value & 0x80 ? "go on until told to stop" : `stop after ${quarters} quarters of a picture`;
  }
  if (register === 1) return null;
  return register === 2 ? "the fine part of its pitch" : START;
}

function describeNoise(register: number, value: number): string | null {
  if (register === 0) return value & 0x10 ? volumeOf(value) : "fade by itself";
  if (register === 1) return null;
  return register === 2 ? `${value & 0x80 ? "buzz" : "hiss"} at speed ${value & 15} of 0 to 15` : START;
}

function describeRecording(register: number, value: number): string {
  if (register === 0) return `play at speed ${value & 15} of 0 to 15${value & 0x40 ? ", over and over" : ""}`;
  if (register === 1) return `put the speaker at ${value & 0x7f} of 127`;
  if (register === 2) return `begin at ${hex4(0xc000 + value * 64)}`;
  return `${value * 16 + 1} bytes long`;
}
