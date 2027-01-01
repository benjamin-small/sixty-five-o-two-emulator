import type { Page } from "@playwright/test";
import "./pc-helpers";

const REAL_TIME = { c64: 985_248, nes: 1_789_773 };

/** How much slower to make the computer. Those that run CI are slow enough already. */
export const SLOWDOWN = process.env.CI ? 1 : 4;

/**
 * The most of one refresh, in milliseconds, to count as the page's own work. It
 * takes about one. More than this means that another program held it up, and the
 * page drops any gap over half a second instead of catching up.
 */
const LONGEST = 100;

/** Make the page's work take that much longer. */
async function slowDown(page: Page) {
  if (page.context().browser()!.browserType().name() === "chromium") {
    const session = await page.context().newCDPSession(page);
    await session.send("Emulation.setCPUThrottlingRate", { rate: SLOWDOWN });
    return;
  }
  // Other browsers have no such switch. So time the work of each refresh, from its
  // start until the page is laid out and drawn, and then keep the page busy for
  // the rest of what it would have taken.
  await page.evaluate(([slowdown, longest]) => {
    const { port1, port2 } = new MessageChannel();
    let started = 0;
    port2.onmessage = () => {
      const now = performance.now();
      const until = now + Math.min(now - started, longest) * (slowdown - 1);
      while (performance.now() < until);
    };
    // This comes before the page's own work, as it asks first each time.
    const refresh = () => {
      requestAnimationFrame(refresh);
      started = performance.now();
      port1.postMessage(null);
    };
    requestAnimationFrame(refresh);
  }, [SLOWDOWN, LONGEST]);
}

/** The machine's speed over ten seconds on a slowed computer, where 1 is a real one's. */
export async function speed(page: Page): Promise<number> {
  await slowDown(page);
  return speedNow(page);
}

/** The same on this computer as it is. For a PC, 1 is the speed that someone chose. */
export async function speedNow(page: Page): Promise<number> {
  await page.waitForTimeout(500);
  const { cycles, seconds, real } = await page.evaluate(async (REAL_TIME) => {
    // Measure from one refresh to another, as that is when it runs.
    const refresh = () => new Promise<number>((done) => requestAnimationFrame(done));
    const from = await refresh();
    const ran = () => (window.pc ? window.pc.ticks : (window.c64 ?? window.nes).cpu.cycles);
    const before = ran();
    let now = from;
    while (now - from < 10_000) now = await refresh();
    const real = window.pc ? window.pc.cyclesPerSecond : REAL_TIME[window.nes ? "nes" : "c64"];
    return { cycles: ran() - before, seconds: (now - from) / 1000, real };
  }, REAL_TIME);
  return cycles / (seconds * real);
}
