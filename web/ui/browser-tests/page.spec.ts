import { expect, test } from "@playwright/test";
import { cycles, open, playBegins, prg, variable } from "./helpers";

test("opens on a moving game with nothing to click", async ({ page }) => {
  const errors: string[] = [];
  page.on("pageerror", (error) => errors.push(error.message));
  page.on("console", (message) => message.type() === "error" && errors.push(message.text()));
  await open(page);

  const canvas = page.locator("canvas").first();
  const before = await canvas.screenshot();
  const registers = page.locator("[data-register]");
  const seen = new Set<string>();
  for (let i = 0; i < 10; i++) seen.add((await registers.allTextContents()).join(" "));
  await page.waitForTimeout(500);
  expect((await canvas.screenshot()).equals(before)).toBe(false);
  expect(seen.size).toBeGreaterThan(1);
  expect(errors).toEqual([]);
});

test("Space starts a game straight away, and the arrows and WASD move", async ({ page }) => {
  await open(page);
  expect(await variable(page, "demo")).not.toBe(0);
  await page.keyboard.press("Space");
  await playBegins(page);
  const RIGHT = 1;
  const LEFT = 3;
  await page.keyboard.down("d");
  await expect.poll(() => variable(page, "heading")).toBe(RIGHT);
  await page.keyboard.up("d");
  await page.keyboard.press("ArrowLeft");
  await expect.poll(() => variable(page, "heading")).toBe(LEFT);
});

test("Tab leaves the game, and further keys don't reach it", async ({ page }) => {
  await open(page);
  await expect(page.getByRole("application")).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(page.getByRole("application")).not.toBeFocused();
  await page.keyboard.press("w");
  expect(await page.evaluate(() => window.c64.joystick2.up)).toBe(false);
  await page.waitForTimeout(300);
  expect(await variable(page, "demo")).not.toBe(0);
});

test("pauses, and a single cycle says what it did", async ({ page }) => {
  await open(page);
  await page.getByRole("button", { name: "Pause" }).click();
  const before = await cycles(page);
  await page.getByRole("button", { name: "Cycle", exact: true }).click();
  expect(await cycles(page)).toBe(before + 1);

  const last = await page.evaluate(() => window.c64.recentCycles(1)[0]);
  const hex = (value: number, digits: number) => value.toString(16).toUpperCase().padStart(digits, "0");
  const shown = page.getByTestId("cycle");
  await expect(shown).toContainText(hex(last.address, 4));
  await expect(shown).toContainText(hex(last.value, 2));
  await expect(shown).toContainText(last.is_write ? "wrote" : "read");
  await expect(shown).toContainText(last.stalled ? "waiting for the video chip" : last.purpose);

  await page.getByRole("button", { name: "Resume" }).click();
  await expect.poll(() => cycles(page)).toBeGreaterThan(before + 1000);
});

test("slowed down, the beam shows and time crawls", async ({ page }) => {
  await open(page);
  const slider = page.getByRole("slider", { name: "Speed" });
  await expect(slider).toHaveAttribute("aria-valuetext", "Real time");
  await slider.focus();
  await page.keyboard.press("Home");
  await expect(slider).toHaveAttribute("aria-valuetext", "1 cycle a second");
  const before = await cycles(page);
  await page.waitForTimeout(2500);
  const ran = (await cycles(page)) - before;
  expect(ran).toBeGreaterThanOrEqual(1);
  expect(ran).toBeLessThanOrEqual(4);

  await page.evaluate(() => {
    while (!window.c64.beam()) window.c64.run(100);
  });
  await expect(page.locator(".beam")).toBeVisible();
});

test("runs someone's own program and says what is missing", async ({ page }) => {
  await open(page);
  await page.getByRole("button", { name: /Choose what runs/ }).click();
  await page
    .getByLabel("Open a .prg file")
    .setInputFiles(prg("bird.prg", 0x00, 0xc0, 0xa9, 0x01, 0x8d, 0x15, 0xd0, 0x4c, 0x05, 0xc0));
  await expect(page.getByRole("dialog")).toBeHidden();
  await expect(page.getByRole("application")).toBeFocused();
  await expect(page.getByRole("status").filter({ hasText: "bird.prg uses sprites" })).toBeVisible();
  const before = await cycles(page);
  await expect.poll(() => cycles(page)).toBeGreaterThan(before);
});

test("a file that can't be used says why, and the game goes on", async ({ page }) => {
  await open(page);
  await page.getByRole("button", { name: /Choose what runs/ }).click();
  await page.getByLabel("Open a .prg file").setInputFiles(prg("empty.prg", 1));
  const dialog = page.getByRole("dialog");
  await expect(dialog.getByRole("alert")).toContainText("empty.prg can't be used: too short");
  await page.keyboard.press("Escape");
  await expect(page.getByRole("button", { name: /Pellet Eater/ })).toBeVisible();
  expect(await variable(page, "lives")).toBe(3);
});

test("a dropped file runs", async ({ page }) => {
  await open(page);
  const data = await page.evaluateHandle(() => {
    const data = new DataTransfer();
    data.items.add(new File([new Uint8Array([0, 0xc0, 0xee, 0x20, 0xd0, 0x4c, 0, 0xc0])], "border.prg"));
    return data;
  });
  await page.dispatchEvent("body", "drop", { dataTransfer: data });
  await expect(page.getByRole("button", { name: /border\.prg/ })).toBeVisible();
});

test("the prompt takes typing", async ({ page }) => {
  await open(page);
  await page.getByRole("button", { name: /Choose what runs/ }).click();
  await page.getByRole("button", { name: /C64 prompt/ }).click();
  await page.keyboard.type('PRINT "HI"', { delay: 120 });
  await expect
    .poll(() => page.evaluate(() => window.c64.text().join("\n")))
    .toContain('PRINT "HI"');
});

test("own ROMs can be used and put back", async ({ page }) => {
  await open(page);
  await page.getByRole("button", { name: /Choose what runs/ }).click();
  await page.getByText("Use your own C64 ROMs").click();
  await page
    .getByLabel("Choose a Characters file")
    .setInputFiles(prg("letters.bin", ...new Array(4096).fill(0xaa)));
  await expect(page.getByText("letters.bin")).toBeVisible();
  expect(await page.evaluate(() => window.c64.roms.characters![0])).toBe(0xaa);
  await page.getByRole("button", { name: "Go back to the built-in ROMs" }).click();
  await expect(page.getByText("letters.bin")).toBeHidden();
});

test("every control has a name", async ({ page }) => {
  await open(page);
  const unnamed = await page.evaluate(() =>
    [...document.querySelectorAll<HTMLElement>("button, input, a, summary")]
      .filter((control) => {
        const labels = (control as HTMLInputElement).labels;
        const name = control.getAttribute("aria-label") ?? control.textContent;
        return !name?.trim() && !(labels?.[0]?.textContent ?? "").trim();
      })
      .map((control) => control.outerHTML),
  );
  expect(unnamed).toEqual([]);
});

test("asks no other site for anything", async ({ page, baseURL }) => {
  const elsewhere: string[] = [];
  page.on("request", (request) => {
    const { protocol } = new URL(request.url());
    if (protocol.startsWith("http") && !request.url().startsWith(baseURL!)) elsewhere.push(request.url());
  });
  await open(page);
  await page.getByRole("button", { name: "About" }).click();
  await expect(page.getByRole("link", { name: /LGPL/ })).toBeVisible();
  await page.keyboard.press("Escape");
  await page.getByRole("button", { name: /Choose what runs/ }).click();
  await page.getByRole("button", { name: /C64 prompt/ }).click();
  await page.waitForTimeout(500);
  expect(elsewhere).toEqual([]);
});

test.describe("with less motion asked for", () => {
  test.use({ contextOptions: { reducedMotion: "reduce" } });

  test("panels change at most twice a second", async ({ page }) => {
    await open(page);
    await page.waitForTimeout(600);
    const changes = await page.evaluate(async () => {
      const strip = document.querySelector('[aria-label="Processor"]')!;
      // Everything changed in one update arrives together.
      let updates = 0;
      const observer = new MutationObserver(() => updates++);
      observer.observe(strip, { subtree: true, characterData: true, childList: true, attributes: true });
      await new Promise((done) => setTimeout(done, 3000));
      return updates;
    });
    expect(changes).toBeGreaterThan(0);
    expect(changes).toBeLessThanOrEqual(7);
  });
});

test("everything fits on a laptop's screen without scrolling", async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 720 });
  await open(page);
  expect(await page.evaluate(() => document.documentElement.scrollHeight)).toBe(720);
});
