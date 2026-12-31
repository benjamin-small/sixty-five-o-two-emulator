import { expect, type Page, test } from "@playwright/test";
import { open } from "./helpers";
import { holdNote } from "./speakers";

const panel = (page: Page) => page.getByRole("region", { name: "Sound", exact: true });
const voice = (page: Page, name: string) => panel(page).getByRole("listitem", { name, exact: true });
const wave = (page: Page, name: string) => voice(page, name).getByRole("img").locator("path").getAttribute("d");
const muted = (page: Page) => page.evaluate(() => window.nes.muted);
const openPanel = (page: Page) => page.getByRole("tab", { name: "Sound", exact: true }).click();

test("shows each voice with sound off, and a steady note stands still", async ({ page }) => {
  await open(page, "split", "deep-roots");
  await holdNote(page);
  await openPanel(page);
  await expect(voice(page, "Triangle")).toContainText("A4 440 Hz");
  await expect(voice(page, "Triangle")).toContainText("Goes on until told to stop.");
  await expect(voice(page, "Noise")).toContainText("Silent.");
  await expect(page.getByRole("button", { name: "Sound off" })).toBeVisible();

  const { path, changes } = await voice(page, "Triangle").getByRole("img").evaluate(async (svg) => {
    const line = svg.querySelector("path")!;
    const ends = (path: string) => path.match(/\d+/g)!.map(Number).slice(0, 60);
    const first = ends(line.getAttribute("d")!);
    let changes = 0;
    let furthest = 0;
    const watcher = new MutationObserver(() => {
      changes++;
      ends(line.getAttribute("d")!).forEach((at, index) => (furthest = Math.max(furthest, Math.abs(at - first[index]))));
    });
    watcher.observe(line, { attributes: true });
    await new Promise((done) => setTimeout(done, 2000));
    return { path: furthest, changes };
  });
  // Looked at every 16 cycles, so a step can be one place off: a thousandth of the picture.
  expect(path).toBeLessThanOrEqual(1);
  // Four times a second at most
  expect(changes).toBeLessThanOrEqual(9);
});

test("the write that began a sound leads to its code", async ({ page }) => {
  await open(page, "split", "deep-roots");
  await openPanel(page);
  await page.getByRole("button", { name: "Pause", exact: true }).click();
  const writes = panel(page).getByRole("list", { name: "Latest writes" }).getByRole("listitem");
  const start = writes.filter({ hasText: /start a note/ }).first();
  await expect(start).toContainText("by start_note");
  await start.getByRole("button").click();
  await expect(page.getByRole("region", { name: "Code" }).locator('[aria-selected="true"]')).toContainText(/ST[AXY] VOICE|ST[AXY] \$400[37B]/);
});

test("a write made by hand is listed as that, and leads to no code", async ({ page }) => {
  await open(page, "split", "deep-roots");
  await openPanel(page);
  await page.getByRole("button", { name: "Pause", exact: true }).click();
  await page.evaluate(() => window.nes.busWrite(0x4015, 1));
  const latest = panel(page).getByRole("list", { name: "Latest writes" }).getByRole("listitem").first();
  await expect(latest).toContainText("Switch on Pulse 1, and the rest off");
  await expect(latest).toContainText("by hand");
  // A click has only the address to explain.
  const chosen = page.getByRole("region", { name: "Code" }).locator('[aria-selected="true"]');
  const before = await chosen.allTextContents();
  await latest.getByRole("button").click();
  await expect(page.locator("[data-explanation]").getByRole("heading").first()).toContainText("Which voices are on");
  expect(await chosen.allTextContents()).toEqual(before);
});

test("one voice can be muted or heard alone by keyboard, and every wave is still drawn", async ({ page }) => {
  await open(page, "split", "deep-roots");
  await holdNote(page);
  await openPanel(page);
  await expect(voice(page, "Triangle")).toContainText("440 Hz");
  const drawn = await wave(page, "Triangle");

  // From the tab, into the panel, and past the first voices' buttons
  await page.keyboard.press("Tab");
  await expect(panel(page).getByRole("group", { name: "What each voice plays" })).toBeFocused();
  // What the voice is, its wave and its volume explain themselves.
  for (const name of ["Pulse 1", "About its wave", "About its volume", "Mute Pulse 1"]) {
    await page.keyboard.press("Tab");
    await expect(voice(page, "Pulse 1").getByRole("button", { name, exact: true })).toBeFocused();
  }
  await page.getByRole("button", { name: "Only this, Pulse 1" }).focus();
  await page.keyboard.press("Enter");
  expect(await muted(page)).toEqual([false, true, true, true, true]);
  await expect(page.getByRole("button", { name: "Only this, Pulse 1" })).toHaveAttribute("aria-pressed", "true");
  await expect(page.getByRole("button", { name: "Mute Triangle" })).toHaveAttribute("aria-pressed", "true");
  await expect(voice(page, "Triangle")).toContainText("Muted.");
  expect((await wave(page, "Triangle"))!.length).toBeGreaterThan(drawn!.length / 2);
  await page.keyboard.press("Enter");
  expect(await muted(page)).toEqual([false, false, false, false, false]);

  await page.getByRole("button", { name: "Mute Triangle" }).focus();
  await page.keyboard.press("Space");
  expect(await muted(page)).toEqual([false, false, true, false, false]);
});

test("changes made by hand while paused show at once", async ({ page }) => {
  await open(page, "split", "deep-roots");
  await holdNote(page);
  await openPanel(page);
  await expect(voice(page, "Triangle")).toContainText("440 Hz");
  await page.getByRole("button", { name: "Pause", exact: true }).click();
  await page.evaluate(() => window.nes.poke(0x400a, 253));
  await expect(voice(page, "Triangle")).toContainText("A3 220 Hz");
  await page.evaluate(() => window.nes.change({ apu: { triangle_left: 0, triangle_restarts: false } }));
  await expect(voice(page, "Triangle")).toContainText("Silent.");
  // Start it again. That waits for the chip's next quarter of a picture, which can be in the picture after this.
  await page.evaluate(() => window.nes.busWrite(0x400b, 0));
  await page.getByRole("button", { name: "Frame", exact: true }).click();
  await page.getByRole("button", { name: "Frame", exact: true }).click();
  await expect(voice(page, "Triangle")).toContainText("220 Hz");
});

test("a line walks along the wave when it is slow enough to follow", async ({ page }) => {
  await open(page, "split", "deep-roots");
  await holdNote(page);
  await openPanel(page);
  const now = voice(page, "Triangle").locator("line");
  await expect(voice(page, "Triangle")).toContainText("440 Hz");
  await expect(now).toHaveCount(0);
  await page.getByRole("button", { name: "Pause", exact: true }).click();
  const before = Number(await now.getAttribute("x1"));
  await page.evaluate(() => window.nes.run(800));
  // 800 cycles are 50 places, round a wave of 254.
  await expect.poll(async () => Math.abs(((Number(await now.getAttribute("x1")) - before + 254) % 254) - 50)).toBeLessThanOrEqual(2);
});

for (const [name, size] of [["a phone", { width: 375, height: 812 }], ["a small laptop", { width: 1280, height: 720 }]] as const) {
  test(`fits ${name} in both views, without scrolling sideways`, async ({ page }) => {
    await page.setViewportSize(size);
    for (const view of ["split", "inside"] as const) {
      await page.goto("about:blank");
      await open(page, view, "deep-roots");
      await openPanel(page);
      await expect(voice(page, "Pulse 1")).toBeVisible();
      // A voice at its widest
      await holdNote(page);
      await expect(voice(page, "Triangle")).toContainText("440 Hz");
      // Letters are wider on some computers, such as many with Linux.
      for (const letters of ["", "Verdana, 'DejaVu Sans'"]) {
        await page.evaluate((letters) => document.documentElement.style.setProperty("--sans", letters || null), letters);
        const sizes = await panel(page).locator(".scrolls").evaluate((it) => [
          it.scrollWidth - it.clientWidth,
          document.documentElement.scrollWidth - window.innerWidth,
          ...[...it.querySelectorAll("button")].map((button) => button.getBoundingClientRect().right - it.getBoundingClientRect().right),
        ]);
        // Browsers round places to a small part of a pixel.
        expect(Math.max(...sizes), `${view} ${letters}: ${sizes}`).toBeLessThan(0.1);
      }
    }
  });
}

for (const [name, size] of [["a phone", { width: 375, height: 812 }], ["a small laptop", { width: 1280, height: 720 }]] as const) {
  for (const game of ["deep-roots", "night-train"] as const) {
    test(`on ${name}, the buttons stay put while the words change in ${game}`, async ({ page }) => {
      await page.setViewportSize(size);
      await open(page, "split", game);
      await openPanel(page);
      // Letters are wider on some computers, such as many with Linux.
      for (const letters of ["", "Verdana, 'DejaVu Sans'"]) {
        const seen = await page.evaluate(async (letters) => {
          document.documentElement.style.setProperty("--sans", letters || null);
          const all = document.querySelector("[aria-label='What each voice plays']")!;
          const last = [...all.querySelectorAll("button[title='Mute']")].at(-1)!;
          const only = all.querySelectorAll<HTMLElement>("button[title='Only this']")[2];
          const [places, words] = [new Set<number>(), new Set<string>()];
          // Muting adds a word, so also do that halfway.
          let isMuted = false;
          for (const start = performance.now(); performance.now() - start < 5000; ) {
            await new Promise(requestAnimationFrame);
            if (!isMuted && performance.now() - start > 2500) {
              only.click();
              isMuted = true;
            }
            places.add(Math.round(last.getBoundingClientRect().top + scrollY));
            words.add([...all.querySelectorAll(".words")].map((it) => it.textContent).join());
          }
          only.click();
          return { places: [...places], words: words.size };
        }, letters);
        expect(seen.words, "the words did change").toBeGreaterThan(1);
        expect(seen.places, letters).toHaveLength(1);
      }
    });
  }
}

test("with less motion asked for, it changes half as often", async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await open(page, "split", "night-train");
  await openPanel(page);
  const changes = await panel(page).evaluate(async (panel) => {
    const times = new Set<number>();
    const watcher = new MutationObserver(() => times.add(Math.round(performance.now() / 50)));
    watcher.observe(panel, { attributes: true, childList: true, characterData: true, subtree: true });
    await new Promise((done) => setTimeout(done, 3000));
    return times.size;
  });
  expect(changes).toBeLessThanOrEqual(7);
});
