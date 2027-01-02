// A PC at the speed that the page starts with, in every browser.
import { expect, test } from "@playwright/test";
import { isDemo, openPc } from "./pc-helpers";
import { speedNow } from "./slowly";

// Without a graphics card, Safari's engine takes so long to draw that a small computer falls behind.
test.skip(({ browserName }) => browserName === "webkit" && !!process.env.CI, "needs a graphics card");

// Those that run CI can't keep up with a 486, and nor do they have to.
const LABEL = process.env.CI ? "1988, 386" : "1992, 486";

for (const view of ["Play", "Inside"]) test(`Keeper's Light runs at the speed of "${LABEL}" in ${view}`, async ({ page }) => {
  await openPc(page);
  await page.getByRole("button", { name: view, exact: true }).click();
  await page.getByLabel("Speed", { exact: true }).selectOption({ label: LABEL });
  await expect.poll(() => isDemo(page)).toBe(1);
  await page.keyboard.press("Space");
  expect(Math.abs((await speedNow(page)) - 1)).toBeLessThan(0.02);
  await expect(page.getByText(/This computer is managing/)).toBeHidden();
});
