import type { C64, CiaState, TimerState, VicState } from "emu6502-wasm";
import { hex4 } from "./hex";

/** Something a chip is doing, in words. */
export interface Fact {
  name: string;
  text: string;
  /** One of the C64's 16 colors, to show beside it. */
  color?: number;
}

export interface Chip {
  name: string;
  facts: Fact[];
}

const COLORS = [
  "Black", "White", "Red", "Cyan", "Purple", "Green", "Blue", "Yellow",
  "Orange", "Brown", "Light red", "Dark gray", "Medium gray", "Light green", "Light blue", "Light gray",
];

const LINES = 312;
const CYCLES = 63;

/** What the video chip and the timer chips are up to. */
export function describeChips(c64: C64): Chip[] {
  return [
    { name: "Video chip", facts: describeVic(c64.vic, bankOf(c64.cia2)) },
    { name: "Timer chip 1: keyboard, joysticks and IRQ", facts: describeCia(c64.cia1, c64.cyclesPerSecond) },
    { name: "Timer chip 2: serial port and NMI", facts: describeCia(c64.cia2, c64.cyclesPerSecond) },
  ];
}

/** The 16K that the video chip sees. Two pins of the second timer chip say. */
function bankOf({ port_a, direction_a }: CiaState): number {
  // A pin that isn't an output is pulled high.
  const pins = (port_a | ~direction_a) & 3;
  return (3 - pins) * 0x4000;
}

function describeVic({ registers, line, cycle, interrupts }: VicState, bank: number): Fact[] {
  const [control, matched, across, places] = [registers[0x11], registers[0x12], registers[0x16], registers[0x18]];
  const color = (register: number) => {
    const color = registers[register] & 0x0f;
    return { text: COLORS[color], color };
  };
  const stopLine = matched | ((control & 0x80) << 1);
  const allowed = (registers[0x1a] & 1) !== 0;
  const screen = bank + (places >> 4) * 0x0400;
  const shapes = bank + ((places >> 1) & 7) * 0x0800;
  const facts: Fact[] = [
    { name: "Drawing", text: `Line ${line} of ${LINES}, cycle ${cycle} of ${CYCLES}` },
    { name: "Shows", text: describeMode(control, across) },
    { name: "Reads", text: `Characters from ${hex4(screen)}, their shapes from ${hex4(shapes)}` },
    { name: "Border", ...color(0x20) },
    { name: "Background", ...color(0x21) },
    {
      name: "Interrupts",
      text: allowed ? `At line ${stopLine}${line < stopLine ? "" : " of the next picture"}` : "Not allowed",
    },
  ];
  if (interrupts & 1) facts.push({ name: "Waiting", text: "The interrupt for reaching its line" });
  return facts;
}

function describeMode(control: number, across: number): string {
  if (!(control & 0x10)) return "Nothing, it is switched off";
  const [manyColors, bitmap, fourBackgrounds] = [across & 0x10, control & 0x20, control & 0x40];
  const columns = across & 0x08 ? 40 : 38;
  const rows = control & 0x08 ? 25 : 24;
  const size = `${columns} columns and ${rows} rows`;
  if (bitmap) return `A picture dot by dot, in ${size}`;
  if (manyColors) return `Characters in up to four colors, in ${size}`;
  return `Characters${fourBackgrounds ? " on four backgrounds" : ""}, in ${size}`;
}

const EVENTS = ["timer A", "timer B", "the alarm", "the serial port", "the cassette or serial port"];

function describeCia({ timer_a, timer_b, enabled, events }: CiaState, speed: number): Fact[] {
  const list = (bits: number) => EVENTS.filter((_, bit) => bits & (1 << bit)).join(" and ");
  const waiting = events & enabled;
  const facts: Fact[] = [
    { name: "Timer A", text: describeTimer(timer_a, timer_a.control & 0x20 ? 1 : 0, speed) },
    { name: "Timer B", text: describeTimer(timer_b, (timer_b.control >> 5) & 3, speed) },
    { name: "Interrupts", text: enabled & 0x1f ? `From ${list(enabled)}` : "Not allowed" },
  ];
  if (waiting) facts.push({ name: "Waiting", text: `The interrupt from ${list(waiting)}` });
  return facts;
}

/** `source` is what it counts: clock cycles, a pin, timer A, or the last two. */
function describeTimer({ counter, latch, control }: TimerState, source: number, speed: number): string {
  const number = (value: number) => value.toLocaleString("en-US");
  if (!(control & 0x01)) return `Stopped at ${number(counter)}`;
  if (source === 1) return `Waiting for signals from outside, at ${number(counter)}`;
  const cycles = latch + 1;
  if (source > 1) return `At ${number(counter)}, counting how often timer A runs out`;
  if (control & 0x08) return `At ${number(counter)}, counting down once`;
  const often = speed / cycles;
  const rate = often >= 1.5 ? `${number(Math.round(often))} times a second` : "about once a second";
  return `At ${number(counter)}, counting down from ${number(latch)}, ${rate}`;
}
