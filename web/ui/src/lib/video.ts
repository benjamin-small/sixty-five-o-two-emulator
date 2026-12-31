import type { C64, LineCycle, SpriteShown, VicState, VideoRead } from "emu6502-wasm";
import { COLORS, type Fact } from "./chips";
import { hex2, hex4 } from "./hex";
import type { Machine } from "./machine.svelte";

/** Clock cycles in a line. */
export const CYCLES = 63;
const LINES = 312;

/** The cycles that can be spent on a new row, counting those the chip asks early. */
const ROW = { first: 12, last: 54 };
/** The chip asks for the bus here if it needs it for sprite 0, and fetches that three cycles later. */
const SPRITES = 55;
/** It needs three cycles to be sure of the bus, then two for each sprite. */
const EARLY = 3;
const EACH = 2;
const SPRITES_LAST = EARLY + 8 * EACH;

/** A sprite is this many dots across and down. */
export const SPRITE = { width: 24, height: 21 };

// One line

/** What the chip was after when it made the processor wait on a cycle, if it did. */
export function awaited(vic: VicState, cycle: number): "row" | number | null {
  if (!vic.line_cycles[cycle - 1]?.waited) return null;
  if (cycle >= ROW.first && cycle <= ROW.last) return "row";
  /** How many cycles after the first that can be about sprites. */
  const since = (cycle: number) => (cycle + CYCLES - SPRITES) % CYCLES;
  const [asked, now] = [since(cycle), since(vic.cycle)];
  // What comes after now is from the line before, and may be about other sprites.
  const isGoingOn = now < SPRITES_LAST && asked <= now;
  if (isGoingOn) {
    const next = vic.sprites.findIndex(({ fetching }, number) => fetching && asked < EARLY + (number + 1) * EACH);
    return next < 0 ? null : next;
  }
  for (let at = asked; at < SPRITES_LAST; at++) {
    const { first, second } = vic.line_cycles[(SPRITES - 1 + at) % CYCLES];
    const shape = [first, second].find((read) => read?.purpose === "SpriteShape");
    if (shape) return shape.sprite;
  }
  return null;
}

/** What each part of a cycle was for, in words. */
export interface CycleInWords {
  first: string;
  second: string;
  processor: string;
}

/** Describe a cycle of the line, from 1 to 63. */
export function describeCycle(c64: C64, cycle: number): CycleInWords {
  const { vic } = c64;
  const it = vic.line_cycles[cycle - 1];
  return {
    first: describeRead(it.first),
    second: describeSecond(vic, cycle),
    processor: describeProcessor(c64, vic, cycle),
  };
}

function describeRead({ purpose, sprite, address, from_character_rom }: VideoRead): string {
  const color = `from ${hex4(0xd800 | (address & 0x03ff))}`;
  const from = `from ${hex4(address)}${from_character_rom ? " in the ROM of character shapes" : ""}`;
  switch (purpose) {
    case "Nothing": return `Has nothing to read, but can't skip its turn, so it reads ${hex4(address)} (an “idle” read).`;
    case "Refresh": return `Reads ${hex4(address)} so that memory doesn't forget what is there (“refresh”).`;
    case "Dots": return `Reads 8 dots of the picture, ${from}.`;
    case "Character": return `Reads the next character of the new row, ${from}, and its color ${color}.`;
    case "BitmapColors":
      return `Reads two colors for the bitmap, ${from}, and a third, ${color}, that only one in multicolor uses.`;
    case "SpritePointer":
      return `Reads where sprite ${sprite}'s shape is, ${from} (its “pointer”).`;
    case "SpriteShape": return `Reads 8 dots of sprite ${sprite}, ${from}.`;
  }
}

function describeSecond(vic: VicState, cycle: number): string {
  const { first, second, asked_to_wait: asked, waited } = vic.line_cycles[cycle - 1];
  if (second) return describeRead(second);
  // The chip looks up all eight sprites, and only then reads the shapes of those it needs.
  if (first.purpose === "SpritePointer" && waited === asked && awaited(vic, cycle) !== first.sprite) {
    const isFor = waited ? "Not used, though the processor has to wait" : "Is the processor's";
    return `${isFor}, as sprite ${first.sprite} isn't on this line.`;
  }
  return waited ? "Not used, though the processor has to wait." : "Is the processor's.";
}

function describeProcessor(c64: C64, vic: VicState, cycle: number): string {
  const { asked_to_wait: asked, waited, second } = vic.line_cycles[cycle - 1];
  if (!waited) {
    const did = processorOn(c64, vic, cycle);
    return asked ? `Has been asked to wait, but may finish writing first.${did && ` ${did}`}` : did || "Runs.";
  }
  const why = awaited(vic, cycle);
  const since = waitedSince(vic, cycle);
  const start = since ? `Has waited since cycle ${since}.` : "Waits.";
  if (why === "row") {
    return second
      ? `${start} The chip fetches a new row, 40 characters and their colors, so this is a “bad line”.`
      : `${start} The chip is about to fetch a new row. It asks three cycles early, as the processor may be in the middle of writing.`;
  }
  if (why === null) return start;
  if (second?.sprite === why) return `${start} The chip fetches sprite ${why}.`;
  return `${start} The chip needs the bus for sprite ${why}. It asks three cycles early, as the processor may be in the middle of writing.`;
}

/** What the processor did on a cycle that it had. */
function processorOn(c64: C64, { cycle: now }: VicState, cycle: number): string {
  const ago = (now - cycle + CYCLES) % CYCLES;
  const it = c64.recentCycles(CYCLES).at(-1 - ago);
  if (!it || it.stalled) return "";
  return it.is_write ? `Writes ${hex2(it.value)} to ${hex4(it.address)}.` : `Reads ${hex2(it.value)} from ${hex4(it.address)}.`;
}

/** The cycle that this wait began on, or nothing if that is no longer known. */
function waitedSince({ line_cycles, cycle: now }: VicState, cycle: number): string {
  const isOld = cycle > now;
  let first = cycle;
  while (first > 1 && line_cycles[first - 2].waited && (first - 1 > now) === isOld) first--;
  if (first > 1) return `${first}`;
  // It goes back into the line before this one, which is only kept while this one goes on.
  if (isOld || now === CYCLES || !line_cycles[CYCLES - 1].waited) return line_cycles[CYCLES - 1].waited ? "" : "1";
  first = CYCLES;
  while (first - 1 > now && line_cycles[first - 2].waited) first--;
  return `${first} of the line before`;
}

/** The line that a cycle in the record belongs to. */
export const lineOf = ({ line, cycle: now }: VicState, cycle: number): number => (cycle > now ? (line + LINES - 1) % LINES : line);

export type BlockKind = "dots" | "row" | "sprite" | "refresh" | "nothing" | "runs" | "waits";

/** Some cycles in a row that are for the same thing. */
export interface Block {
  kind: BlockKind;
  /** What to write on it. */
  label: string;
  /** Its first cycle. */
  from: number;
  cycles: number;
  /** It hasn't been reached yet, so it is from the line before. */
  old: boolean;
}

/** A line, divided into blocks: what each half of its cycles was for, and what the processor did. */
export function blocksOf({ line_cycles, cycle: now }: VicState): Record<"first" | "second" | "processor", Block[]> {
  const divide = (sort: (cycle: LineCycle) => [BlockKind, string]) => {
    const blocks: Block[] = [];
    line_cycles.forEach((it, index) => {
      const [kind, label] = sort(it);
      const old = index + 1 > now;
      const last = blocks.at(-1);
      if (last && last.kind === kind && last.label === label && last.old === old) last.cycles++;
      else blocks.push({ kind, label, from: index + 1, cycles: 1, old });
    });
    return blocks;
  };
  return {
    first: divide(({ first }) => sortRead(first)),
    second: divide(({ second }) => (second ? sortRead(second) : ["nothing", ""])),
    processor: divide(({ waited }) => (waited ? ["waits", "waits"] : ["runs", "runs"])),
  };
}

function sortRead({ purpose, sprite }: VideoRead): [BlockKind, string] {
  switch (purpose) {
    case "Dots": return ["dots", "dots"];
    case "Character":
    case "BitmapColors": return ["row", "new row"];
    case "Refresh": return ["refresh", "r"];
    case "Nothing": return ["nothing", ""];
    default: return ["sprite", `${sprite}`];
  }
}

// Sprites

/** One time that a sprite is shown. */
export interface Showing extends SpriteShown {
  /** The beam is partway down it, so there is more to come. */
  underWay?: boolean;
}

/** Each time a sprite is shown in the picture as it is now. */
export function spritesNow(c64: C64): Showing[] {
  const { sprites, sprites_shown: begun } = c64.vic;
  // Those that began in this picture come first.
  return c64.spritesInPicture().map((it, index) => {
    const latest = begun.findLastIndex(({ number }) => number === it.number);
    return { ...it, underWay: index === latest && sprites[it.number].fetching };
  });
}

/** Each time a sprite was shown in the picture that is on the screen. */
export function spritesOnScreen({ c64, atRealSpeed }: Machine): Showing[] {
  return atRealSpeed ? c64.vic.last_sprites_shown : spritesNow(c64);
}

/** Whether a sprite is in sight, or may be once it is finished. */
export const isInSight = ({ seen, underWay }: Showing): boolean => seen || !!underWay;

const linesOf = ({ tall }: SpriteShown): number => SPRITE.height * (tall ? 2 : 1);

/**
 * The time to draw a sprite's shape from: the first in this picture. If that isn't
 * finished, the last picture had a whole one.
 */
export function bestOf(vic: VicState, shown: Showing[], sprite: number): Showing | undefined {
  const [all, before] = [shown, vic.last_sprites_shown].map((list) => list.filter(({ number }) => number === sprite));
  if (all.length === 0) return undefined;
  return [all[0], before[0], ...all].find((it) => it && it.lines >= linesOf(it)) ?? all[0];
}

/** What the processor has at an address in place of the RAM that the chip sees there, if anything. */
export function hiddenBy(c64: C64, address: number): string | null {
  const area = c64.regions().find(({ start, end }) => address >= start && address <= end);
  return address >= 0xa000 && area && area.name !== "RAM" ? area.name : null;
}

/** Whether the chip sees the ROM of character shapes at an address, and not RAM. */
export const isInCharacterRom = (address: number): boolean => (address & 0x7000) === 0x1000;

/** How many sprites are on, and how often they are in a picture. */
export function summarize({ registers }: VicState, shown: Showing[]): string {
  const on = [...Array(8).keys()].filter((number) => registers[0x15] & (1 << number)).length;
  const seen = shown.filter(isInSight).length;
  if (on === 0 && seen === 0) return "None are on";
  const times = seen === 0 ? "none seen" : seen === 1 ? "seen once" : `seen ${seen} times`;
  return `${on === 0 ? "None" : on} on, ${times} in this picture`;
}

const list = new Intl.ListFormat("en-US");

/** What there is to say about one time that a sprite was shown. */
export function describeShowing(shown: Showing): Fact[] {
  const { x, line, colors, multicolor, wide, tall, behind, touched_sprites, touched_picture, changed, underWay } = shown;
  const names = (multicolor ? colors : colors.slice(0, 1)).map((color) => COLORS[color]).join(", ");
  const touched = [...Array(8).keys()].filter((number) => touched_sprites & (1 << number)).map((number) => `sprite ${number}`);
  if (touched_picture) touched.push("the picture");
  const facts: Fact[] = [
    // The line as a program gives it, which only goes up to 255.
    { name: "Place", text: `x ${x}, y ${line & 0xff}${isInSight(shown) ? "" : ", out of sight"}` },
    { name: "Colors", text: names[0] + names.slice(1).toLowerCase(), color: colors[0] },
    { name: "Size", text: `${SPRITE.width * (wide ? 2 : 1)} by ${SPRITE.height * (tall ? 2 : 1)} dots` },
    { name: "Order", about: { id: "c64/d01b" }, text: behind ? "Behind the picture" : "In front of the picture" },
    { name: "Touched", about: { id: "c64/d01e" }, text: touched.length > 0 ? list.format(touched).replace(/^./, (first) => first.toUpperCase()) : underWay ? "Nothing yet" : "Nothing" },
  ];
  if (changed) facts.push({ name: "Changed", text: "Partway down. This is how it began" });
  return facts;
}

/** Where a sprite was shown, in dots of the picture from its top left corner. */
export interface Outline {
  left: number;
  top: number;
  width: number;
  height: number;
  /** Whether any of it is in sight. */
  seen: boolean;
}

/** How far the edge of the picture is from where sprites' places count from. */
const LEFT = 8;
/** The places on a line. The last ones are just left of the picture's edge. */
const PLACES = 504;
/** The first line of the picture. A sprite is drawn from the line after the one it starts on. */
const TOP = 16;

/** Around each time one sprite was shown. */
export function outlines(shown: Showing[], sprite: number): Outline[] {
  return shown
    .filter(({ number, x, lines, underWay }) => number === sprite && x < PLACES && (lines > 0 || underWay))
    .map((it) => {
      const { x, line, lines, wide, underWay } = it;
      const left = x + LEFT;
      return {
        // Those that start just before the end of the line go off the left edge.
        left: left > PLACES - 2 * SPRITE.width ? left - PLACES : left,
        top: line + 1 - TOP,
        width: SPRITE.width * (wide ? 2 : 1),
        // The rest of it is still there from the last picture.
        height: underWay ? Math.max(lines, linesOf(it)) : lines,
        seen: isInSight(it),
      };
    });
}

/** The color of each of a sprite's 24 by 21 dots, or null where there is none. */
export function paintSprite({ shape, colors: [own, shared, other], multicolor }: SpriteShown): (number | null)[] {
  return Array.from({ length: SPRITE.width * SPRITE.height }, (_, at) => {
    const byte = shape[at >> 3];
    if (!multicolor) return byte & (0x80 >> (at & 7)) ? own : null;
    return [null, shared, own, other][(byte >> (6 - (at & 6))) & 0b11];
  });
}
