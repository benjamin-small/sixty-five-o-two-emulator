// Follows docs/sound.md step by step. If this fails, change that too.
import { expect, type Page, test } from "@playwright/test";
import { holdNote } from "./speakers";

const panel = (page: Page) => page.getByRole("region", { name: "Sound", exact: true });
const voice = (page: Page, name: string) => panel(page).getByRole("listitem", { name, exact: true });
const press = (page: Page, name: string) => page.getByRole("button", { name, exact: true }).click();
const shown = (page: Page) => page.locator(".xterm-rows");

async function start(page: Page) {
  await page.goto("./#view=split&program=deep-roots");
  await page.getByRole("application").waitFor();
  await page.getByRole("tab", { name: "Sound", exact: true }).click();
}

async function openConsole(page: Page) {
  await press(page, "Console");
  await expect(shown(page)).toContainText("Try:");
}

async function type(page: Page, command: string) {
  await page.keyboard.type(command);
  await page.keyboard.press("Enter");
}

test("the sound guide's first steps go as it says", async ({ page }) => {
  await start(page);
  for (const name of ["Pulse 1", "Pulse 2", "Triangle", "Noise", "Recording"]) await expect(voice(page, name)).toBeVisible();

  // Only the bass
  const only = page.getByRole("button", { name: "Only this, Triangle" });
  await only.click();
  expect(await page.evaluate(() => window.nes.muted)).toEqual([true, true, false, true, true]);
  await only.click();
  expect(await page.evaluate(() => window.nes.muted)).toEqual([false, false, false, false, false]);

  // The write that started a note
  await press(page, "Pause");
  const writes = panel(page).getByRole("list", { name: "Latest writes" }).getByRole("listitem");
  await expect(writes).toHaveCount(64);
  await writes.filter({ hasText: "start a note" }).first().getByRole("button").click();
  const code = page.getByRole("region", { name: "Code", exact: true });
  await expect(code.locator('[aria-selected="true"]')).toContainText("STA");

  // The next note, as it happens
  await openConsole(page);
  await type(page, "break start_note");
  await type(page, "continue");
  await expect(code.locator('[aria-current="true"]')).toContainText("start_note");
  const before = await page.evaluate(() => window.nes.apu.writes.at(-1)!.cycle);
  await type(page, "out");
  await expect.poll(() => page.evaluate(() => window.nes.apu.writes.at(-1)!.cycle)).toBeGreaterThan(before);
  await type(page, "writes");
  await expect(shown(page)).toContainText("start a note");
});

test("the sound guide's changes by hand do what it says", async ({ page }) => {
  await start(page);
  // A note that won't end before there is time to change it
  await holdNote(page);
  await expect(voice(page, "Triangle")).toContainText("A4 440 Hz");
  await openConsole(page);
  await type(page, "pause");
  await type(page, "voices");
  await expect(shown(page)).toContainText("Triangle");

  const chip = () => page.evaluate(() => window.nes.notes);
  const before = await chip();
  await type(page, "poke 4015 04");
  await expect(shown(page)).toContainText("poke 4015 04");
  expect(await chip()).toEqual(before);

  const drawn = await voice(page, "Triangle").getByRole("img").locator("path").getAttribute("d");
  await type(page, "poke 400a ff");
  await expect.poll(() => voice(page, "Triangle").getByRole("img").locator("path").getAttribute("d")).not.toBe(drawn);
  expect((await chip())[2].hertz).not.toBe(before[2].hertz);
});
