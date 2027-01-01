// The Sprites and Line panels with the most that they can have to show, and panes that change size, in
// every browser.
import { expect, test } from "@playwright/test";
import { open, openBusy } from "./helpers";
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
