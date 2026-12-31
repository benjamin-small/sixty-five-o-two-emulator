// The C64's Sprites and Line panels.
import { expect, test, type Page } from "@playwright/test";
import { open, openBasic, openBusy, LETTERS, sizeWith } from "./helpers";

const press = (page: Page, name: string) => page.getByRole("button", { name, exact: true }).click();
const openTab = (page: Page, name: string) => page.getByRole("tab", { name, exact: true }).click();
const panel = (page: Page, name: string) => page.getByRole("region", { name, exact: true });
const sprite = (page: Page, number: number) => panel(page, "Sprites").getByRole("button", { name: new RegExp(`^Sprite ${number},`) });
const strip = (page: Page) => page.getByRole("slider", { name: "Cycle of the line" });

/** BASIC, with a solid yellow sprite at 100, 100 and a wide green one at 200, 140. */
async function openSprites(page: Page, view: "split" | "inside") {
  await openBasic(page, view);
  await page.evaluate(() => {
    const { c64 } = window;
    c64.writeRam(0x0340, new Uint8Array(63).fill(0xff));
    c64.writeRam(0x07f8, new Uint8Array(8).fill(0x0d));
    const registers = [[0xd000, 100], [0xd001, 100], [0xd027, 7], [0xd006, 200], [0xd007, 140], [0xd02a, 5], [0xd01d, 8], [0xd015, 9]];
    for (const [address, value] of registers) c64.busWrite(address, value);
  });
  await openTab(page, "Sprites");
  await expect(sprite(page, 3)).toHaveAccessibleName("Sprite 3, on");
}

/** Run to the end of a cycle on a line. */
async function stopAt(page: Page, line: number, cycle: number) {
  await press(page, "Pause");
  await page.evaluate(([line, cycle]) => {
    const { c64 } = window;
    do c64.tick();
    while (c64.vic.line !== line || c64.vic.cycle !== cycle);
  }, [line, cycle]);
}

test("a chosen sprite is described and outlined, and leads to its shape", async ({ page }) => {
  await openSprites(page, "split");
  const it = panel(page, "Sprites");
  await expect(it).toContainText("2 on, seen 2 times in this picture");
  await expect(sprite(page, 1)).toHaveAccessibleName("Sprite 1, off");
  await expect(page.locator(".outline")).toHaveCount(0);

  await sprite(page, 3).click();
  await expect(sprite(page, 3)).toHaveAttribute("aria-pressed", "true");
  for (const text of ["x 200, y 140", "Green", "48 by 21 dots", "In front of the picture"]) await expect(it).toContainText(text);

  // It is around the green on the screen.
  const box = (await page.locator(".outline").boundingBox())!;
  const screen = (await page.getByRole("application").locator("canvas").first().boundingBox())!;
  const dot = screen.width / 384;
  expect((box.x - screen.x) / dot).toBeCloseTo(208, 0);
  expect((box.y - screen.y) / dot).toBeCloseTo(125, 0);
  expect(box.width / dot).toBeCloseTo(48, 0);
  expect(box.height / dot).toBeCloseTo(21, 0);

  await it.getByRole("button", { name: "Memory at 0340" }).click();
  await expect(page.locator('[data-address="0340"]')).toHaveAttribute("aria-selected", "true");
});

test("a sprite that is used again is outlined each time", async ({ page }) => {
  await open(page, "split");
  await openBusy(page);
  await openTab(page, "Sprites");
  await sprite(page, 2).click();
  await press(page, "Pause");
  // Now and then the program has too little time left to use them all again.
  let shown = 0;
  while (shown < 4) {
    await press(page, "Frame");
    shown = await page.evaluate(() => window.c64.spritesInPicture().filter(({ number }) => number === 2).length);
  }
  await expect(page.locator(".outline")).toHaveCount(shown);
  await expect(panel(page, "Sprites")).toContainText(`Sprite 2, time ${shown} of ${shown}`);
});

test("a sprite can be moved, colored and switched off by keyboard, which pauses", async ({ page }) => {
  await openSprites(page, "inside");
  await sprite(page, 0).focus();
  await page.keyboard.press("Enter");
  const it = panel(page, "Sprites");
  const register = (address: number) => page.evaluate((address) => window.c64.peek(address), address);

  await it.getByLabel("x", { exact: true }).fill("300");
  await expect(page.getByRole("button", { name: "Resume" })).toBeVisible();
  expect([await register(0xd000), await register(0xd010)]).toEqual([300 - 256, 1]);
  // Something that isn't a place changes nothing, and what is there comes back.
  await it.getByLabel("x", { exact: true }).fill("999");
  await page.keyboard.press("Tab");
  await expect(it.getByLabel("x", { exact: true })).toHaveValue("300");
  expect(await register(0xd000)).toBe(300 - 256);

  await it.getByLabel("Color", { exact: true }).selectOption("Cyan");
  await it.getByLabel("Twice as tall").focus();
  await page.keyboard.press("Space");
  await press(page, "Frame");
  await press(page, "Frame");
  for (const text of ["x 300, y 100", "Cyan", "24 by 42 dots"]) await expect(it).toContainText(text);

  await it.getByLabel("On", { exact: true }).uncheck();
  await press(page, "Frame");
  await press(page, "Frame");
  await expect(sprite(page, 0)).toHaveAccessibleName("Sprite 0, off");
  await expect(page.locator(".outline")).toHaveCount(0);
});

test("a sprite that goes out of sight moves nothing below it", async ({ page }) => {
  await openSprites(page, "inside");
  await sprite(page, 0).click();
  await press(page, "Pause");
  const places = () => panel(page, "Sprites").locator(".sprites button").evaluateAll((all) => all.map((it) => (it as HTMLElement).offsetHeight));
  const before = await places();
  // Its place is above the picture.
  await page.evaluate(() => window.c64.busWrite(0xd015, window.c64.peek(0xd015) | 0b10));
  await press(page, "Frame");
  await press(page, "Frame");
  await expect(sprite(page, 1)).toHaveAccessibleName("Sprite 1, out of sight");
  await expect(sprite(page, 1)).toHaveText("1 ×0");
  expect(await places()).toEqual(before);
});

test("a switch leaves alone what the program has just changed for other sprites", async ({ page }) => {
  await openSprites(page, "inside");
  await sprite(page, 0).click();
  await press(page, "Pause");
  // The panel hasn't seen this yet.
  await page.evaluate(() => window.c64.busWrite(0xd015, window.c64.peek(0xd015) | 0b10));
  const before = await page.evaluate(() => window.c64.peek(0xd015));
  await panel(page, "Sprites").getByLabel("On", { exact: true }).uncheck();
  expect(await page.evaluate(() => window.c64.peek(0xd015))).toBe(before & ~1);
});

test("a shape that the processor can't see has no link to what it sees instead", async ({ page }) => {
  await openSprites(page, "inside");
  // The chip sees the last 16K, where the processor has a ROM from E000.
  await page.evaluate(() => {
    const { c64 } = window;
    c64.busWrite(0xdd00, 0);
    c64.writeRam(0xc7f8, new Uint8Array(8).fill(0x80));
    c64.writeRam(0xe000, new Uint8Array(64).fill(0xff));
  });
  await press(page, "Frame");
  await press(page, "Frame");
  await sprite(page, 0).click();
  await expect(panel(page, "Sprites")).toContainText(/From E000, in RAM hidden from the processor by the KERNAL/i);
  await expect(panel(page, "Sprites").getByRole("button", { name: "Memory at E000" })).toHaveCount(0);
  await expect(panel(page, "Sprites").getByRole("button", { name: "C7F8" })).toBeVisible();
});

test("Turnip Patrol has no sprites, and says so", async ({ page }) => {
  await open(page, "split", "turnip-patrol");
  await openTab(page, "Sprites");
  await expect(panel(page, "Sprites")).toContainText("None are on");
});

test("stepping into the end of a line shows the processor wait and a sprite being read", async ({ page }) => {
  await openSprites(page, "inside");
  await openTab(page, "Line");
  await stopAt(page, 101, 54);
  const it = panel(page, "Line");
  await expect(it).toContainText("Line 101, cycle 54 of 63");
  await press(page, "Cycle");
  await expect(it).toContainText("Line 101, cycle 55 of 63");
  await expect(it).toContainText(/Processor (Waits|Has waited|Has been asked to wait)/);
  for (let cycle = 56; cycle <= 58; cycle++) await press(page, "Cycle");
  await expect(it).toContainText("Reads where sprite 0's shape is, from 07F8");
  await expect(it).toContainText("The chip fetches sprite 0.");
  await press(page, "Cycle");
  await expect(it).toContainText("Reads 8 dots of sprite 0, from 0344");

  await openTab(page, "Bus");
  await expect(panel(page, "Bus")).toContainText("waiting for sprite 0");
});

test("the line can be looked along by keyboard and by pointing", async ({ page }) => {
  await openSprites(page, "inside");
  await openTab(page, "Line");
  await stopAt(page, 101, 30);
  const it = panel(page, "Line");
  await expect(it).toContainText("Line 101, cycle 30");
  await strip(page).focus();
  await page.keyboard.press("ArrowLeft");
  await expect(strip(page)).toHaveAttribute("aria-valuenow", "29");
  await expect(strip(page)).toHaveAttribute("aria-valuetext", /^Cycle 29\..*Reads 8 dots/);
  // Later cycles are what the line before left there.
  await page.keyboard.press("End");
  await expect(it).toContainText("Line 100, cycle 63");
  await page.keyboard.press("Home");
  await expect(it).toContainText("Line 101, cycle 1 of");
  await page.keyboard.press("Escape");
  await expect(it).toContainText("Line 101, cycle 30");

  const box = (await strip(page).boundingBox())!;
  await page.mouse.click(box.x + (box.width * 12.5) / 63, box.y + box.height / 2);
  await expect(it).toContainText("cycle 13 of 63");
  await expect(it).toContainText("“refresh”");
  await it.getByRole("button", { name: "Follow" }).click();
  await expect(it).toContainText("cycle 30 of 63");
});

test("an NES has neither panel", async ({ page }) => {
  for (const view of ["split", "inside"] as const) {
    await open(page, view, "night-train");
    await expect(page.getByRole("tab", { name: "Tiles" })).toBeVisible();
    for (const name of ["Sprites", "Line"]) await expect(page.getByRole("tab", { name, exact: true })).toHaveCount(0);
  }
});

for (const reducedMotion of ["no-preference", "reduce"] as const) {
  const most = reducedMotion === "reduce" ? 2 : 4;
  test(`with motion set to ${reducedMotion}, both change at most ${most} times a second`, async ({ page }) => {
    await page.emulateMedia({ reducedMotion });
    await open(page, "inside");
    await openBusy(page);
    for (const name of ["Sprites", "Line"]) {
      await openTab(page, name);
      const updates = await panel(page, name).evaluate(async (panel) => {
        let updates = 0;
        const observer = new MutationObserver(() => updates++);
        observer.observe(panel, { subtree: true, characterData: true, childList: true, attributes: true });
        await new Promise((done) => setTimeout(done, 3000));
        observer.disconnect();
        return updates;
      });
      expect(updates, name).toBeLessThanOrEqual(most * 3 + 1);
    }
  });
}

test("both fit a laptop, and every control has a name", async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 800 });
  for (const [view, name] of [["split", "Sprites"], ["inside", "Sprites"], ["inside", "Line"]] as const) {
    await open(page, view);
    await openBusy(page);
    await openTab(page, "Sprites");
    await sprite(page, 2).click();
    await openTab(page, name);
    for (const letters of LETTERS) {
      const size = await sizeWith(page, letters);
      expect([view, name, letters, ...size]).toEqual([view, name, letters, 1280, 800]);
    }
    if (name === "Line") {
      const { height } = (await panel(page, name).locator(".heading").boundingBox())!;
      expect(height, "one row, with wide letters too").toBeLessThan(35);
    }
    for (const control of await panel(page, name).locator("button, input, select, [tabindex='0']").all()) {
      await expect(control).toHaveAccessibleName(/\w|[‹›]/);
    }
  }
});
