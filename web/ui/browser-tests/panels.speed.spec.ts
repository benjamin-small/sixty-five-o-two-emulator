// The Sprites and Line panels with the most that they can have to show, in every browser.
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
