import { expect, type Page, test } from "@playwright/test";
import { open, VIEWS } from "./helpers";
import { putEarsIn } from "./speakers";

const REAL_TIME = { c64: 985_248, nes: 1_789_773 };

// The computers that run CI are slow enough already.
const SLOWDOWN = process.env.CI ? 1 : 4;

/** The machine's speed over ten seconds, where 1 is a real one's. */
async function speed(page: Page): Promise<number> {
  const session = await page.context().newCDPSession(page);
  await session.send("Emulation.setCPUThrottlingRate", { rate: SLOWDOWN });
  await page.waitForTimeout(500);
  const { computer, cycles, seconds } = await page.evaluate(async () => {
    // Measure from one refresh to another, as that is when it runs.
    const refresh = () => new Promise<number>((done) => requestAnimationFrame(done));
    const from = await refresh();
    const { cpu } = window.c64 ?? window.nes;
    const before = cpu.cycles;
    let now = from;
    while (now - from < 10_000) now = await refresh();
    return { computer: window.nes ? ("nes" as const) : ("c64" as const), cycles: (window.c64 ?? window.nes).cpu.cycles - before, seconds: (now - from) / 1000 };
  });
  return cycles / (seconds * REAL_TIME[computer]);
}

for (const view of VIEWS) test(`${view} keeps real speed for ten seconds on a computer ${SLOWDOWN} times slower`, async ({ page }) => {
  await open(page, view);
  expect(Math.abs((await speed(page)) - 1)).toBeLessThan(0.02);
});

// Night Train is the busier of the two, and switches banks several times a picture. Deep Roots has
// more to show in the Sound panel, as it plays a tune.
for (const [where, view, game, panel] of [
  ["play", "play", "night-train", ""],
  ["split", "split", "night-train", ""],
  ["inside", "inside", "night-train", ""],
  ["split with the Sound panel open", "split", "deep-roots", "Sound"],
  ["inside with the Sound panel open", "inside", "night-train", "Sound"],
] as const) test(`an NES in ${where} keeps real speed on a computer ${SLOWDOWN} times slower, and its sound has no gaps`, async ({ page }) => {
  await putEarsIn(page);
  await open(page, view, game);
  if (panel) await page.getByRole("tab", { name: panel, exact: true }).click();
  await page.getByRole("button", { name: "Sound off" }).click();
  await expect.poll(() => page.evaluate(() => window.ears.waiting.at(-1) ?? 0)).toBeGreaterThan(0);
  // Not while the computer is only now becoming slower.
  setTimeout(() => page.evaluate(() => (window.ears.waiting = [])), 1000);
  expect(Math.abs((await speed(page)) - 1)).toBeLessThan(0.02);
  const waiting = await page.evaluate(() => window.ears.waiting);
  // About fifty reports a second. Null is a gap.
  expect(waiting.length).toBeGreaterThan(300);
  expect(waiting.filter((seconds) => seconds === null)).toEqual([]);
});

test(`the Tiles panel keeps real speed on a computer ${SLOWDOWN} times slower`, async ({ page }) => {
  await open(page, "inside", "night-train");
  await page.getByRole("tab", { name: "Tiles" }).click();
  expect(Math.abs((await speed(page)) - 1)).toBeLessThan(0.02);
});

test(`watching a byte keeps real speed on a computer ${SLOWDOWN} times slower`, async ({ page }) => {
  await open(page);
  await page.getByRole("button", { name: "Console" }).click();
  await expect(page.locator(".xterm-rows")).toContainText("Try:");
  // Nothing uses this byte, so nothing stops it.
  await page.keyboard.type("watch 02ff");
  await page.keyboard.press("Enter");
  await expect(page.locator(".xterm-rows")).toContainText("Will pause when 02FF");
  expect(Math.abs((await speed(page)) - 1)).toBeLessThan(0.02);
});

test(`a hundred breakpoints keep real speed on a computer ${SLOWDOWN} times slower`, async ({ page }) => {
  await open(page, "inside");
  await page.evaluate(() => {
    const kinds = ["read", "written", "changed", "run"] as const;
    // Variables and chips that are used all the time, so that it has to look
    // closer, but a condition that is never true.
    window.c64.breakpoints = Array.from({ length: 100 }, (_, index) => ({
      address: index < 60 ? index + 2 : 0xd000 + index,
      when: kinds[index % 4],
      condition: "pc = 0",
    }));
  });
  expect(Math.abs((await speed(page)) - 1)).toBeLessThan(0.02);
  await expect(page.getByRole("button", { name: "Pause", exact: true })).toBeVisible();
});

test("is moving within two seconds on a typical home connection", async ({ page }) => {
  const session = await page.context().newCDPSession(page);
  // 10 megabits a second, with a 40 ms round trip
  await session.send("Network.enable");
  await session.send("Network.emulateNetworkConditions", {
    offline: false,
    latency: 40,
    downloadThroughput: 10_000_000 / 8,
    uploadThroughput: 2_000_000 / 8,
  });
  await page.goto("./", { waitUntil: "commit" });
  await page.waitForFunction(() => window.c64?.vic.frame > 0 && document.querySelector("canvas"));
  expect(await page.evaluate(() => performance.now())).toBeLessThan(2000);
});
