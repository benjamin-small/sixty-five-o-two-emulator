import { expect, test, type Page } from "@playwright/test";
import { cycles, LETTERS, open, sizeWith } from "./helpers";

const press = (page: Page, name: string) => page.getByRole("button", { name, exact: true }).click();
const region = (page: Page, name: string) => page.getByRole("region", { name, exact: true });
const code = (page: Page) => region(page, "Code");
const chosen = (page: Page) => code(page).locator('[aria-selected="true"]');

/** Some browsers round a little of a pixel away. */
const ALL = 0.99;

/** Where each part of the page is, by name. */
const places = (page: Page) =>
  page.evaluate(() =>
    [...document.querySelectorAll<HTMLElement>("main section[aria-label], header")].map((part) => {
      const { x, y, width, height } = part.getBoundingClientRect();
      return [part.ariaLabel ?? "top", ...[x, y, width, height].map(Math.round)];
    }),
  );

/** Pause a program at an address, before it gets there by itself. */
async function pauseAt(page: Page, address: number) {
  await page.evaluate((address) => (window.c64.breakpoints = [address]), address);
  await expect(page.getByRole("button", { name: "Resume" })).toBeVisible({ timeout: 30_000 });
}

/** Give a C64 a short program at C000 and pause at it. */
async function run(page: Page, ...bytes: number[]) {
  await press(page, "Pause");
  await page.evaluate((bytes) => {
    bytes.forEach((byte, index) => window.c64.poke(0xc000 + index, byte));
    window.c64.change({ cpu: { flags: { interrupt_disable: true } } });
    window.c64.jumpTo(0xc000);
  }, bytes);
}

for (const [width, height] of [[1024, 768], [1280, 800], [1600, 1000]]) {
  for (const program of ["turnip-patrol", "night-train"] as const) {
    test(`Inside shows ${program} all at once at ${width} by ${height}, with nothing cut off`, async ({ page }) => {
      await page.setViewportSize({ width, height });
      await open(page, "inside", program);
      for (const name of ["Code", "Registers", "Stack", "Routines", "Used here", "Just ran", "What happens next", "All of memory", "Status", "Speed and stepping"]) {
        await expect(region(page, name)).toBeInViewport({ ratio: ALL });
      }
      await expect(page.getByRole("application")).toBeInViewport({ ratio: ALL });
      await expect(region(page, program === "night-train" ? "Cartridge" : "Bytes")).toBeInViewport({ ratio: ALL });
      for (const letters of LETTERS) expect(await sizeWith(page, letters)).toEqual([width, height]);
      for (const button of await page.locator("header button:visible").all()) await expect(button).toBeInViewport({ ratio: ALL });
    });
  }
}

for (const view of ["split", "inside"] as const) {
  test(`${view}: a pane's corner button covers no other control`, async ({ page }) => {
    await open(page, view);
    await press(page, "Pause");
    for (const [width, height] of [[1024, 768], [1100, 800], [1280, 800], [1600, 1000]]) {
      await page.setViewportSize({ width, height });
      for (const letters of LETTERS) {
        await sizeWith(page, letters);
        const covered = await page.evaluate(() => [...document.querySelectorAll("main button:not(.corner *), main input, main select")].filter((it) => {
          const { left, top, width, height } = it.getBoundingClientRect();
          // Lists have rows above and below what shows of them.
          for (let list = it.parentElement; list; list = list.parentElement) {
            const shows = list.getBoundingClientRect();
            if (getComputedStyle(list).overflowY !== "visible" && (top + height / 2 < shows.top || top + height / 2 > shows.bottom)) return false;
          }
          const found = width > 0 && [0.1, 0.5, 0.9].map((part) => document.elementFromPoint(left + width * part, top + height / 2));
          return found && found.some((other) => other?.closest(".corner")?.parentElement!.contains(it));
        }).map((it) => it.getAttribute("aria-label") ?? it.textContent));
        expect(covered, `${width} by ${height}, ${letters}`).toEqual([]);
      }
    }
  });
}

for (const view of ["split", "inside"] as const) {
  test(`${view}: nothing moves on pausing, stepping or resuming`, async ({ page }) => {
    await open(page, view);
    // The list of what ran fills up first.
    await expect.poll(() => cycles(page)).toBeGreaterThan(500_000);
    const before = await places(page);
    expect(before.length).toBeGreaterThan(8);
    await press(page, "Pause");
    expect(await places(page)).toEqual(before);
    for (const step of ["Cycle", "Instruction", "Frame", "Back"]) {
      await press(page, step);
      expect(await places(page), step).toEqual(before);
    }
    await press(page, "Resume");
    expect(await places(page)).toEqual(before);
    await pauseAt(page, 0x1174);
    expect((await places(page)).slice(0, 5)).toEqual(before.slice(0, 5));
  });

  test(`${view}: says what the next instruction will do, and it does that`, async ({ page }) => {
    await open(page, view);
    await pauseAt(page, 0x1174);
    // Whichever alien this is, as if it were the first, over the fifth turnip.
    await page.evaluate(() => {
      window.c64.poke(0x49, 4);
      window.c64.change({ cpu: { x: 0, y: 0 } });
    });
    const next = region(page, "What happens next");
    for (const words of ["Next: LDY raider_spot,X", "0049 + X (00) is 0049", "reads 0049 and finds 04", "Y goes from 00 to 04", "4 cycles"]) {
      await expect(next).toContainText(words);
    }
    await expect(next).toContainText("is 0049 reads 0049 and finds 04 Y goes from 00 to 04");
    await expect(code(page).locator("[aria-current]")).toContainText("raider_spot+0 = $04");
    await expect(region(page, "Status")).toContainText("Paused at 1174 (in pull): LDY raider_spot,X");
    await press(page, "Instruction");
    const y = page.locator('[data-register="Y"]');
    await expect(y).toHaveText("04");
    // It is marked as new, and the ones that stayed aren't.
    await expect(y.getByRole("button")).toHaveClass(/changed/);
    await expect(page.locator('[data-register="A"]').getByRole("button")).not.toHaveClass(/changed/);
    await expect(next).toContainText("Next: JSR take_turnip");
    await expect(next).toContainText("jumps to 13DA");
  });
}

test("says for each cycle of an instruction what was read or written, where, and why", async ({ page }) => {
  await open(page, "inside");
  await run(page, 0x8d, 0x00, 0xdc, 0x4c, 0x00, 0xc0); // STA $DC00, JMP $C000
  const said: string[] = [];
  for (let tries = 0; tries < 60 && said.length < 4; tries++) {
    await press(page, "Cycle");
    // The video chip can hold it up first.
    const waited = await page.evaluate(() => window.c64.recentCycles(1)[0].stalled);
    if (!waited) said.push((await page.getByTestId("cycle").innerText()).replace(/\s+/g, " "));
  }
  expect(said).toEqual([
    "Last cycle: read 8D from C000 fetch opcode",
    "Last cycle: read 00 from C001 read address low byte",
    "Last cycle: read DC from C002 read address high byte",
    expect.stringMatching(/^Last cycle: wrote [0-9A-F]{2} to DC00 write to memory$/),
  ]);
});

test("says whether a branch will jump", async ({ page }) => {
  await open(page, "split");
  await run(page, 0x38, 0x90, 0x02, 0xb0, 0xfb); // SEC, BCC C005, BCS C000
  const next = region(page, "What happens next");
  await press(page, "Instruction");
  await expect(next).toContainText("C is 1, so it carries on below");
  await press(page, "Instruction");
  await expect(next).toContainText("C is 1, so it jumps to C000");
});

test("choosing a place in the strip shows it in the code, by mouse and by key", async ({ page }) => {
  await open(page, "inside");
  await expect(code(page)).toBeVisible();
  await press(page, "Pause");
  const strip = page.getByRole("slider", { name: /place in memory/ });
  const { width, height } = (await strip.boundingBox())!;
  await strip.click({ position: { x: (0x1174 / 0x10000) * width, y: height / 2 } });
  // One pixel is about fifty bytes.
  expect(Math.abs(Number(await chosen(page).getAttribute("data-line")) - 0x1174)).toBeLessThan(100);
  await strip.focus();
  await page.keyboard.press("End");
  await expect(strip).toHaveAttribute("aria-valuetext", /^F/);
  const end = Number(await strip.getAttribute("aria-valuenow"));
  await expect(chosen(page)).toBeInViewport();
  expect(Math.abs(Number(await chosen(page).getAttribute("data-line")) - end)).toBeLessThan(8);
  await page.keyboard.press("Home");
  await expect(chosen(page)).toHaveAttribute("data-line", "0");
  await expect(strip).toHaveAccessibleDescription(/Code: \d+ KB from [0-9A-F]{4}\..*Stack: 256 bytes from 0100\./);
});

test("names have lines of their own, and jumps have arrows", async ({ page }) => {
  await page.setViewportSize({ width: 1600, height: 1000 });
  await open(page, "inside");
  await pauseAt(page, 0x1174);
  const name = code(page).locator(".name", { hasText: "pull" });
  await expect(name).toBeVisible();
  // It is no line of its own to those who can't see it, but part of the one it is for.
  await expect(code(page).getByRole("option", { name: /pull/ }).first()).toHaveAttribute("data-line", String(0x116e));
  await name.getByText("pull", { exact: true }).click();
  await expect(chosen(page)).toHaveAttribute("data-line", String(0x116e));
  await expect(chosen(page)).toContainText("LDA raider_time,X");
  await expect(code(page).locator(".jumps .pointed")).toHaveCount(0);
  const branch = code(page).locator(`[role=option][data-line="${0x1172}"]`);
  await expect(branch).toContainText("if less, C = 0");
  await branch.locator(".address").click();
  await expect(code(page).locator(".jumps .pointed")).toHaveCount(1);
});

for (const [computer, program, own] of [["a C64", "turnip-patrol", ["Sprites", "Line"]], ["an NES", "night-train", ["Cartridge", "Tiles"]]] as const) {
  test(`every panel is still there, on ${computer}`, async ({ page }) => {
    const both = ["Code", "Graph", "Memory", "Map", "Sound", "Bus", "Chips", "Look up", "Stack", "Calls", "Used here", "Uses", "Breakpoints", "Routines", "Variables"];
    await open(page, "inside", program);
    await page.reload();
    for (const name of [...both, ...own]) {
      const tab = page.getByRole("tab", { name, exact: true });
      await tab.click();
      const panel = page.locator(`[id="${await tab.getAttribute("aria-controls")}"]`);
      await expect(panel.getByRole("region")).toBeVisible();
    }
    await expect(page.getByRole("tab")).toHaveCount(both.length + own.length);
  });
}

// Those with the most to say about them.
const WORDY: [name: string, ...bytes: number[]][] = [
  ["LDA ($FB),Y", 0xb1, 0xfb],
  ["ADC ($FB),Y", 0x71, 0xfb],
  ["SBC ($FB,X)", 0xe1, 0xfb],
  ["RRA ($FB),Y", 0x73, 0xfb],
  ["JSR $13DA", 0x20, 0xda, 0x13],
  ["BRK", 0x00],
  ["PLP", 0x28],
  ["RTI", 0x40],
];

for (const [view, width, height] of [
  ["split", 375, 812], ["inside", 375, 812], ["split", 700, 900], ["split", 1024, 768], ["inside", 1024, 768], ["split", 1280, 800], ["inside", 1280, 800],
] as const) {
  test(`${view} at ${width} wide has room for all that the next instruction does`, async ({ page }) => {
    await page.setViewportSize({ width, height });
    await open(page, view);
    await press(page, "Pause");
    const next = region(page, "What happens next");
    for (const [name, ...bytes] of WORDY) {
      await page.evaluate((bytes) => {
        const { c64 } = window;
        [...bytes, 0xea, 0xea].forEach((byte, index) => c64.poke(0xc000 + index, byte));
        c64.poke(0xfb, 0xf0);
        c64.poke(0xfc, 0x60);
        for (let at = 0x100; at < 0x200; at++) c64.poke(at, 0xc3);
        const flags = { interrupt_disable: true, carry: false, zero: true, negative: false, overflow: false, decimal: true };
        c64.change({ cpu: { a: 0x7f, x: 0x00, y: 0x08, flags } });
        c64.jumpTo(0xc000);
      }, bytes);
      await expect(next).toContainText(name);
      const cut = await next.evaluate((next) =>
        [...next.querySelectorAll("p")].filter((line) => line.scrollHeight > line.clientHeight + 1).map((line) => line.innerText));
      expect.soft(cut, name).toEqual([]);
    }
  });
}
