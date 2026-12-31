// The Sound panel on a C64. What it shares with an NES's is tested in sound-panel.spec.ts.
import { readFileSync } from "node:fs";
import { expect, type Page, test } from "@playwright/test";
import { file, LETTERS, open, sizeWith, tune } from "./helpers";

const panel = (page: Page) => page.getByRole("region", { name: "Sound", exact: true });
const voice = (page: Page, name: string) => panel(page).getByRole("listitem", { name, exact: true });
const filter = (page: Page) => panel(page).getByRole("group", { name: "Filter" });
const press = (page: Page, name: string) => page.getByRole("button", { name, exact: true }).click();
/** Where the dot on a voice's curve is, across and down. */
const dot = async (page: Page, name: string) => {
  const place = await voice(page, name).getByRole("button", { name: "About how its note rises and fades" }).locator(".now").getAttribute("d");
  return place!.match(/[\d.]+/g)!.slice(0, 2).map(Number);
};
const [HEIGHT, WIDTH] = [28, 100];

async function openWith(page: Page, view: "split" | "inside", program = tune({})) {
  await open(page, view);
  await page.getByRole("button", { name: /Choose what runs/ }).click();
  await page.getByLabel("Open a .prg file").setInputFiles(program);
  await expect(page.getByRole("dialog")).toBeHidden();
  await page.getByRole("tab", { name: "Sound", exact: true }).click();
}
const example = file("note-c64.prg", readFileSync("../../examples/note-c64.prg"));

test("shows each voice's wave, note and curve, and what the filter lets through", async ({ page }) => {
  await openWith(page, "split", example);
  await expect(voice(page, "Voice 1")).toContainText("G4 392 Hz");
  await expect(voice(page, "Voice 1")).toContainText("Sawtooth. Held (sustain). Filtered.");
  await expect(voice(page, "Voice 2")).toContainText("Triangle. Held (sustain).");
  await expect(voice(page, "Voice 3")).toContainText("Silent. Its note is still held, but has faded away.");
  await expect(voice(page, "Voice 1").getByRole("button", { name: "About its wave" })).toBeVisible();
  await expect(filter(page)).toContainText("Voice 1 goes through it. Lets through what is below 6,012 Hz");
  await expect(filter(page).getByRole("img", { name: "How much of each pitch gets through, from 40 Hz to 16,000 Hz" })).toBeVisible();

  // Held at level 136, then at full
  expect((await dot(page, "Voice 1"))[1]).toBeCloseTo((1 - 136 / 255) * HEIGHT, 0);
  expect((await dot(page, "Voice 2"))[1]).toBe(0);
  const drawn = await filter(page).locator("path").last().getAttribute("d");
  await page.evaluate(() => window.c64.busWrite(0xd416, 10));
  await expect.poll(() => filter(page).locator("path").last().getAttribute("d")).not.toBe(drawn);
});

test("slowed down, a dot moves along the end of a dying note's curve until it reaches the bottom", async ({ page }) => {
  await openWith(page, "split", tune({ 0x01: 0x1d, 0x04: 0x21, 0x05: 0, 0x06: 0xf0, 0x18: 0x0f }));
  await expect(voice(page, "Voice 1")).toContainText("Held (sustain).");
  await press(page, "Pause");
  // Let go. It takes 6 thousandths of a second to fade.
  await page.evaluate(() => {
    window.c64.busWrite(0xd404, 0x20);
    window.c64.run(20);
  });
  await expect(voice(page, "Voice 1")).toContainText("Fading (release).");
  const places = [await dot(page, "Voice 1")];
  for (let step = 0; step < 8; step++) {
    await page.evaluate(() => window.c64.run(1000));
    await expect.poll(async () => (await dot(page, "Voice 1"))[0]).not.toBe(places.at(-1)![0]);
    places.push(await dot(page, "Voice 1"));
    if (places.at(-1)![1] === HEIGHT) break;
  }
  expect(places.length).toBeGreaterThan(4);
  for (const [index, [x, y]] of places.slice(1).entries()) {
    expect(x).toBeGreaterThan(places[index][0]);
    expect(y).toBeGreaterThan(places[index][1]);
  }
  expect(places.at(-1)).toEqual([WIDTH, HEIGHT]);
  await expect(voice(page, "Voice 1")).toContainText("Silent. It has no note to play.");
});

test("a write leads to its code, and one voice can be heard alone by keyboard", async ({ page }) => {
  await openWith(page, "split", example);
  await expect(voice(page, "Voice 2")).toContainText("G2 98 Hz");
  await page.getByRole("button", { name: "Only this, Voice 2" }).focus();
  await page.keyboard.press("Enter");
  expect((await page.evaluate(() => window.c64.muted)).slice(0, 3)).toEqual([true, false, true]);
  await expect(voice(page, "Voice 1")).toContainText("Muted.");
  // Still on its way through the filter: muting is only for whoever listens.
  await expect(filter(page)).toContainText("Voice 1 goes through it.");

  const writes = panel(page).getByRole("list", { name: "Latest writes" }).getByRole("listitem");
  await writes.filter({ hasText: "Voice 1: play a note, sawtooth" }).getByRole("button").click();
  await expect(page.getByRole("region", { name: "Code" }).locator('[aria-selected="true"]')).toContainText("STA $D404");
});

test("changes made by hand while paused show at once", async ({ page }) => {
  await openWith(page, "split", example);
  await expect(voice(page, "Voice 1")).toContainText("392 Hz");
  await press(page, "Pause");
  await page.evaluate(() => window.c64.change({ sid: { registers: window.c64.sid.registers.map((it, at) => (at === 1 ? 0x34 : it)) } }));
  await expect(voice(page, "Voice 1")).toContainText("783 Hz");
});

for (const [name, size] of [["a phone", { width: 375, height: 812 }], ["a small laptop", { width: 1280, height: 720 }]] as const) {
  test(`fits ${name} in both views, without scrolling sideways`, async ({ page }) => {
    await page.setViewportSize(size);
    for (const view of ["split", "inside"] as const) {
      await page.goto("about:blank");
      await openWith(page, view, example);
      await expect(voice(page, "Voice 1")).toContainText("G4");
      for (const letters of LETTERS) {
        await sizeWith(page, letters);
        const sizes = await panel(page).locator(".scrolls").evaluate((it) => [
          it.scrollWidth - it.clientWidth,
          document.documentElement.scrollWidth - window.innerWidth,
          ...[...it.querySelectorAll("button, svg, .ends")].map((part) => part.getBoundingClientRect().right - it.getBoundingClientRect().right),
        ]);
        expect(Math.max(...sizes), `${view} ${letters}: ${sizes}`).toBeLessThan(0.1);
      }
    }
  });

  test(`on ${name}, the buttons stay put while the words change`, async ({ page }) => {
    await page.setViewportSize(size);
    await openWith(page, "split");
    for (const letters of LETTERS) {
      await sizeWith(page, letters);
      const seen = await page.evaluate(async () => {
        const all = document.querySelector("[aria-label='What each voice plays']")!;
        const last = [...all.querySelectorAll("button[title='Mute']")].at(-1)!;
        const [places, orders, words] = [new Set<number>(), new Set<number>(), new Set<string>()];
        // The shortest words, and nearly the longest: a voice that two things are done to, muted.
        const states = [
          { how: 0x20, through: 0, mute: false }, { how: 0x17, through: 0x77, mute: true },
          { how: 0x43, through: 0xf7, mute: false }, { how: 0x16, through: 0xf7, mute: true }, { how: 0x81, through: 0x11, mute: false },
        ];
        for (const { how, through, mute } of states) {
          for (const voice of [0, 7, 14]) {
            for (const [register, value] of [[1, 0x1d], [3, 8], [5, 0x99], [6, 0x8a], [4, how]]) window.c64.busWrite(0xd400 + voice + register, value);
          }
          window.c64.busWrite(0xd416, 200);
          window.c64.busWrite(0xd417, through);
          window.c64.busWrite(0xd418, through ? 0x5f : 0x0f);
          for (const voice of [0, 1, 2]) window.c64.mute(voice, mute);
          for (const start = performance.now(); performance.now() - start < 600; ) {
            await new Promise(requestAnimationFrame);
            places.add(Math.round(last.getBoundingClientRect().top + scrollY));
            orders.add(Math.round(document.querySelector("#writes")!.getBoundingClientRect().top + scrollY));
            words.add([...all.querySelectorAll(".words")].map((it) => it.textContent).join());
          }
        }
        return { places: [...places], orders: [...orders], words: words.size };
      });
      expect(seen.words, "the words did change").toBeGreaterThan(4);
      expect(seen.places, `voices, ${letters}`).toHaveLength(1);
      expect(seen.orders, `writes, ${letters}`).toHaveLength(1);
    }
  });
}

test("with less motion asked for, it changes half as often", async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  // A note that takes seconds to fade, so there is always something to change.
  await openWith(page, "split", tune({ 0x01: 0x1d, 0x04: 0x21, 0x05: 0x0d, 0x06: 0, 0x18: 0x0f }));
  const changes = await panel(page).evaluate(async (panel) => {
    const times = new Set<number>();
    const watcher = new MutationObserver(() => times.add(Math.round(performance.now() / 50)));
    watcher.observe(panel, { attributes: true, childList: true, characterData: true, subtree: true });
    await new Promise((done) => setTimeout(done, 3000));
    return times.size;
  });
  expect(changes).toBeGreaterThan(0);
  expect(changes).toBeLessThanOrEqual(7);
});
