import { expect, test } from "@playwright/test";
import { angle, gameBegins, held, isDemo, openPc, pcText, run, TYPEWRITER } from "./pc-helpers";

test("Keeper's Light fits a phone, and can be played by touch", async ({ page }) => {
  await openPc(page);
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(375);
  const start = page.getByRole("button", { name: "Start", exact: true });
  for (const button of [start, page.getByRole("button", { name: "Down", exact: true }), page.getByRole("button", { name: "Esc" })]) {
    await expect(button).toBeInViewport({ ratio: 1 });
  }
  await gameBegins(page);
  await start.tap();
  await expect.poll(() => isDemo(page)).toBe(0);
  const before = await angle(page);
  const left = (await page.getByRole("button", { name: "Left", exact: true }).boundingBox())!;
  await page.mouse.move(left.x + left.width / 2, left.y + left.height / 2);
  await page.mouse.down();
  await expect.poll(() => angle(page)).not.toBe(before);
  await page.mouse.up();
  await expect.poll(() => held(page)).toEqual([]);
});

test("on its side, a phone has its keys around the screen", async ({ page }) => {
  await page.setViewportSize({ width: 812, height: 375 });
  await openPc(page);
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(812);
  await expect(page.getByRole("application")).toBeInViewport({ ratio: 1 });
  for (const name of ["Up", "Down", "Start", "Esc"]) await expect(page.getByRole("button", { name, exact: true })).toBeInViewport({ ratio: 1 });
});

test("someone's own program gets a phone's keyboard", async ({ page }) => {
  await run(page, TYPEWRITER);
  await page.getByRole("radio", { name: "Keyboard" }).check();
  const box = page.getByRole("textbox", { name: "Type on the PC" });
  await page.getByRole("application").tap();
  await expect(box).toBeFocused();
  await box.pressSequentially("Hi, 2*3");
  await expect.poll(() => pcText(page)).toBe("Hi, 2*3");
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(375);
  // Pasting puts everything in at once.
  const pasted = " and then a line that is much longer than what a keyboard has room for";
  await box.evaluate((it: HTMLTextAreaElement, text) => {
    it.value += text;
    it.dispatchEvent(new InputEvent("input", { bubbles: true }));
  }, pasted);
  await expect.poll(async () => (await pcText(page)).replaceAll("\n", "")).toBe(`Hi, 2*3${pasted}`);
});

test("the list of files fits a phone", async ({ page }) => {
  await openPc(page);
  await page.getByRole("button", { name: "Download KEEPER.EXE" }).scrollIntoViewIfNeeded();
  await expect(page.getByRole("button", { name: "Download KEEPER.EXE" })).toBeInViewport({ ratio: 1 });
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(375);
});

test("Inside works by touch for a DOS program", async ({ page }) => {
  await openPc(page);
  await page.getByRole("button", { name: "Inside", exact: true }).tap();
  await page.getByRole("button", { name: "Pause", exact: true }).tap();
  const code = page.getByRole("region", { name: "Code", exact: true });
  const line = code.getByRole("option").nth(3);
  await line.scrollIntoViewIfNeeded();
  await line.tap();
  await code.getByRole("button", { name: "Pause here" }).tap();
  for (const name of ["Requests", "Map", "Breakpoints"]) await page.getByRole("tab", { name }).tap();
  await expect(page.getByRole("region", { name: "Breakpoints", exact: true }).getByRole("checkbox")).toBeChecked();
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(375);
});
