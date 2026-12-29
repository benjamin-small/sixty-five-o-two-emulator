import { expect, test } from "@playwright/test";
import { open, mazeBegins, openBasic, playBegins, text } from "./helpers";

test("BASIC can be chosen, takes every letter, and gives way to a game", async ({ page }) => {
  await open(page);
  const choose = async (name: RegExp) => {
    await page.getByRole("button", { name: /Choose what runs/ }).click();
    await page.getByRole("dialog").getByRole("button", { name }).click();
  };
  await choose(/^BASIC/);
  await expect(page).toHaveURL(/program=basic$/);
  await expect.poll(() => text(page)).toContain("TYPE RUN");
  // These move the joystick in a game.
  await page.keyboard.type('print "was wasd "');
  await page.keyboard.press("Enter");
  await expect.poll(() => text(page)).toMatch(/PRINT "WAS WASD "\nWAS WASD\n/);

  await choose(/Pellet Eater/);
  await page.keyboard.press("Space");
  await playBegins(page, "pellet-eater");
});

test("the program that is there runs, and Escape stops it", async ({ page }) => {
  await openBasic(page);
  await page.getByRole("application").focus();
  await page.keyboard.type("run");
  await page.keyboard.press("Enter");
  await mazeBegins(page);
  await page.keyboard.press("Escape");
  await expect.poll(() => text(page)).toContain("BREAK IN");
});

test("the panels and the console know Microsoft's names", async ({ page }) => {
  await openBasic(page, "split");
  await page.getByRole("application").focus();
  await page.keyboard.type("run");
  await page.keyboard.press("Enter");
  await mazeBegins(page);
  await page.getByRole("button", { name: "Console" }).click();
  const shown = page.locator(".xterm-rows");
  await expect(shown).toContainText("Try: break print");
  await page.keyboard.type("break print");
  await page.keyboard.press("Enter");
  await expect(shown).toContainText(/Paused at .*print/i, { timeout: 20_000 });
});

test("watching the line number runs a program a line at a time", async ({ page }) => {
  await openBasic(page);
  await page.getByRole("application").focus();
  await page.keyboard.type("run");
  await page.keyboard.press("Enter");
  await mazeBegins(page);
  await page.getByRole("button", { name: "Console" }).click();
  const shown = page.locator(".xterm-rows");
  await expect(shown).toContainText("watch curlin");
  await page.keyboard.type("watch curlin");
  await page.keyboard.press("Enter");
  await expect(shown).toContainText(/0a.*14|14.*0a/i);
});
