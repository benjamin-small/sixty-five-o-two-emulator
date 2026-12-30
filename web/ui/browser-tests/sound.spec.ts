import { expect, type Page, test } from "@playwright/test";
import { cycles, open, tune, VIEWS } from "./helpers";
import { hear, heard, holdNote, loudest, pitch, putEarsIn, sharpest, silences } from "./speakers";

/** How far the held note moves from one sample to the next, with a little room. */
const STEP = 0.03;

const button = (page: Page, name: string) => page.getByRole("button", { name, exact: true });
const samplesPerSecond = (page: Page) => page.evaluate(() => window.ears.context!.sampleRate);
/** Wait until what it plays has some pitch, in waves a second. Give or take a few, as this is a short listen. */
const sounds = async (page: Page, waves: number) => {
  const rate = await samplesPerSecond(page);
  await expect.poll(async () => Math.abs(pitch(await hear(page, 0.5), rate) - waves)).toBeLessThan(8);
};
const sounding = (page: Page) => expect.poll(async () => loudest(await hear(page, 0.1))).toBeGreaterThan(0.03);

/** Firefox plays nothing without a sound card, not even silence, and GitHub's computers have none. */
const isDeaf = (browser: string) => browser === "firefox" && !!process.env.CI;

test.beforeEach(({ page }) => putEarsIn(page));

/** The page with sound on and a note playing. */
async function openWithNote(page: Page, view?: (typeof VIEWS)[number]) {
  await open(page, view, "deep-roots");
  await button(page, "Sound off").click();
  await holdNote(page);
  await sounding(page);
  await page.waitForTimeout(200);
}

test("is silent until someone asks, and gets nothing for it before that", async ({ page, baseURL, browserName }) => {
  const loaded = () => page.evaluate(() => window.ears.loaded);
  const playing = () => page.evaluate(() => window.ears.waiting.at(-1) ?? 0);
  await open(page, "play", "night-train");
  await page.getByRole("application").press("Enter");
  await page.waitForTimeout(500);
  expect(await loaded()).toEqual([]);

  await button(page, "Sound off").click();
  test.skip(isDeaf(browserName), "needs a sound card");
  await expect(button(page, "Sound on")).toBeVisible();
  // At any time, as a slow computer has gaps in between.
  await expect.poll(() => page.evaluate(() => Math.max(...window.ears.waiting.map((seconds) => seconds ?? 0)))).toBeGreaterThan(0.02);
  // One file of the page's own.
  expect(await loaded()).toHaveLength(1);
  expect(new URL((await loaded())[0], page.url()).href).toContain(`${baseURL}assets/speakers.worklet`);

  await button(page, "Sound on").click();
  await expect(button(page, "Sound off")).toBeVisible();
  await expect.poll(playing).toBe(0);
});

test("says so when the browser has no sound at all, and the game goes on", async ({ page }) => {
  await page.addInitScript(() => Reflect.deleteProperty(window, "AudioContext"));
  await open(page, "play", "night-train");
  await button(page, "Sound off").click();
  await expect(button(page, "No sound")).toBeVisible();
  const reason = page.getByRole("alert").getByText("This browser couldn't start sound");
  await expect(reason).toBeVisible();
  const before = await cycles(page);
  await expect.poll(() => cycles(page)).toBeGreaterThan(before + 400_000);
  // It tries again, and this browser never will.
  await button(page, "No sound").click();
  await expect(button(page, "No sound")).toBeVisible();
  await page.getByRole("button", { name: "Close" }).click();
  await expect(reason).toBeHidden();
  await expect(button(page, "Sound off")).toBeVisible();
});

test.describe("what reaches the speakers", () => {
  // For the recorder. The first test has the page's rules as they are.
  test.use({ bypassCSP: true });
  test.skip(({ browserName }) => isDeaf(browserName), "needs a sound card");

  test("the choice lasts through games and views, but not through opening the page again", async ({ page }) => {
    await open(page, "play", "night-train");
    await button(page, "Sound off").click();
    for (const view of ["Split", "Inside", "Play"]) {
      await button(page, view).click();
      await expect(button(page, "Sound on")).toBeVisible();
    }
    const choose = async (name: RegExp) => {
      await page.getByRole("button", { name: /Choose what runs/ }).click();
      await page.getByRole("button", { name }).click();
    };
    // It is still on, but this one plays nothing until someone tells it to.
    await choose(/^BASIC/);
    await expect(button(page, "Sound on")).toBeVisible();
    await page.waitForTimeout(100);
    expect(loudest(await hear(page, 0.3))).toBe(0);
    await choose(/^Deep Roots/);
    await expect(button(page, "Sound on")).toBeVisible();
    await sounding(page);
    await page.reload();
    await expect(button(page, "Sound off")).toBeVisible();
    expect(await page.evaluate(() => window.ears.loaded)).toEqual([]);
  });

  test("works by keyboard, and by mouse leaves the keys with the game", async ({ page }) => {
    await open(page, "play", "deep-roots");
    const screen = page.getByRole("application");
    await expect(screen).toBeFocused();
    await button(page, "Sound off").click();
    await expect(button(page, "Sound on")).toBeVisible();
    await expect(screen).toBeFocused();
    // It comes after Restart.
    await button(page, "Restart").focus();
    await page.keyboard.press("Tab");
    // Safari leaves buttons out of Tab, unless someone sets it otherwise.
    if (!(await button(page, "Sound on").evaluate((it) => it === document.activeElement))) await button(page, "Sound on").focus();
    await page.keyboard.press("Space");
    await expect(button(page, "Sound off")).toBeFocused();
    await page.keyboard.press("Enter");
    await expect(button(page, "Sound on")).toBeFocused();
  });

  test("a C64 program's note is heard", async ({ page }) => {
    await open(page);
    await page.getByRole("button", { name: /Choose what runs/ }).click();
    // Its first voice, 440 times a second.
    const note = tune({ 0x00: 0x44, 0x01: 0x1d, 0x04: 0x11, 0x06: 0xf0, 0x18: 0x0f });
    await page.getByLabel("Open a .prg file").setInputFiles(note);
    await button(page, "Sound off").click();
    await sounding(page);
    await sounds(page, 440);
  });

  test("a pause, a breakpoint and steps fade a note at once, and are silent", async ({ page }) => {
    await openWithNote(page);
    const rate = await samplesPerSecond(page);
    const stops: [string, () => Promise<unknown>][] = [
      ["Pause", () => button(page, "Pause").click()],
      ["Frame", () => button(page, "Frame").click()],
      ["a breakpoint", () => page.evaluate(() => (window.nes.breakpoints = [0x0301]))],
    ];
    for (const [name, stop] of stops) {
      await heard(page);
      await page.waitForTimeout(150);
      await stop();
      await expect(button(page, "Resume")).toBeVisible();
      await page.waitForTimeout(250);
      const samples = await heard(page);
      expect(sharpest(samples), name).toBeLessThan(STEP);
      // A slow computer may have had gaps before it stopped, so only the last silence counts.
      expect(silences(samples, rate).at(-1)?.[1], `${name}: silent at the end`).toBe(samples.length);
      expect(loudest(await hear(page, 0.15)), `${name}: and nothing old comes after`).toBe(0);

      await button(page, "Cycle").click();
      await button(page, "Instruction").click();
      expect(loudest(await hear(page, 0.1)), name).toBe(0);

      await page.evaluate(() => (window.nes.breakpoints = []));
      await button(page, "Resume").click();
      await sounding(page);
    }
  });

  test("Restart and another game are free of clicks", async ({ page }) => {
    await openWithNote(page);
    const rate = await samplesPerSecond(page);
    for (const change of [
      () => button(page, "Restart").click(),
      () => page.evaluate(() => { location.hash = "#program=night-train"; }),
    ]) {
      await holdNote(page);
      await page.waitForTimeout(300);
      await heard(page);
      await page.waitForTimeout(100);
      await change();
      await page.waitForTimeout(400);
      const samples = await heard(page);
      // Up to where it is silent. After that comes the game, which has sharp edges of its own.
      const [first] = silences(samples, rate);
      expect(first, "there is a silence between the two").toBeDefined();
      expect(sharpest(samples.slice(0, first[1]))).toBeLessThan(STEP);
    }
  });

  test("half speed is an octave lower, and far slower is silent", async ({ page }) => {
    await openWithNote(page);
    await sounds(page, 440);
    const speed = page.getByRole("slider", { name: "Speed" });
    await speed.fill("95");
    const share = await page.evaluate(() => Number(document.querySelector("output")!.textContent!.replace(/\D/g, "")) / 1_789_773);
    expect(share).toBeGreaterThan(0.4);
    expect(share).toBeLessThan(0.6);
    await sounds(page, 440 * share);
    await speed.fill("70");
    await page.waitForTimeout(200);
    expect(loudest(await hear(page, 0.3))).toBe(0);
    await speed.fill("100");
    await sounding(page);
  });

  test("a hidden page falls silent, and plays nothing old when it is back", async ({ page }) => {
    await openWithNote(page);
    const rate = await samplesPerSecond(page);
    await heard(page);
    await page.waitForTimeout(100);
    await page.evaluate(() => window.ears.hide(true));
    await page.waitForTimeout(300);
    const samples = await heard(page);
    expect(sharpest(samples)).toBeLessThan(STEP);
    expect(silences(samples, rate).at(-1)?.[1]).toBe(samples.length);
    // After a second or so it lets the sound card rest.
    await expect.poll(() => page.evaluate(() => window.ears.context!.state)).toBe("suspended");

    await page.evaluate(() => {
      // Something quite different, to tell old from new.
      window.nes.busWrite(0x400a, 252);
      window.ears.hide(false);
    });
    await sounds(page, 221);
  });

  test("says so when the browser takes sound away, and goes on by itself after", async ({ page }) => {
    await openWithNote(page);
    await page.evaluate(() => {
      window.ears.refuse = true;
      return window.ears.context!.suspend();
    });
    await expect(button(page, "No sound")).toBeVisible();
    await expect(page.getByRole("alert").getByText("isn't letting the page play sound")).toBeVisible();
    const before = await cycles(page);
    await expect.poll(() => cycles(page)).toBeGreaterThan(before + 400_000);

    await page.evaluate(() => (window.ears.refuse = false));
    await expect(button(page, "Sound on")).toBeVisible();
    await sounding(page);
  });
});
