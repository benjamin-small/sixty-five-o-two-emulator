import { type C64, type CiaState, type ControllerState, Nes, type PpuState, type SpriteShown, type TimerState, type VicState } from "emu6502-wasm";
import { describeBoard, describeScreens } from "./cartridge";
import type { Computer } from "./computers";
import { hex2, hex4 } from "./hex";
import { describeFilter } from "./sid";
import { describeVoices } from "./sound-chip";
import { spritesNow, summarize } from "./video";

/** What explains something: an entry, or `board` for the cartridge's, and which address it is about if there are several like it. */
export interface About {
  id: string;
  at?: number;
}

/** Something a chip is doing, in words. */
export interface Fact {
  name: string;
  about?: About;
  text: string;
  /** One of the computer's colors, to show beside it. */
  color?: number;
}

export interface Chip {
  name: string;
  about?: About;
  facts: Fact[];
}

/** What people call the C64's colors. */
export const COLORS = [
  "Black", "White", "Red", "Cyan", "Purple", "Green", "Blue", "Yellow",
  "Orange", "Brown", "Light red", "Dark gray", "Medium gray", "Light green", "Light blue", "Light gray",
];

const LINES = 312;
const CYCLES = 63;

/** What the chips besides the processor are up to. */
export function describeChips(computer: Computer): Chip[] {
  if (computer instanceof Nes) {
    return [
      { name: "Video chip", about: { id: "nes/video-chip" }, facts: describePpu(computer.ppu, describeScreens(computer)) },
      { name: "Sound chip", about: { id: "nes/sound-and-controllers" }, facts: describeSound(computer) },
      { name: "Cartridge", about: { id: "nes/cartridge" }, facts: describeBoard(computer) },
      { name: "Controller", about: { id: "nes/controller" }, facts: describeController(computer.controller1) },
    ];
  }
  return [
    { name: "Video chip", about: { id: "c64/video-chip" }, facts: describeVic(computer.vic, bankOf(computer.cia2), computer.spritesInPicture()) },
    { name: "Timer chip 1", about: { id: "c64/timer-1" }, facts: describeCia(computer.cia1, 0xdc00, computer.cyclesPerSecond) },
    { name: "Timer chip 2", about: { id: "c64/timer-2" }, facts: describeCia(computer.cia2, 0xdd00, computer.cyclesPerSecond) },
    { name: "Sound chip", about: { id: "c64/sound-chip" }, facts: describeSid(computer) },
  ];
}

/** The 16K that the video chip sees. Two pins of the second timer chip say. */
export function bankOf({ port_a, direction_a }: CiaState): number {
  // A pin that isn't an output is pulled high.
  const pins = (port_a | ~direction_a) & 3;
  return (3 - pins) * 0x4000;
}

function describeVic(vic: VicState, bank: number, shown: SpriteShown[]): Fact[] {
  const { registers, line, cycle, interrupts } = vic;
  const [control, matched, across, places] = [registers[0x11], registers[0x12], registers[0x16], registers[0x18]];
  const color = (register: number) => {
    const color = registers[register] & 0x0f;
    return { text: COLORS[color], color };
  };
  const stopLine = matched | ((control & 0x80) << 1);
  const allowed = (registers[0x1a] & 1) !== 0;
  const { screen, dots } = whereItReads(vic, bank);
  const shapes = bank + ((places >> 1) & 7) * 0x0800;
  const reads =
    control & 0x20
      ? `Dots from ${hex4(dots)}, their colors from ${hex4(screen)}${across & 0x10 ? " and color memory" : ""}`
      : `Characters from ${hex4(screen)}, their shapes from ${hex4(shapes)}`;
  const facts: Fact[] = [
    { name: "Drawing", about: { id: "c64/line" }, text: `Line ${line} of ${LINES}, cycle ${cycle} of ${CYCLES}` },
    { name: "Shows", about: { id: "c64/d011" }, text: describeMode(control, across) },
    { name: "Reads", about: { id: "c64/d018" }, text: reads },
    { name: "Sprites", about: { id: "c64/sprite" }, text: summarize(vic, shown) },
    { name: "Border", about: { id: "c64/d020" }, ...color(0x20) },
    { name: "Background", about: { id: "c64/d021" }, ...color(0x21) },
    {
      name: "Interrupts",
      about: { id: "c64/d01a" },
      text: allowed ? `At line ${stopLine}${line < stopLine ? "" : " of the next picture"}` : "Not allowed",
    },
  ];
  if (interrupts & 1) facts.push({ name: "Waiting", about: { id: "c64/d019" }, text: "The interrupt for reaching its line" });
  return facts;
}

/** Where the video chip finds the screen's characters, or a bitmap's colors, and a bitmap's dots if it shows one. */
export function whereItReads({ registers }: VicState, bank: number): { screen: number; dots: number; isBitmap: boolean } {
  const places = registers[0x18];
  return {
    screen: bank + (places >> 4) * 0x0400,
    dots: bank + ((places >> 3) & 1) * 0x2000,
    isBitmap: (registers[0x11] & 0x20) !== 0,
  };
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

function describeCia({ timer_a, timer_b, enabled, events }: CiaState, start: number, speed: number): Fact[] {
  const list = (bits: number) => EVENTS.filter((_, bit) => bits & (1 << bit)).join(" and ");
  const waiting = events & enabled;
  const interrupts = { id: "c64/dc0d", at: start + 0x0d };
  const facts: Fact[] = [
    { name: "Timer A", about: { id: "c64/dc0e", at: start + 0x0e }, text: describeTimer(timer_a, timer_a.control & 0x20 ? 1 : 0, speed) },
    { name: "Timer B", about: { id: "c64/dc0f", at: start + 0x0f }, text: describeTimer(timer_b, (timer_b.control >> 5) & 3, speed) },
    { name: "Interrupts", about: interrupts, text: enabled & 0x1f ? `From ${list(enabled)}` : "Not allowed" },
  ];
  if (waiting) facts.push({ name: "Waiting", about: interrupts, text: `The interrupt from ${list(waiting)}` });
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

/** How the video chip draws, from its registers. */
function describePpu(ppu: PpuState, screens: string): Fact[] {
  const { control, mask, line, dot, palette } = ppu;
  const [background, sprites] = [mask & 0x08, mask & 0x10];
  const shows = background && sprites ? "Background and sprites" : background ? "Background only" : "Sprites only";
  const shapes = (bit: number) => hex4(control & bit ? 0x1000 : 0);
  const tall = (control & 0x20) !== 0;
  const inUse = countSprites(ppu.sprites);
  const facts: Fact[] = [
    { name: "Drawing", about: { id: "nes/pause" }, text: line >= 240 ? `Nothing. The picture is done, at line ${line} of 262` : `Line ${line} of 262, dot ${dot} of 341` },
    { name: "Shows", about: { id: "nes/2001" }, text: background || sprites ? shows : "Nothing, it is switched off" },
    { name: "Shapes", about: { id: "nes/2000" }, text: `Background from ${shapes(0x10)}, sprites from ${tall ? "both" : shapes(0x08)}` },
    { name: "Sprites", about: { id: "nes/sprite" }, text: `${inUse} of 64 on the screen, each 8 by ${tall ? 16 : 8} dots` },
    { name: "Screens", about: { id: "nes/screens" }, text: screens },
    { name: "Backdrop", about: { id: "nes/colors" }, text: `Color ${hex2(palette[0] & 0x3f)}`, color: palette[0] & 0x3f },
    { name: "Interrupts", about: { id: "nes/2000" }, text: control & 0x80 ? "After each picture" : "Not allowed" },
  ];
  if (ppu.sprite_zero_hit) facts.push({ name: "Noticed", about: { id: "nes/2002" }, text: "The first sprite touched the background" });
  return facts;
}

/** Programs put the ones they don't need below the picture. */
function countSprites(sprites: Uint8Array): number {
  let count = 0;
  for (let at = 0; at < sprites.length; at += 4) if (sprites[at] < 0xef) count++;
  return count;
}

/** What explains each voice of an NES, in the order of `nes.voices`. */
export const NES_VOICES = ["nes/pulse", "nes/pulse", "nes/triangle", "nes/noise", "nes/recording", "mmc5/voices", "mmc5/voices", "mmc5/voices"];

/** What each voice plays, as in the Sound panel. */
function voicesAsFacts(computer: Computer): Fact[] {
  return describeVoices(computer).map(({ name, note, pitch, volume, level, words }) => {
    const sound = [note, pitch, volume && `volume ${volume} of 15`, level && `level ${level} of 255`].filter(Boolean).join(", ");
    return { name, text: sound ? `${sound}. ${words}` : words };
  });
}

const describeSid = (c64: C64): Fact[] => [
  ...voicesAsFacts(c64).map((fact) => ({ ...fact, about: { id: "c64/voice" } })),
  { name: "Filter", about: { id: "c64/filter" }, text: describeFilter(c64).words },
];

/** What each voice plays, as in the Sound panel, and what else programs use this chip for: keeping time. */
function describeSound(nes: Nes): Fact[] {
  const { recording, frame_control, interrupting } = nes.apu;
  const facts: Fact[] = voicesAsFacts(nes).map((fact, index) => ({ ...fact, about: { id: NES_VOICES[index] } }));
  facts.push({ name: "Interrupts", about: { id: "nes/4017" }, text: frame_control & 0xc0 ? "Not allowed" : "60 times a second" });
  if (interrupting || recording.interrupting) facts.push({ name: "Waiting", about: { id: "nes/4015" }, text: "An interrupt" });
  return facts;
}

/** The order the buttons are sent in, one with each read. */
const BUTTONS = [
  ["a", "A"], ["b", "B"], ["select", "Select"], ["start", "Start"],
  ["up", "Up"], ["down", "Down"], ["left", "Left"], ["right", "Right"],
] as const;

function describeController({ buttons }: ControllerState): Fact[] {
  const held = BUTTONS.filter(([button]) => buttons[button]).map(([, name]) => name);
  return [{ name: "Held", about: { id: "nes/4016" }, text: held.join(", ") || "Nothing" }];
}
