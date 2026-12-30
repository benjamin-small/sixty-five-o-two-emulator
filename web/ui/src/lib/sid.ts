import type { C64, RegisterWrite, SidNoteState, SidSilenceName } from "emu6502-wasm";
import { describePitch, nameNote, TOGETHER, type VoiceNow } from "./notes";

const VOICES = ["Voice 1", "Voice 2", "Voice 3"];
/** Each voice has this many registers. The filter's and the volume come after them. */
const PER_VOICE = 7;
const AFTER_VOICES = VOICES.length * PER_VOICE;
const CLOCK = 985_248;
/** A voice goes through its wave in this many steps, of as many at a time as its pitch says. */
const WAVE_STEPS = 0x1000000;

// The bits of each voice's fifth register
const HOLD = 0x01;
const SYNC = 0x02;
const RING = 0x04;
const TEST = 0x08;
const TRIANGLE = 0x10;
const SAWTOOTH = 0x20;
const PULSE = 0x40;
const NOISE = 0x80;

// The bits of the register at $D418, besides the volume
const PASSES = [[0x10, "below", "low-pass"], [0x20, "near", "band-pass"], [0x40, "above", "high-pass"]] as const;
const THIRD_OFF = 0x80;

/** How long a note takes to rise at each of 16 speeds, in milliseconds. Falling from full to nothing takes 3 times that. */
export const RISES = [2, 8, 16, 24, 38, 56, 68, 80, 100, 250, 500, 800, 1000, 3000, 5000, 8000];
export const FALLS = RISES.map((rise) => rise * 3);

const WHY_SILENT: Record<SidSilenceName, string> = {
  Over: "It has no note to play.",
  Faded: "Its note is still held, but has faded away.",
  Starting: "Its note was just started, and will be heard in a moment.",
  NoWave: "No wave is chosen.",
  Stopped: "Its wave is held at its start (test).",
  Still: "Its pitch is 0.",
  Flat: "Its pulse is always high.",
  Stuck: "The bits behind the noise are all 0, so nothing can come of them.",
  Off: "It is switched off, for programs that only read it.",
  Filtered: "It goes into the filter, which lets nothing through.",
  Quiet: "The chip's volume is 0.",
};

/** What each voice of a C64 plays now, in the order of `c64.voices`. */
export function describeSidVoices(c64: C64): VoiceNow[] {
  const { registers } = c64.sid;
  return c64.notes.map((note, index) => describeNote(note, index, registers));
}

function describeNote({ hertz, level, stage, holds_at: holdsAt, holds, silent }: SidNoteState, index: number, registers: Uint8Array): VoiceNow {
  const name = VOICES[index];
  if (silent) return { name, note: "", pitch: "", volume: null, level: 0, isSilent: true, words: `Silent. ${WHY_SILENT[silent]}` };
  const mine = registers.subarray(index * PER_VOICE);
  const how = mine[4];
  const { unheard, ...named } = describePitch(hertz);
  const facts = [capitalize(describeWave(how, widthOf(mine[2], mine[3])))];
  const other = VOICES[(index + 2) % 3];
  const changes = [how & SYNC && ["started", "sync"], isRung(how) && ["turned", "ring"]].filter((it) => !!it);
  if (changes.length > 0) {
    const [done, terms] = [0, 1].map((part) => changes.map((it) => it[part]));
    facts.push(`${capitalize(done.join(" and "))} over by ${other} (${terms.join(", ")})`);
  }
  if (unheard) facts.push(unheard);
  if (stage === "Attack") facts.push("Rising (attack)");
  else if (stage === "Release") facts.push("Fading (release)");
  else if (!holds) facts.push("Fading (decay)");
  else facts.push(level === holdsAt ? "Held (sustain)" : `Falling to level ${holdsAt} (decay)`);
  if (isFiltered(registers, index)) facts.push("Filtered");
  return { name, ...named, volume: null, level, isSilent: false, words: facts.map((fact) => `${fact}.`).join(" ") };
}

const capitalize = (words: string) => words[0].toUpperCase() + words.slice(1);
const isRung = (how: number) => (how & (RING | TRIANGLE | SAWTOOTH)) === (RING | TRIANGLE);
const widthOf = (fine: number, coarse: number) => ((coarse & 15) << 8) | fine;
export const isFiltered = (registers: Uint8Array, voice: number) => ((registers[0x17] >> voice) & 1) !== 0;

/** The part of each wave that is high, of the 4,096 steps in one. */
const percent = (width: number) => `${Math.round((1 - width / 4096) * 100)}%`;

function describeWave(how: number, width: number | null): string {
  const waves = [[TRIANGLE, "triangle"], [SAWTOOTH, "sawtooth"], [PULSE, "pulse"], [NOISE, "noise"]] as const;
  const chosen = waves.filter(([bit]) => how & bit).map(([, name]) => name);
  if (chosen.length === 0) return "no wave";
  const high = how & PULSE && width !== null ? `, high for ${percent(width)} of each wave` : "";
  return `${chosen.join(" and ")}${high}`;
}

/** What the filter does now, in sentences, and whether any voice goes through it. */
export function describeFilter(c64: C64): { words: string; isUsed: boolean } {
  const { registers } = c64.sid;
  const through = VOICES.filter((_, voice) => isFiltered(registers, voice));
  const volume = `Volume ${registers[0x18] & 15} of 15.`;
  if (through.length === 0) return { words: `No voice goes through it. ${volume}`, isUsed: false };
  const passes = PASSES.filter(([bit]) => registers[0x18] & bit);
  const parts = passes.map(([, part]) => part).join(" and ");
  const lets = passes.length
    ? `Lets through what is ${parts} ${c64.filterEdge.toLocaleString("en-US")} Hz (${passes.map(([, , term]) => term).join(", ")}), at strength ${registers[0x17] >> 4} of 15 (resonance).`
    : "Lets nothing through.";
  return { words: `${through.length === VOICES.length ? "All three voices" : list(through)} ${through.length > 1 ? "go" : "goes"} through it. ${lets} ${volume}`, isUsed: true };
}

const list = (names: string[]) => (names.length < 2 ? names.join() : `${names.slice(0, -1).join(", ")} and ${names.at(-1)}`);

/** A time in whole thousandths of a second, or in seconds from one of those. */
const time = (ms: number) => (ms < 1000 ? `${ms} ms` : `${ms / 1000} s`);

/**
 * A write is an order. What it leads to depends on the rest of the chip, which may have changed
 * since, so this says no more than what was written.
 */
export function describeSidWrite(write: RegisterWrite, before: RegisterWrite[]): string {
  // Its registers come round again every 32 addresses.
  const register = write.address & 31;
  if (register >= AFTER_VOICES) return describeShared(register, write.value);
  const voice = Math.floor(register / PER_VOICE);
  return `${VOICES[voice]}: ${describeOwn(register % PER_VOICE, write, before, VOICES[(voice + 2) % 3])}`;
}

/** An order to one voice. `other` is the voice that can change its wave. */
function describeOwn(register: number, { address, value, cycle }: RegisterWrite, before: RegisterWrite[], other: string): string {
  const latest = (at: number) => before.findLast((it) => (it.address & 31) === (at & 31));
  /** The number that this write and one just before it make together. */
  const both = () => {
    const isCoarse = register === 1 || register === 3;
    const half = latest(address + (isCoarse ? -1 : 1));
    if (!half || cycle - half.cycle > TOGETHER) return null;
    return isCoarse ? half.value | (value << 8) : value | (half.value << 8);
  };
  const part = register === 1 || register === 3 ? "coarse" : "fine";
  switch (register) {
    case 0:
    case 1: {
      const pitch = both();
      const hertz = ((pitch ?? 0) * CLOCK) / WAVE_STEPS;
      return pitch === null || hertz < 20 ? `the ${part} part of its pitch` : `the ${part} part of its pitch, which makes ${nameNote(hertz)}`;
    }
    case 2:
    case 3: {
      const width = both();
      return width === null ? `the ${part} part of its pulse's width` : `make its pulse high for ${percent(width & 0xfff)} of each wave`;
    }
    case 4: {
      const last = latest(address);
      const was = last ? (last.value & HOLD) !== 0 : null;
      const extras = [
        value & SYNC && `started over by ${other}`,
        isRung(value) && `turned over by ${other}`,
        value & TEST && "held at the start of its wave",
      ].filter(Boolean);
      const wave = [describeWave(value, null), ...extras].join(", ");
      if (!(value & HOLD)) return was === false ? `no note, ${wave}` : `let go of its note, ${wave}`;
      return `${was === false ? "start" : was ? "go on with" : "play"} a note, ${wave}`;
    }
    case 5:
      return `rise in ${time(RISES[value >> 4])}, and fall in ${time(FALLS[value & 15])}`;
    default:
      return `hold at level ${(value >> 4) * 17}, and fade in ${time(FALLS[value & 15])}`;
  }
}

function describeShared(register: number, value: number): string {
  if (register === 0x15) return "Filter: the fine part of its edge";
  if (register === 0x16) return `Filter: put its edge at ${value} of 255`;
  if (register === 0x17) {
    const through = VOICES.filter((_, voice) => value & (1 << voice));
    return `Filter: ${through.length ? `take ${list(through)}` : "take no voice"}, at strength ${value >> 4} of 15`;
  }
  if (register === 0x18) {
    const parts = PASSES.filter(([bit]) => value & bit).map(([, part]) => part);
    const filter = parts.length ? `, and let through what is ${parts.join(" and ")} the filter's edge` : "";
    return `Volume ${value & 15} of 15${filter}${value & THIRD_OFF ? ", with Voice 3 switched off" : ""}`;
  }
  return "Nothing in the chip listens here";
}

/** The pitches that the picture of the filter goes from and to. */
export const PITCHES = [40, 16_000];

/**
 * The line of an SVG path that shows how much of each pitch gets through the filter, from low
 * on the left to high. It is `width` wide, each octave as wide as the next. All of it getting through is
 * at 0, and nothing at `height`.
 */
export function outlineFilter(c64: C64, width: number, height: number): string {
  const [low, high] = PITCHES;
  let path = "";
  for (let x = 0; x <= width; x++) {
    // Strength goes with the square of how far a wave swings, which is what is drawn.
    const swing = Math.sqrt(c64.filterPasses(low * (high / low) ** (x / width)));
    path += `${x === 0 ? "M" : "L"}${x} ${(Math.max(0, 1 - swing) * height).toFixed(1)}`;
  }
  return path;
}
