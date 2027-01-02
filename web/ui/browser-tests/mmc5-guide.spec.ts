// Follows "See the MMC5 at work" in docs/cartridges.md step by step. If this fails, change that too.
import { expect, type Page, test } from "@playwright/test";
import { variable } from "./helpers";

const GLASS = "stained-glass";
const cartridge = (page: Page) => page.getByRole("region", { name: "Cartridge", exact: true });
const code = (page: Page) => page.getByRole("region", { name: "Code", exact: true });
const press = (page: Page, name: string) => page.getByRole("button", { name, exact: true }).click();
const paused = (page: Page) => expect(page.getByRole("button", { name: "Resume" })).toBeVisible({ timeout: 30_000 });

async function type(page: Page, command: string) {
  await page.keyboard.type(command);
  await page.keyboard.press("Enter");
}

test("the MMC5 can be seen at work as the guide says", async ({ page }) => {
  test.setTimeout(120_000);
  await page.goto("./#view=inside&program=stained-glass");
  await page.getByRole("application").waitFor();
  const its = cartridge(page);
  const switches = its.getByRole("list", { name: "Latest switches" }).getByRole("listitem");

  // Every pane has its own color
  await expect(its).toContainText("Colors and shapes for each tile");

  // Without help, and with it again
  const pressA = async (help: number) => {
    await page.getByRole("application").click();
    await page.keyboard.down("x");
    await expect.poll(() => variable(page, "help", GLASS)).toBe(help);
    await page.keyboard.up("x");
  };
  await pressA(0);
  await expect(its).not.toContainText("Colors and shapes for each tile");
  await expect(switches.first()).toContainText("by show_third");
  await pressA(1);
  await expect(its).toContainText("Colors and shapes for each tile");

  // The story goes up
  await expect(its).toContainText(/Columns 20 to 31, starting at line \d+/);
  await press(page, "Console");
  await expect(page.locator(".xterm-rows")).toContainText("Try:");
  await type(page, "watch story_line");
  await paused(page);
  await expect(code(page).locator('[aria-current="true"]')).toBeVisible();
  await expect(page.locator(".xterm-rows")).toContainText("story_line");

  // The same by hand, and what runs when a third of the window has been drawn
  await type(page, "delete story_line");
  await type(page, "poke help 0");
  await type(page, "break next_third");
  await type(page, "continue");
  await paused(page);
  await expect(code(page).locator('[aria-current="true"]')).toContainText("next_third");

  // Two voices in the cartridge
  await type(page, "delete next_third");
  await type(page, "continue");
  await page.getByRole("tab", { name: "Sound", exact: true }).click();
  const sound = page.getByRole("region", { name: "Sound", exact: true });
  for (const name of ["Pulse 3", "Pulse 4"]) await expect(sound.getByRole("listitem", { name, exact: true })).toContainText(/[A-G]♯?\d/);
  await page.getByRole("button", { name: "Only this, Triangle" }).click();
  expect(await page.evaluate(() => window.nes.muted)).toEqual([true, true, false, true, true, true, true, true]);
});
