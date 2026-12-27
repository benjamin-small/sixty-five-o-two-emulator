import { expect, test } from "@playwright/test";
import { open, VIEWS } from "./helpers";

const REAL_TIME = 985_248;

// The computers that run CI are slow enough already.
const SLOWDOWN = process.env.CI ? 1 : 4;

for (const view of VIEWS) test(`${view} keeps real speed for ten seconds on a computer ${SLOWDOWN} times slower`, async ({ page }) => {
  await open(page, view);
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
  expect(Math.abs(cycles / (seconds * REAL_TIME) - 1)).toBeLessThan(0.02);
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
