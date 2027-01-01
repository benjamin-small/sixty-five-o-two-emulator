import { expect, type Page } from "@playwright/test";
import type { Pc } from "emu6502-wasm-pc";
import { file, open } from "./helpers";

declare global {
  interface Window {
    /** The PC on the page, while one is on. */
    pc: Pc;
  }
}

/** Open the page on a DOS program that comes with it. */
export async function openPc(page: Page, program = "keepers-light") {
  await page.goto(`./#program=${program}`);
  await page.getByRole("application", { name: /^PC screen/ }).waitFor();
}

/** What the PC's screen says. */
export const pcText = (page: Page) => page.evaluate(() => (window.pc.text() ?? []).map((row) => row.trimEnd()).join("\n").trim());

/** Which keys the PC takes to be down. */
export const held = (page: Page) => page.evaluate(() => window.pc.keyboard.held);

/** Where Keeper's Light keeps its variables: after DOS, its own header, and its code. See KEEPER.MAP. */
const DATA = (0x752 + 0xe4) * 16;
/** Whether Keeper's Light is playing by itself. */
export const isDemo = (page: Page) => page.evaluate((at) => window.pc.peek(at), DATA + 0x2e8);
/** Wait until it shows its first picture, as it takes no keys before that. */
export const gameBegins = (page: Page) => expect.poll(() => page.evaluate(() => window.pc.ticks)).toBeGreaterThan(8_000_000);
/** Which way its lamp points. */
export const angle = (page: Page) => page.evaluate((at) => window.pc.peek(at) + 256 * window.pc.peek(at + 1), DATA + 0x2e3);

export const com = (name: string, ...bytes: (number | string)[]) =>
  file(name, Buffer.concat(bytes.map((it) => (typeof it === "string" ? Buffer.from(it) : Buffer.from([it])))));

/** Prints what someone types, for ever: MOV AH,1; INT 21; JMP back. */
export const TYPEWRITER = com("TYPE.COM", 0xb4, 0x01, 0xcd, 0x21, 0xeb, 0xfa);

/** Writes "OK" in GAME.SAV and ends. */
export const SAVER = com(
  "SAVER.COM",
  0xb4, 0x3c, 0x31, 0xc9, 0xba, 0x20, 0x01, 0xcd, 0x21, // MOV AH,3C; XOR CX,CX; MOV DX,0120; INT 21: make it
  0x93, 0xb4, 0x40, 0xb9, 0x02, 0x00, 0xba, 0x29, 0x01, 0xcd, 0x21, // XCHG AX,BX; MOV AH,40; MOV CX,2; MOV DX,0129; INT 21
  0xb8, 0x00, 0x4c, 0xcd, 0x21, // MOV AX,4C00; INT 21: end
  0, 0, 0, 0, 0, 0, 0, "GAME.SAV\0OK",
);

/** Prints LEVEL.DAT, which ends with a dollar sign, and then what was typed after its name. */
export const READER = com(
  "READER.COM",
  0xb8, 0x00, 0x3d, 0xba, 0x30, 0x01, 0xcd, 0x21, // MOV AX,3D00; MOV DX,0130; INT 21: open it
  0x93, 0xb4, 0x3f, 0xb9, 0x40, 0x00, 0xba, 0x50, 0x01, 0xcd, 0x21, // XCHG AX,BX; MOV AH,3F; MOV CX,40; MOV DX,0150; INT 21
  0xb4, 0x09, 0xcd, 0x21, // MOV AH,9; INT 21: print it
  0xb4, 0x40, 0xbb, 0x01, 0x00, 0x8a, 0x0e, 0x80, 0x00, 0xba, 0x81, 0x00, 0xcd, 0x21, // and what is at 0081
  0xb4, 0x08, 0xcd, 0x21, // MOV AH,8; INT 21: wait for a key
  0xcd, 0x20, // INT 20: end
  0, 0, 0, 0, 0, "LEVEL.DAT\0",
);

/** Choose files with the page's input for DOS programs. This opens the page first, if it isn't. */
export async function choose(page: Page, files: ReturnType<typeof file>[]) {
  if (page.url() === "about:blank") await open(page);
  await page.getByRole("button", { name: /Choose what runs/ }).click();
  await page.getByLabel("Open a DOS program").setInputFiles(files);
}

/** Choose files that have one program among them, and wait for it. */
export async function run(page: Page, ...files: ReturnType<typeof file>[]) {
  await choose(page, files);
  await expect(page.getByRole("dialog")).toBeHidden();
  await page.getByRole("application", { name: /^PC screen/ }).waitFor();
}
