// Koi Pond, which uses six of the C64's eight sprites twice.
import { expect, test, type Page } from "@playwright/test";
import { open, variable } from "./helpers";

const GAME = "koi-pond";
const get = (page: Page, name: string) => variable(page, name, GAME);
const press = (page: Page, name: string) => page.getByRole("button", { name, exact: true }).click();
/** How far across the duckling is, up to 311. */
const across = async (page: Page) => (await get(page, "duck_x")) + 256 * (await get(page, "duck_x_high"));

test("Koi Pond can be chosen and steered by key, and needs nothing that's missing", async ({ page }) => {
  await open(page, "play");
  await expect(page.getByRole("button", { name: /Now: ?Turnip Patrol/ })).toBeVisible();
  await page.getByRole("button", { name: /Choose what runs/ }).click();
  await page.getByRole("dialog").getByRole("button", { name: /Koi Pond/ }).click();
  await expect(page).toHaveURL(/program=koi-pond$/);
  await expect(page.getByRole("button", { name: /Now: ?Koi Pond/ })).toBeVisible();

  // It paints the pond before the duckling is there.
  await expect.poll(() => get(page, "duck_y"), { timeout: 20_000 }).toBeGreaterThan(0);
  const start = await across(page);
  await page.keyboard.down("ArrowRight");
  await expect.poll(() => across(page)).toBeGreaterThan(start + 5);
  await page.keyboard.up("ArrowRight");
  const height = await get(page, "duck_y");
  await page.keyboard.down("w");
  await expect.poll(() => get(page, "duck_y")).toBeLessThan(height - 4);
  await page.keyboard.up("w");
  // It has started no notes, so there's nothing to warn about.
  await expect(page.getByText("can't do yet")).toBeHidden();
});

test("a sprite that is two koi has both outlined on the screen", async ({ page }) => {
  await open(page, "split", GAME);
  await page.getByRole("tab", { name: "Sprites", exact: true }).click();
  const sprites = page.getByRole("region", { name: "Sprites", exact: true });
  // It paints the pond first, which takes over a second of the machine's time.
  await expect(sprites.getByRole("button", { name: "Sprite 2, on" })).toBeVisible({ timeout: 20_000 });
  await sprites.getByRole("button", { name: /^Sprite 2,/ }).click();
  await press(page, "Pause");
  await press(page, "Frame");
  await expect(sprites).toContainText("Sprite 2, time 2 of 2");
  await expect(page.locator(".outline")).toHaveCount(2);
  const boxes = await page.locator(".outline").evaluateAll((all) => all.map((it) => it.getBoundingClientRect().top));
  expect(boxes[0]).not.toBe(boxes[1]);
  await expect(sprites).toContainText("Behind the picture");
});
