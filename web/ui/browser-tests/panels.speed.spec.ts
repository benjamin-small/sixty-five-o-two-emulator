// The Sprites and Line panels with the most that they can have to show, panes that change size, and the
// largest chip that a cartridge can have, in every browser.
import { expect, test } from "@playwright/test";
import { file, open, openBusy, VIEWS } from "./helpers";
import { controls, mark, openStep } from "./lessons";
import { SLOWDOWN, speed } from "./slowly";

// Without a graphics card, Safari's engine takes so long to draw that a small computer falls
// behind even with these panels closed. So there it can't say what they cost.
test.skip(({ browserName }) => browserName === "webkit" && !!process.env.CI, "needs a graphics card");

for (const [view, panel] of [["split", "Sprites"], ["inside", "Sprites"], ["inside", "Line"]] as const) {
  test(`${panel} in ${view} keeps real speed on a computer ${SLOWDOWN} times slower`, async ({ page }) => {
    await open(page, view);
    await openBusy(page);
    await page.getByRole("tab", { name: "Sprites" }).click();
    // Outline one too, which is done for each picture.
    await page.getByRole("button", { name: /^Sprite 2,/ }).click();
    await page.getByRole("tab", { name: panel, exact: true }).click();
    await expect(page.locator(".outline").first()).toBeVisible();
    expect(Math.abs((await speed(page)) - 1)).toBeLessThan(0.02);
  });
}

for (const view of ["split", "inside"] as const) {
  test(`the graph in ${view} keeps real speed on a computer ${SLOWDOWN} times slower`, async ({ page }) => {
    await open(page, view);
    await page.getByRole("tab", { name: "Graph", exact: true }).click();
    // The one with the most blocks that Turnip Patrol has.
    const graph = page.getByRole("region", { name: "Graph", exact: true });
    await graph.getByLabel("Go to a routine").fill("think");
    await page.keyboard.press("Enter");
    await expect.poll(() => graph.getByRole("group").count()).toBeGreaterThan(20);
    expect(Math.abs((await speed(page)) - 1)).toBeLessThan(0.02);
  });
}

// The third looks up a name after everything that the machine does, and the frame follows what it is around.
for (const step of [1, 3]) {
  test(`step ${step} of a lesson keeps real speed on a computer ${SLOWDOWN} times slower`, async ({ page }) => {
    await openStep(page, step);
    await page.getByRole("slider", { name: "Speed" }).press("End");
    if (step === 3) await controls(page).getByRole("button", { name: "Resume", exact: true }).click();
    await expect(mark(page)).toBeVisible();
    expect(Math.abs((await speed(page)) - 1)).toBeLessThan(0.02);
  });
}

test("dragging a boundary back and forth doesn't slow the game", async ({ page }) => {
  await open(page, "inside");
  const { x, y, width, height } = (await page.getByRole("separator", { name: "Between Routines and Code, Source and 3 more", exact: true }).boundingBox())!;
  await page.mouse.move(x + width / 2, y + height / 2);
  await page.mouse.down();
  const before = await page.evaluate(() => [window.c64.cpu.cycles, performance.now()]);
  for (let step = 0; step < 150; step++) await page.mouse.move(x + 60 + 60 * Math.sin(step / 5), y + height / 2);
  const after = await page.evaluate(() => [window.c64.cpu.cycles, performance.now()]);
  await page.mouse.up();
  const speed = (after[0] - before[0]) / (((after[1] - before[1]) / 1000) * 985_248);
  expect(Math.abs(speed - 1)).toBeLessThan(0.05);
});

/**
 * A cartridge that keeps an MMC5 busy: tall sprites, so that it goes back and forth between two sets
 * of shapes, and an interrupt halfway down each picture.
 */
function busyMmc5() {
  const program = Buffer.alloc(0x8000);
  // Its last 8 KB are in view at the start, from E000.
  program.set([
    0x2c, 0x02, 0x20, 0x10, 0xfb, //    BIT $2002, until the picture ends
    0x2c, 0x02, 0x20, 0x10, 0xfb, //    and again
    0xa9, 0x78, 0x8d, 0x03, 0x52, //    LDA #120, STA $5203: interrupt at that line
    0xa9, 0x80, 0x8d, 0x04, 0x52, //    LDA #$80, STA $5204: if I let you
    0xa9, 0x20, 0x8d, 0x00, 0x20, //    LDA #$20, STA $2000: tall sprites
    0xa9, 0x1e, 0x8d, 0x01, 0x20, //    LDA #$1E, STA $2001: show everything
    0x58, //                            CLI
    0xe6, 0x10, 0x4c, 0x1f, 0xe0, //    INC $10, and again
    0xe6, 0x11, 0xad, 0x04, 0x52, 0x40, // INC $11, LDA $5204, RTI
  ], 0x6000);
  program.set([0x24, 0xe0, 0x00, 0xe0, 0x24, 0xe0], 0x7ffa);
  const header = Buffer.from([0x4e, 0x45, 0x53, 0x1a, 2, 1, 0x50, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
  return file("busy.nes", Buffer.concat([header, program, Buffer.alloc(0x2000, 0x5a)]));
}

for (const view of VIEWS) test(`an MMC5 in ${view} keeps real speed on a computer ${SLOWDOWN} times slower`, async ({ page }) => {
  await open(page, view, "night-train");
  await page.getByRole("button", { name: /Choose what runs/ }).click();
  await page.getByLabel(/Open a .prg file/).setInputFiles(busyMmc5());
  // It has been interrupted, so the chip does count the lines.
  await expect.poll(() => page.evaluate(() => window.nes.peek(0x11))).toBeGreaterThan(2);
  expect(Math.abs((await speed(page)) - 1)).toBeLessThan(0.02);
});
