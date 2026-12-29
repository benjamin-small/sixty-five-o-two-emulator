import { expect, type Page, test } from "@playwright/test";
import { open, prg, VIEWS } from "./helpers";
import { putEarsIn } from "./speakers";

const REAL_TIME = { c64: 985_248, nes: 1_789_773 };

// The computers that run CI are slow enough already.
const SLOWDOWN = process.env.CI ? 1 : 4;

/** The machine's speed over ten seconds, where 1 is a real one's. */
async function speed(page: Page): Promise<number> {
  const session = await page.context().newCDPSession(page);
  await session.send("Emulation.setCPUThrottlingRate", { rate: SLOWDOWN });
  await page.waitForTimeout(500);
  const { computer, cycles, seconds } = await page.evaluate(async () => {
    // Measure from one refresh to another, as that is when it runs.
    const refresh = () => new Promise<number>((done) => requestAnimationFrame(done));
    const from = await refresh();
    const { cpu } = window.c64 ?? window.nes;
    const before = cpu.cycles;
    let now = from;
    while (now - from < 10_000) now = await refresh();
    return { computer: window.nes ? ("nes" as const) : ("c64" as const), cycles: (window.c64 ?? window.nes).cpu.cycles - before, seconds: (now - from) / 1000 };
  });
  return cycles / (seconds * REAL_TIME[computer]);
}

for (const view of VIEWS) test(`${view} keeps real speed for ten seconds on a computer ${SLOWDOWN} times slower`, async ({ page }) => {
  await open(page, view);
  expect(Math.abs((await speed(page)) - 1)).toBeLessThan(0.02);
});

for (const view of VIEWS) test(`an NES in ${view} keeps real speed on a computer ${SLOWDOWN} times slower, and its sound has no gaps`, async ({ page }) => {
  await putEarsIn(page);
  // The busier of the two, which switches banks several times a picture.
  await open(page, view, "night-train");
  await page.getByRole("button", { name: "Sound off" }).click();
  await expect.poll(() => page.evaluate(() => window.ears.waiting.at(-1) ?? 0)).toBeGreaterThan(0);
  // Not while the computer is only now becoming slower.
  setTimeout(() => page.evaluate(() => (window.ears.waiting = [])), 1000);
  expect(Math.abs((await speed(page)) - 1)).toBeLessThan(0.02);
  const waiting = await page.evaluate(() => window.ears.waiting);
  // About fifty reports a second. Null is a gap.
  expect(waiting.length).toBeGreaterThan(300);
  expect(waiting.filter((seconds) => seconds === null)).toEqual([]);
});

// The most a C64's video chip can be asked to draw: eight sprites as big as they get, on
// almost every line, over a bitmap.
const BUSY = prg(
  "busy.prg", 0x00, 0xc0,
  0xa9, 0x3b, 0x8d, 0x11, 0xd0, // LDA #$3B, STA $D011: a bitmap
  0xa9, 0x18, 0x8d, 0x18, 0xd0, // LDA #$18, STA $D018: at $2000
  0xa2, 0x0e, //                   LDX #14: place the sprites across the screen
  0x8a, 0x0a, 0x0a, 0x0a, 0x0a, // TXA, ASL A four times
  0x69, 0x18, 0x9d, 0x00, 0xd0, // ADC #24, STA $D000,X
  0xca, 0xca, 0x10, 0xf2, //       DEX, DEX, BPL to TXA
  0xa9, 0xff, 0x8d, 0x15, 0xd0, // LDA #$FF, STA $D015: all on
  0x8d, 0x17, 0xd0, 0x8d, 0x1d, 0xd0, 0x8d, 0x1c, 0xd0, // tall, wide and multicolor
  0xa2, 0x05, //                   LDX #5: go down the screen
  0xbd, 0x43, 0xc0, //             LDA $C043,X
  0xcd, 0x12, 0xd0, 0xd0, 0xfb, // CMP $D012, BNE back to it: wait for a line
  0xbd, 0x49, 0xc0, 0xa0, 0x0e, // LDA $C049,X, LDY #14
  0x99, 0x01, 0xd0, 0x88, 0x88, 0x10, 0xf9, // STA $D001,Y, DEY, DEY, BPL: use them all again
  0xca, 0x10, 0xe9, 0x30, 0xe5, // DEX, BPL to the next line, BMI to the first
  250, 208, 166, 124, 82, 60, //   the lines to wait for, last one first
  30, 240, 198, 156, 114, 72, //   and where the sprites go next
);

for (const view of VIEWS) test(`eight sprites on almost every line in ${view} keep real speed on a computer ${SLOWDOWN} times slower`, async ({ page }) => {
  await open(page, view);
  await page.getByRole("button", { name: /Choose what runs/ }).click();
  await page.getByLabel("Open a .prg file").setInputFiles(BUSY);
  await expect(page.getByRole("dialog")).toBeHidden();
  const busyLines = await page.evaluate(() => {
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
  expect(busyLines).toBeGreaterThan(240);
  expect(Math.abs((await speed(page)) - 1)).toBeLessThan(0.02);
});

test(`the Tiles panel keeps real speed on a computer ${SLOWDOWN} times slower`, async ({ page }) => {
  await open(page, "inside", "night-train");
  await page.getByRole("tab", { name: "Tiles" }).click();
  expect(Math.abs((await speed(page)) - 1)).toBeLessThan(0.02);
});

test(`watching a byte keeps real speed on a computer ${SLOWDOWN} times slower`, async ({ page }) => {
  await open(page);
  await page.getByRole("button", { name: "Console" }).click();
  await expect(page.locator(".xterm-rows")).toContainText("Try:");
  // Nothing uses this byte, so nothing stops it.
  await page.keyboard.type("watch 02ff");
  await page.keyboard.press("Enter");
  await expect(page.locator(".xterm-rows")).toContainText("Will pause when 02FF");
  expect(Math.abs((await speed(page)) - 1)).toBeLessThan(0.02);
});

test(`a hundred breakpoints keep real speed on a computer ${SLOWDOWN} times slower`, async ({ page }) => {
  await open(page, "inside");
  await page.evaluate(() => {
    const kinds = ["read", "written", "changed", "run"] as const;
    // Variables and chips that are used all the time, so that it has to look
    // closer, but a condition that is never true.
    window.c64.breakpoints = Array.from({ length: 100 }, (_, index) => ({
      address: index < 60 ? index + 2 : 0xd000 + index,
      when: kinds[index % 4],
      condition: "pc = 0",
    }));
  });
  expect(Math.abs((await speed(page)) - 1)).toBeLessThan(0.02);
  await expect(page.getByRole("button", { name: "Pause", exact: true })).toBeVisible();
});

test("is moving within two seconds on a typical home connection", async ({ page }) => {
  const session = await page.context().newCDPSession(page);
  // 10 megabits a second, with a 40 ms round trip
  await session.send("Network.enable");
  await session.send("Network.emulateNetworkConditions", {
    offline: false,
    latency: 40,
    downloadThroughput: 10_000_000 / 8,
    uploadThroughput: 2_000_000 / 8,
  });
  await page.goto("./", { waitUntil: "commit" });
  await page.waitForFunction(() => window.c64?.vic.frame > 0 && document.querySelector("canvas"));
  expect(await page.evaluate(() => performance.now())).toBeLessThan(2000);
});
