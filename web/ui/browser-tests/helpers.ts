import { readFileSync } from "node:fs";
import { expect, type Locator, type Page } from "@playwright/test";
import type { C64, Nes } from "emu6502-wasm";

declare global {
  interface Window {
    /** The machine on the page, which the page puts here for everyone. */
    c64: C64;
    /** The same, while it is an NES. */
    nes: Nes;
  }
}

export const VIEWS = ["play", "split", "inside"] as const;

/** The game that the page opens on. */
const FIRST = "turnip-patrol";

/** Open the page and wait until the machine is there. Without a game, it is the first. */
export async function open(page: Page, view?: (typeof VIEWS)[number], game?: keyof typeof LABELS) {
  const place = [view && `view=${view}`, game && `program=${game}`].filter(Boolean);
  await page.goto(place.length > 0 ? `./#${place.join("&")}` : "./");
  await page.getByRole("application").waitFor();
}

export const cycles = (page: Page) => page.evaluate(() => (window.c64 ?? window.nes).cpu.cycles);

/** One of a game's variables, by name. */
export async function variable(page: Page, name: string, game: keyof typeof LABELS = FIRST) {
  const address = LABELS[game][name];
  return page.evaluate((address) => (window.c64 ?? window.nes).peek(address), address);
}

const LABELS = {
  "pellet-eater": readLabels("pellet-eater"),
  "turnip-patrol": readLabels("turnip-patrol"),
  "koi-pond": readLabels("koi-pond"),
  "deep-roots": readLabels("deep-roots"),
  "night-train": readLabels("night-train"),
  "stained-glass": readLabels("stained-glass"),
};

function readLabels(game: string): Record<string, number> {
  const lines = readFileSync(`../../crates/roms/${game}/${game}.labels`, "utf8").trim().split("\n");
  // Names that only one of a cartridge's banks has aren't needed here.
  return Object.fromEntries(lines.filter((line) => !/^\d+:/.test(line)).map((line) => line.split(" ")).map(([address, name]) => [name, parseInt(address, 16)]));
}

/** Wait for a game someone just started to let them move. */
export async function playBegins(page: Page, game: keyof typeof LABELS = FIRST) {
  // Both games number these the same.
  const GET_READY = 1;
  const PLAYING = 0;
  const often = { intervals: [50] };
  await expect.poll(() => variable(page, "demo", game), often).toBe(0);
  // The demo was playing too, so first see the new game make us wait.
  await expect.poll(() => variable(page, "mode", game), often).toBe(GET_READY);
  await expect.poll(() => variable(page, "mode", game), often).toBe(PLAYING);
}

/** What the C64's screen says. */
export const text = (page: Page) => page.evaluate(() => window.c64.text().map((row) => row.trimEnd()).join("\n"));

/** Open BASIC by its address, ready for typing. */
export async function openBasic(page: Page, view: (typeof VIEWS)[number] = "play") {
  await page.goto(`./#view=${view}&program=basic`);
  await page.getByRole("application").waitFor();
  await expect.poll(() => text(page)).toContain("READY.");
}

/** Wait for the program that comes with BASIC to fill a row. */
export async function mazeBegins(page: Page) {
  // The slanted lines it draws with have no place in ordinary text.
  await expect.poll(() => text(page)).toMatch(/·{40}/);
}

/** A `.prg` file for the page's file inputs. */
export const prg = (name: string, ...bytes: number[]) => file(name, Buffer.from(bytes));

/** Any file for them. */
export const file = (name: string, buffer: Buffer) => ({ name, mimeType: "application/octet-stream", buffer });

// The most a C64's video chip can be asked to draw: eight sprites as big as they get, on
// almost every line, over a bitmap.
const BUSY = prg(
  "busy.prg", 0x00, 0xc0,
  0x78, //                         SEI: or an interrupt makes it miss a line now and then
  0xa9, 0x3b, 0x8d, 0x11, 0xd0, // LDA #$3B, STA $D011: a bitmap
  0xa9, 0x18, 0x8d, 0x18, 0xd0, // LDA #$18, STA $D018: at $2000
  0xa2, 0x0e, //                   LDX #14: place the sprites across the screen
  0x8a, 0x0a, 0x0a, 0x0a, 0x0a, // TXA, ASL A four times
  0x69, 0x18, 0x9d, 0x00, 0xd0, // ADC #24, STA $D000,X
  0xca, 0xca, 0x10, 0xf2, //       DEX, DEX, BPL to TXA
  0xa9, 0xff, 0x8d, 0x15, 0xd0, // LDA #$FF, STA $D015: all on
  0x8d, 0x17, 0xd0, 0x8d, 0x1d, 0xd0, 0x8d, 0x1c, 0xd0, // tall, wide and multicolor
  0xa2, 0x05, //                   LDX #5: go down the screen
  0xbd, 0x44, 0xc0, //             LDA $C044,X
  0xcd, 0x12, 0xd0, 0xd0, 0xfb, // CMP $D012, BNE back to it: wait for a line
  0xbd, 0x4a, 0xc0, 0xa0, 0x0e, // LDA $C04A,X, LDY #14
  0x99, 0x01, 0xd0, 0x88, 0x88, 0x10, 0xf9, // STA $D001,Y, DEY, DEY, BPL: use them all again
  0xca, 0x10, 0xe9, 0x30, 0xe5, // DEX, BPL to the next line, BMI to the first
  250, 208, 166, 124, 82, 60, //   the lines to wait for, last one first
  30, 240, 198, 156, 114, 72, //   and where the sprites go next
);

/** Load that program into a page that is open. Returns how many lines have all eight. */
export async function openBusy(page: Page): Promise<number> {
  await page.getByRole("button", { name: /Choose what runs/ }).click();
  await page.getByLabel("Open a .prg file").setInputFiles(BUSY);
  await expect(page.getByRole("dialog")).toBeHidden();
  return page.evaluate(() => {
    const { c64 } = window;
    c64.writeRam(0x2fc0, new Uint8Array(64).fill(0xff)); // a solid shape
    c64.writeRam(0x07f8, new Uint8Array(8).fill(0xbf)); // for all of them
    for (let frame = 0; frame < 3; frame++) c64.runFrame();
    let lines = 0;
    for (let line = 0; line < 312; line++) {
      if (c64.vic.sprites.every((sprite) => sprite.fetching)) lines++;
      c64.run(63);
    }
    return lines;
  });
}

/** A `.prg` file that gives the C64's sound chip these numbers, and does nothing more. */
export const tune = (chip: Record<number, number>) =>
  prg(
    "tune.prg", 0x00, 0xc0,
    0x78, 0xa2, 0x18, //       SEI, LDX #24
    0xbd, 0x0f, 0xc0, //       LDA $C00F,X
    0x9d, 0x00, 0xd4, //       STA $D400,X
    0xca, 0x10, 0xf7, //       DEX, BPL to LDA
    0x4c, 0x0c, 0xc0, //       JMP to itself
    ...Array.from({ length: 25 }, (_, register) => chip[register] ?? 0),
  );

/** The usual letters, and wide ones, as many computers with Linux have. */
export const LETTERS = [null, "Verdana, 'DejaVu Sans'"];

/** How big the whole page is with those letters. */
export function sizeWith(page: Page, letters: string | null) {
  return page.evaluate(async (letters) => {
    document.documentElement.style.setProperty("--sans", letters);
    for (let frame = 0; frame < 2; frame++) await new Promise(requestAnimationFrame);
    return [document.documentElement.scrollWidth, document.documentElement.scrollHeight];
  }, letters);
}

/** Where the page says why it paused, or what it is waiting for. */
export const why = (page: Page) => page.getByRole("region", { name: "Status" }).getByRole("status");

/** The line of code after another, passing over the name that may be between them. */
export const after = (line: Locator) => line.locator("xpath=following-sibling::*[@role='option'][1]");
