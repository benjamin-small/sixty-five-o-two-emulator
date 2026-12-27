import { readFileSync } from "node:fs";
import { expect, type Page } from "@playwright/test";
import type { C64 } from "emu6502-wasm";

declare global {
  interface Window {
    /** The machine on the page, which the page puts here for everyone. */
    c64: C64;
  }
}

export const VIEWS = ["play", "split", "inside"] as const;

/** Open the page and wait until the C64 is there. */
export async function open(page: Page, view?: (typeof VIEWS)[number]) {
  await page.goto(view ? `./#view=${view}` : "./");
  await page.getByRole("application").waitFor();
}

export const cycles = (page: Page) => page.evaluate(() => window.c64.cpu.cycles);

/** One of Pellet Eater's variables, by name. */
export async function variable(page: Page, name: string) {
  const address = LABELS[name];
  return page.evaluate((address) => window.c64.peek(address), address);
}

const LABELS: Record<string, number> = Object.fromEntries(
  readFileSync("../../crates/roms/pellet-eater/pellet-eater.labels", "utf8")
    .trim()
    .split("\n")
    .map((line) => line.split(" "))
    .map(([address, name]) => [name, parseInt(address, 16)]),
);

/** Wait for a game someone just started to let them move. */
export async function playBegins(page: Page) {
  const GET_READY = 1;
  const PLAYING = 0;
  const often = { intervals: [50] };
  await expect.poll(() => variable(page, "demo"), often).toBe(0);
  // The demo was playing too, so first see the new game make us wait.
  await expect.poll(() => variable(page, "mode"), often).toBe(GET_READY);
  await expect.poll(() => variable(page, "mode"), often).toBe(PLAYING);
}

/** A `.prg` file for the page's file inputs. */
export const prg = (name: string, ...bytes: number[]) => ({
  name,
  mimeType: "application/octet-stream",
  buffer: Buffer.from(bytes),
});
