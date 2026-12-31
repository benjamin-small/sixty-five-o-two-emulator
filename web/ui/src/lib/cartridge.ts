import type { BankWindow, ChipName, MirroringName, Nes, Switch } from "emu6502-wasm";
import type { Fact } from "./chips";
import { COMPUTERS } from "./computers";

/** How the video chip's screens are arranged, in words. */
const SCREENS: Record<MirroringName, string> = {
  Horizontal: "Two, one above the other",
  Vertical: "Two, side by side",
  FirstOnly: "Only the first",
  SecondOnly: "Only the second",
  FourScreens: "Four, two by two",
  Chosen: "Chosen one by one",
};

const ORDER = ["first", "second", "third", "fourth"];

/** The same for a console, with which is where if the game chose each. */
export function describeScreens({ mirroring, screens }: Nes): string {
  const chosen = mirroring === "Chosen" ? `: ${screens.map((screen) => ORDER[screen]).join(", ")}` : "";
  return SCREENS[mirroring] + chosen;
}

/** What each board is for, for people who have never seen one. */
const BOARDS: Record<string, string> = {
  NROM: "No switching. Everything fits at once",
  MMC1: "Nintendo's first switching chip. It takes everything one bit at a time",
  UxROM: "Switches the first half of the program, by one write",
  CNROM: "Switches all the shapes at once",
  MMC3: "Switches small pieces, and counts the picture's lines",
  AxROM: "Switches the whole program at once",
  GxROM: "Switches the whole program and all the shapes, by one write",
  "Color Dreams": "Switches the whole program and all the shapes, by one write",
  BNROM: "Switches the whole program at once",
  "NINA-001": "Switches the whole program and each half of the shapes, by writes to its memory",
  Camerica: "Switches the first half of the program, by one write",
  DxROM: "Switches small pieces. It came before the MMC3",
  MMC2: "The picture switches its own shapes, as it is drawn",
  MMC4: "The picture switches its own shapes, as it is drawn",
  TxSROM: "An MMC3 that also picks which screen shows in each place",
  TQROM: "An MMC3 with shapes in ROM and in memory",
};

/** `16 KB`, or bytes for less than one. */
export const sizeInWords = (bytes: number) => (bytes % 1024 === 0 ? `${bytes / 1024} KB` : `${bytes} bytes`);

/** The cartridge's board, and what it is up to. */
export function describeBoard(nes: Nes): Fact[] {
  const { board, boardName } = nes;
  const facts: Fact[] = [{ name: "Board", text: `${boardName}. ${BOARDS[boardName] ?? ""}`.trim() }];
  if (board.kind === "Mmc1") {
    facts.push({ name: "Has heard", text: `${board.count} of the 5 bits it needs` });
  }
  if (board.kind === "Mmc3" || board.kind === "Txsrom" || board.kind === "Tqrom") {
    const lines = `${board.counter} ${board.counter === 1 ? "line" : "lines"} left`;
    facts.push({ name: "Counter", text: board.enabled ? `${lines}, then it interrupts` : `${lines}, but it won't interrupt` });
    if (board.interrupting) facts.push({ name: "Waiting", text: "The interrupt for having counted its lines" });
  }
  return facts;
}

/** A half of the shapes that the picture itself can switch between two banks. */
export interface Choice {
  /** Where that half starts, as the video chip sees it. */
  start: number;
  banks: number[];
  /** Which of the two is showing: 0 after shape FD was drawn, 1 after FE. */
  picked: number;
}

/** Both halves' choices, on the boards that have them. */
export function findChoices(nes: Nes): Choice[] {
  const { board, chipSizes } = nes;
  if (board.kind !== "Mmc2" && board.kind !== "Mmc4") return [];
  const HALF = 0x1000;
  const count = Math.max(1, Math.floor((chipSizes.PictureRom || chipSizes.PictureRam) / HALF));
  return board.picture_banks.map((banks, half) => ({
    start: half * HALF,
    banks: banks.map((bank) => bank % count),
    picked: Number(board.second[half]),
  }));
}

/** One chip's banks, and which of them are where. */
export interface ChipMap {
  chip: ChipName;
  /** How many bytes each of its banks has. */
  bankSize: number;
  banks: Bank[];
  windows: Window[];
}

export interface Bank {
  number: number;
  /** Where it starts in the chip. */
  offset: number;
  /** In view now, in view at some point in the last picture, or neither. */
  use: "now" | "lately" | "";
}

export interface Window extends BankWindow {
  /** It was switched a moment ago. */
  isFresh: boolean;
}

/** How long a switch counts as fresh, in seconds of the console's time. */
const FRESH_SECONDS = 0.4;

/**
 * The chips the processor's or the video chip's windows look into. A board can have shapes
 * on two chips, and both are listed even if every window looks into one of them.
 */
export function mapChips(nes: Nes, windows: BankWindow[], switches: Switch[]): ChipMap[] {
  const sizes = nes.chipSizes;
  const now = nes.cpu.cycles;
  const lately = switches.filter(({ cycle }) => now - cycle <= COMPUTERS.nes.pictureCycles);
  const fresh = switches.filter(({ cycle }) => now - cycle <= FRESH_SECONDS * nes.cyclesPerSecond);
  const choices = findChoices(nes).flatMap(({ banks }) => banks);
  const isPicture = windows[0].chip.startsWith("Picture");
  const chips = isPicture
    ? (["PictureRom", "PictureRam"] as const).filter((chip) => sizes[chip] > 0)
    : [...new Set(windows.map(({ chip }) => chip))];
  return chips.map((chip) => {
    const here = windows.filter((window) => window.chip === chip);
    const bankSize = (here[0] ?? windows[0]).size;
    const showing = new Set(here.map(({ offset }) => offset));
    const showed = new Set(
      lately.flatMap(({ from, from_chip, window }) => [
        ...(from_chip === chip ? [from * window.size] : []),
        ...(window.chip === chip ? [window.offset] : []),
      ]),
    );
    // The picture goes between these as it is drawn, and nothing lists when.
    if (chip.startsWith("Picture")) for (const bank of choices) showed.add(bank * bankSize);
    return {
      chip,
      bankSize,
      banks: Array.from({ length: Math.max(1, Math.ceil(sizes[chip] / bankSize)) }, (_, number) => {
        const offset = number * bankSize;
        return { number, offset, use: showing.has(offset) ? "now" : showed.has(offset) ? "lately" : "" } as const;
      }),
      windows: here.map((window) => ({
        ...window,
        isFresh: fresh.some((it) => it.window.chip === chip && it.window.start === window.start),
      })),
    };
  });
}

/** Bytes for one of the video chip's shapes, which is 8 by 8 dots. */
export const SHAPE = 16;

/** The color, from 0 to 3, of each dot in a shape. */
export function dotsOf(shapes: Uint8Array, at: number): Uint8Array {
  const dots = new Uint8Array(64);
  for (let dot = 0; dot < 64; dot++) {
    const [row, bit] = [dot >> 3, 7 - (dot & 7)];
    dots[dot] = ((shapes[at + row] >> bit) & 1) | (((shapes[at + row + 8] >> bit) & 1) << 1);
  }
  return dots;
}

/** What `findUses` says of a shape that isn't on the screen. */
export const UNUSED = 0xff;

/**
 * Which of the eight sets of colors each of the 512 shapes is drawn with, going
 * by the screens and the sprites. Where several are, the last one counts.
 */
export function findUses(nes: Nes): Uint8Array {
  const { control, sprites } = nes.ppu;
  const uses = new Uint8Array(512).fill(UNUSED);
  const background = control & 0x10 ? 256 : 0;
  const [ACROSS, SCREEN, COLORS] = [32, 0x400, 0x3c0];
  const screens = nes.peekPictureRange(0x2000, 4 * SCREEN);
  for (let screen = 0; screen < screens.length; screen += SCREEN) {
    for (let place = 0; place < COLORS; place++) {
      const [row, column] = [Math.floor(place / ACROSS), place % ACROSS];
      const colors = screens[screen + COLORS + (row >> 2) * 8 + (column >> 2)];
      const corner = (row & 2) * 2 + (column & 2);
      uses[background + screens[screen + place]] = (colors >> corner) & 3;
    }
  }
  const isTall = (control & 0x20) !== 0;
  for (let at = 0; at < sprites.length; at += 4) {
    const [line, shape, attributes] = sprites.subarray(at, at + 3);
    if (line >= 0xef) continue;
    const set = 4 + (attributes & 3);
    if (isTall) {
      const top = (shape & 1) * 256 + (shape & 0xfe);
      uses[top] = uses[top + 1] = set;
    } else {
      uses[(control & 0x08 ? 256 : 0) + shape] = set;
    }
  }
  return uses;
}
