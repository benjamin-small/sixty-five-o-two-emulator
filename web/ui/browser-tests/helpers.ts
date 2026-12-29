import { readFileSync } from "node:fs";
import { expect, type Page } from "@playwright/test";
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
  "deep-roots": readLabels("deep-roots"),
  "night-train": readLabels("night-train"),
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
