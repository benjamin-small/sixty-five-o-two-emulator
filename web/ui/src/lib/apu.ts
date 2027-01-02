import type { Mmc5State, Nes, NoteState, RegisterWrite, SilenceName } from "emu6502-wasm";
import { hex4 } from "./hex";
import { describePitch, nameNote, TOGETHER, type VoiceNow } from "./notes";

/** How much of each wave of a pulse is high, by the first two bits of its first register. */
const SHAPES = ["an eighth", "a quarter", "half", "three quarters"];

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

/** What each voice of an NES plays now, in the order of `nes.voices`. */
export function describeApuVoices(nes: Nes): VoiceNow[] {
  const { voices, recording } = nes.apu;
  const { board } = nes;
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
    ...(board.kind === "Mmc5" ? describeMmc5Voices(nes, board, names.slice(notes.length + 1)) : []),
  ];
}

/** The MMC5 has two pulses like the console's, and a recording that is only where the speaker is. */
function describeMmc5Voices(nes: Nes, { voices, level, listens }: Mmc5State, names: string[]): VoiceNow[] {
  const from = listens ? "Follows what the program reads from 8000 to BFFF" : "Stays where the program puts it";
  return [
    ...nes.cartridgeNotes.map((note, index) => describeNote(names[index], index, note, voices[index].registers)),
    { name: names[voices.length], note: "", pitch: "", volume: null, isSilent: level === 0, words: `At ${level} of 255. ${from}.` },
  ];
}

function describeNote(name: string, index: number, note: NoteState, registers: number[]): VoiceNow {
  const { hertz, volume, holds, slides_to: slidesTo, silent } = note;
  if (silent) return { name, note: "", pitch: "", volume: 0, isSilent: true, words: `Silent. ${WHY_SILENT[silent]}` };
  const [how, , speed] = registers;
  const facts: string[] = [];
  if (index < NOISE && index !== TRIANGLE) facts.push(`High for ${SHAPES[how >> 6]} of each wave (duty)`);
  if (index === NOISE) facts.push(`${speed & 0x80 ? "Buzzes" : "Hisses"} at speed ${speed & 15}, of 0 for highest to 15 for lowest`);
  if (index === TRIANGLE) facts.push("Always as loud as this");
  else if (!(how & 0x10)) facts.push("Fades by itself (envelope)");
  const { unheard, ...named } = describePitch(hertz);
  if (unheard) facts.push(unheard);
  if (hertz !== null && slidesTo !== null) facts.push(`Slides ${slidesTo > hertz ? "up" : "down"} (sweep)`);
  facts.push(holds ? "Goes on until told to stop" : "Ends by itself");
  return {
    name,
    ...named,
    volume,
    isSilent: false,
    words: facts.map((fact) => `${fact}.`).join(" "),
  };
}

const TRIANGLE = 2;
const NOISE = 3;
const NAMES = ["Pulse 1", "Pulse 2", "Triangle", "Noise", "Recording"];

/**
 * A write is an order. What it leads to depends on the rest of the chip, which may have
 * changed since, so this says no more than what was written.
 */
export function describeApuWrite({ address, value, cycle }: RegisterWrite, before: RegisterWrite[]): string {
  if (address >= MMC5) return describeMmc5Write({ address, value, cycle }, before);
  if (address === 0x4015) return describeSwitches(value, NAMES);
  if (address === 0x4017) return value & 0xc0 ? "Keep time, without interrupting" : "Keep time, and interrupt 60 times a second";
  const [index, register] = [(address - 0x4000) >> 2, address & 3];
  const order = [describePulse, describePulse, describeTriangle, describeNoise, describeRecording][index]?.(register, value);
  if (!order) return "Nothing in the chip listens here";
  const name = NAMES[index];
  return `${name}: ${order}${order === START && index < NOISE ? nameStart({ address, value, cycle }, before, index === TRIANGLE ? 32 : 16) : ""}`;
}

/** The note that a write starts, if the other half of its pitch came just before. */
function nameStart({ address, value, cycle }: Write, before: RegisterWrite[], steps: number): string {
  const low = before.findLast((it) => it.address === address - 1);
  if (!low || cycle - low.cycle > TOGETHER) return " a note";
  const period = low.value | ((value & 7) << 8);
  return ` a note, ${nameNote(NES_CLOCK / (steps * (period + 1)))}`;
}

type Write = Pick<RegisterWrite, "address" | "value" | "cycle">;

/** Where the MMC5's own voices begin. */
const MMC5 = 0x5000;
const MMC5_NAMES = ["Pulse 3", "Pulse 4", "Recording 2"];

function describeMmc5Write(write: Write, before: RegisterWrite[]): string {
  const { address, value } = write;
  if (address === 0x5015) return describeSwitches(value, MMC5_NAMES.slice(0, 2));
  if (address === 0x5010) {
    const from = value & 1 ? "play what the program reads" : "play what is stored in 5011";
    return `${MMC5_NAMES[2]}: ${from}${value & 0x80 ? ", and interrupt at its end" : ""}`;
  }
  if (address === 0x5011) return `${MMC5_NAMES[2]}: ${value === 0 ? "it is over" : `put the speaker at ${value} of 255`}`;
  const [pulse, register] = [(address - MMC5) >> 2, address & 3];
  // It can't slide.
  if (pulse > 1 || register === 1) return "Nothing in the chip listens here";
  const order = describePulse(register, value);
  return `${MMC5_NAMES[pulse]}: ${order}${order === START ? nameStart(write, before, 16) : ""}`;
}

const NES_CLOCK = 1_789_773;
const START = "start";

function describeSwitches(value: number, names: string[]): string {
  const on = names.filter((_, bit) => value & (1 << bit));
  if (names !== NAMES && on.length !== 1) return `Switch ${names.join(" and ")} ${on.length ? "on" : "off"}`;
  if (on.length === 0) return "Switch every voice off";
  if (on.length === names.length) return "Switch every voice on";
  const list = on.length === 1 ? on[0] : `${on.slice(0, -1).join(", ")} and ${on.at(-1)}`;
  return `Switch on ${list}, and ${names === NAMES ? "the rest" : names.find((name) => name !== list)} off`;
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
