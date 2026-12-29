import { expect, test, type Page } from "@playwright/test";
import { open, playBegins, variable } from "./helpers";

const GAME = "turnip-patrol";
const get = (page: Page, name: string) => variable(page, name, GAME);

test("Turnip Patrol can be chosen, linked to and played by key", async ({ page }) => {
  await open(page, "play", "pellet-eater");
  await page.getByRole("button", { name: /Choose what runs/ }).click();
  await page.getByRole("dialog").getByRole("button", { name: /Turnip Patrol/ }).click();
  await expect(page).toHaveURL(/program=turnip-patrol$/);
  await expect(page.getByRole("button", { name: /Now: ?Turnip Patrol/ })).toBeVisible();

  await page.keyboard.press("Space");
  await playBegins(page, GAME);
  const start = await get(page, "mole_x");
  await page.keyboard.down("ArrowLeft");
  await expect.poll(() => get(page, "mole_x")).toBeLessThan(start - 10);
  await page.keyboard.up("ArrowLeft");
  await page.keyboard.down("s");
  await expect.poll(() => get(page, "ducking")).not.toBe(0);
  await page.keyboard.up("s");
  await expect.poll(() => get(page, "ducking")).toBe(0);
});

test("the console suggests the new game's commands after switching", async ({ page }) => {
  await open(page, "play", "pellet-eater");
  await page.getByRole("button", { name: "Console" }).click();
  const shown = page.locator(".xterm-rows");
  await expect(shown).toContainText("break bank_pellets");
  await page.keyboard.press("Escape");
  await page.getByRole("button", { name: /Choose what runs/ }).click();
  await page.getByRole("dialog").getByRole("button", { name: /Turnip Patrol/ }).click();
  await page.getByRole("button", { name: "Console" }).click();
  await expect(shown).toContainText("Now running Turnip Patrol. Try: poke fleet_speed ff");
  // Starting the same one again has nothing new to say.
  await page.keyboard.press("Escape");
  await page.getByRole("button", { name: "Restart" }).click();
  await page.getByRole("button", { name: "Console" }).click();
  await expect(shown).toBeVisible();
  expect((await shown.innerText()).split("Now running").length).toBe(2);
});

test("a link opens it, and the console suggests its own commands", async ({ page }) => {
  await page.goto("./#view=split&program=turnip-patrol");
  await page.getByRole("application").waitFor();
  await expect(page.getByRole("button", { name: /Now: ?Turnip Patrol/ })).toBeVisible();
  await expect(page.getByRole("button", { name: "Split" })).toHaveAttribute("aria-pressed", "true");
  await page.getByRole("button", { name: "Console" }).click();
  const shown = page.locator(".xterm-rows");
  await expect(shown).toContainText("break take_turnip");
  await page.keyboard.type("break take_turnip");
  await page.keyboard.press("Enter");
  await expect(shown).toContainText("Will pause at");
  await expect(shown).toContainText("Paused at", { timeout: 20_000 });
});
