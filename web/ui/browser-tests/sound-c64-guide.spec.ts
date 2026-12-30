// Follows docs/sound-c64.md step by step. If this fails, change that too.
import { expect, type Page, test } from "@playwright/test";
import { openBasic } from "./helpers";

// Typing at BASIC goes at the speed of a C64. On a slow computer it takes even longer.
test.describe.configure({ timeout: 120_000 });
const BASIC_IS_DONE = { timeout: 60_000 };

const panel = (page: Page) => page.getByRole("region", { name: "Sound", exact: true });
const first = (page: Page) => panel(page).getByRole("listitem", { name: "Voice 1", exact: true });
const filter = (page: Page) => panel(page).getByRole("group", { name: "Filter" });
const press = (page: Page, name: string) => page.getByRole("button", { name, exact: true }).click();
const level = (page: Page) => page.evaluate(() => window.c64.notes[0].level);

async function start(page: Page) {
  await openBasic(page, "split");
  await page.getByRole("tab", { name: "Sound", exact: true }).click();
  await page.getByRole("application").focus();
}

/** Type a line, and wait until BASIC has done it. */
async function type(page: Page, line: string) {
  const readies = () => page.evaluate(() => window.c64.text().filter((row) => row.startsWith("READY.")).length);
  await page.evaluate(() => window.c64.busWrite(0xc6, 0));
  const before = await page.evaluate(() => window.c64.text().join("\n"));
  await page.keyboard.type(line);
  await page.keyboard.press("Enter");
  await expect.poll(() => page.evaluate(() => window.c64.text().join("\n"))).not.toBe(before);
  await expect.poll(() => page.evaluate((line) => window.c64.text().join("").includes(line), line)).toBe(true);
  await expect.poll(async () => (await readies()) > 0 && (await page.evaluate(() => window.c64.text().filter((row) => row.trim()).at(-1)!.startsWith("READY."))), BASIC_IS_DONE).toBe(true);
}

test("the C64 sound guide plays a note as it says", async ({ page }) => {
  await start(page);
  await expect(panel(page).getByText("Silent.")).toHaveCount(3);
  await type(page, "POKE 54296,15");
  await type(page, "POKE 54272,69:POKE 54273,29");
  await expect(first(page)).toContainText("Silent.");
  await type(page, "POKE 54277,13");
  await type(page, "POKE 54276,33");
  await expect(first(page)).toContainText("A4 440 Hz");
  await expect(first(page)).toContainText("Sawtooth. Fading (decay).");
  const [before, dot] = [await level(page), first(page).locator(".now").last()];
  const place = await dot.getAttribute("d");
  await expect.poll(() => level(page)).toBeLessThan(before);
  await expect.poll(() => dot.getAttribute("d")).not.toBe(place);

  await type(page, "POKE 54276,32");
  await expect(first(page)).toContainText("Silent. It has no note to play.");
  await type(page, "POKE 54276,33");
  await expect(first(page)).toContainText("A4 440 Hz");

  await press(page, "Pause");
  const writes = panel(page).getByRole("list", { name: "Latest writes" }).getByRole("listitem");
  await writes.filter({ hasText: "a note, sawtooth" }).first().getByRole("button").click();
  await expect(page.getByRole("region", { name: "Code", exact: true }).locator('[aria-selected="true"]')).toContainText("STA");
});

test("the C64 sound guide's slow note can be followed, forwards and back", async ({ page }) => {
  await start(page);
  for (const line of ["POKE 54296,15", "POKE 54273,29", "POKE 54277,9", "POKE 54276,32"]) await type(page, line);
  await expect.poll(() => level(page)).toBe(0);
  // Don't wait for BASIC here. The note is over in less than a second. If a slow computer
  // presses Pause too late for it, play it again.
  let paused = 0;
  await expect(async () => {
    const resume = page.getByRole("button", { name: "Resume", exact: true });
    if (await resume.isVisible()) {
      await resume.click();
      await page.getByRole("application").focus();
      await type(page, "POKE 54276,32");
    }
    await page.keyboard.type("POKE 54276,33");
    await page.keyboard.press("Enter");
    await page.waitForFunction(() => window.c64.notes[0].level > 0);
    await press(page, "Pause");
    paused = await level(page);
    expect(paused).toBeGreaterThan(0);
  }).toPass();
  // On a slow computer it is nearly over by now, and then a level lasts for a few frames.
  await expect(async () => {
    await press(page, "Frame");
    expect(await level(page)).toBeLessThan(paused);
  }).toPass();
  await press(page, "Back");
  await expect(first(page)).toBeVisible();
});

test("the C64 sound guide's filter opens as it says", async ({ page }) => {
  await start(page);
  for (const line of ["POKE 54296,15", "POKE 54272,69:POKE 54273,29", "POKE 54278,240", "POKE 54276,32", "POKE 54276,33"]) await type(page, line);
  await expect(first(page)).toContainText("Sawtooth. Held (sustain).");
  await type(page, "POKE 54295,1");
  await expect(first(page)).toContainText("Silent. It goes into the filter, which lets nothing through.");
  await type(page, "POKE 54296,31");
  await expect(filter(page)).toContainText("Lets through what is below");
  const edge = () => page.evaluate(() => window.c64.filterEdge);
  const before = await edge();
  await type(page, "FOR E=0 TO 255:POKE 54294,E:NEXT");
  await expect.poll(edge).toBeGreaterThan(before * 20);
  await type(page, "POKE 54295,241");
  await expect(filter(page)).toContainText("strength 15 of 15");
});
