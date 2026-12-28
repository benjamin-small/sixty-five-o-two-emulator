import { expect, test } from "@playwright/test";
import { open, playBegins, variable } from "./helpers";

test("fits a phone, and a game can be started and played by touch", async ({ page }) => {
  await open(page);
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(375);
  const screen = (await page.getByRole("application").boundingBox())!;
  expect(screen.x).toBeGreaterThanOrEqual(0);
  expect(screen.x + screen.width).toBeLessThanOrEqual(375);

  // The game and its controls are on screen together, without scrolling.
  const fire = page.getByRole("button", { name: "Fire" });
  await expect(fire).toBeInViewport({ ratio: 1 });
  await expect(page.getByRole("button", { name: "Down" })).toBeInViewport({ ratio: 1 });

  await fire.tap();
  await playBegins(page);

  const LEFT = 3;
  const left = (await page.getByRole("button", { name: "Left" }).boundingBox())!;
  await page.touchscreen.tap(left.x + left.width / 2, left.y + left.height / 2);
  await expect.poll(() => variable(page, "heading")).toBe(LEFT);
});

test("Turnip Patrol can be played by touch, ducking included", async ({ page }) => {
  await page.goto("./#program=turnip-patrol");
  await page.getByRole("application").waitFor();
  await page.getByRole("button", { name: "Fire" }).tap();
  await playBegins(page, "turnip-patrol");
  const down = (await page.getByRole("button", { name: "Down" }).boundingBox())!;
  await page.mouse.move(down.x + down.width / 2, down.y + down.height / 2);
  await page.mouse.down();
  await expect.poll(() => variable(page, "ducking", "turnip-patrol")).not.toBe(0);
  await page.mouse.up();
  await expect.poll(() => variable(page, "ducking", "turnip-patrol")).toBe(0);
});

for (const view of ["split", "inside"] as const) {
  test(`${view} stacks its panels under a playable screen`, async ({ page }) => {
    await open(page, view);
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(375);
    await expect(page.getByRole("button", { name: "Fire" })).toBeInViewport({ ratio: 1 });
    const tops = await page.evaluate(() =>
      ["Screen", "Speed and stepping", "Processor", "Code", "Bytes"].map(
        (name) => document.querySelector(`section[aria-label="${name}"]`)!.getBoundingClientRect().top,
      ),
    );
    expect(tops).toEqual([...tops].sort((one, other) => one - other));
  });
}

test("a phone on its side has the controls beside the screen", async ({ page }) => {
  await page.setViewportSize({ width: 812, height: 375 });
  await open(page);
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(812);
  for (const part of [
    page.getByRole("application"),
    page.getByRole("button", { name: "Down" }),
    page.getByRole("button", { name: "Fire" }),
  ]) {
    await expect(part).toBeInViewport({ ratio: 1 });
  }
});

test("a screen reader can press the buttons, which only sends a click", async ({ page }) => {
  await open(page);
  await page.getByRole("button", { name: "Fire" }).dispatchEvent("click");
  await playBegins(page);
  await page.getByRole("button", { name: "Left" }).dispatchEvent("click");
  const LEFT = 3;
  await expect.poll(() => variable(page, "heading")).toBe(LEFT);
});

test("the console fits, with tables that don't wrap", async ({ page }) => {
  await open(page);
  await page.getByRole("button", { name: "Console" }).click();
  const shown = page.locator(".xterm-rows");
  await expect(shown).toContainText("Try:");
  await page.keyboard.type("hot | head 5");
  await page.keyboard.press("Enter");
  await expect(shown).toContainText("percent");
  expect(await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth)).toBeLessThanOrEqual(0);
  const top = (name: string) => page.getByRole("button", { name, exact: true }).evaluate((button) => button.getBoundingClientRect().top);
  // The header is two lines: what runs and About, then the views and this.
  expect(await top("About")).toBeLessThan(await top("Console"));
  await page.getByRole("button", { name: "Close" }).click();
  await expect(page.getByRole("region", { name: "Console" })).toBeHidden();
});
