import { expect, type Page, test } from "@playwright/test";
import { open, VIEWS } from "./helpers";

const REAL_TIME = 985_248;

// The computers that run CI are slow enough already.
const SLOWDOWN = process.env.CI ? 1 : 4;

/** The C64's speed over ten seconds, where 1 is a real one's. */
async function speed(page: Page): Promise<number> {
  const session = await page.context().newCDPSession(page);
  await session.send("Emulation.setCPUThrottlingRate", { rate: SLOWDOWN });
  await page.waitForTimeout(500);
  const { cycles, seconds } = await page.evaluate(async () => {
    // Measure from one refresh to another, as that is when the C64 runs.
    const refresh = () => new Promise<number>((done) => requestAnimationFrame(done));
    const from = await refresh();
    const before = window.c64.cpu.cycles;
    let now = from;
    while (now - from < 10_000) now = await refresh();
    return { cycles: window.c64.cpu.cycles - before, seconds: (now - from) / 1000 };
  });
  return cycles / (seconds * REAL_TIME);
}

for (const view of VIEWS) test(`${view} keeps real speed for ten seconds on a computer ${SLOWDOWN} times slower`, async ({ page }) => {
  await open(page, view);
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
