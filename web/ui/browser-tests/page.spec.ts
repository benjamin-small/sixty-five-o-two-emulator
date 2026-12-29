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
  const first = await registers.allTextContents();
  await expect.poll(() => registers.allTextContents()).not.toEqual(first);
  await expect.poll(async () => (await canvas.screenshot()).equals(before)).toBe(false);
  expect(errors).toEqual([]);
});

test("Space starts a game straight away, and the arrows and WASD move", async ({ page }) => {
  await open(page);
  expect(await variable(page, "demo")).not.toBe(0);
  await page.keyboard.press("Space");
  await playBegins(page);
  const start = await variable(page, "mole_x");
  await page.keyboard.down("d");
  await expect.poll(() => variable(page, "mole_x")).toBeGreaterThan(start + 5);
  await page.keyboard.up("d");
  await page.keyboard.down("ArrowLeft");
  await expect.poll(() => variable(page, "mole_x")).toBeLessThan(start - 5);
  await page.keyboard.up("ArrowLeft");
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
  await page.getByRole("button", { name: "Pause", exact: true }).click();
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
  await expect(page.getByRole("button", { name: /Turnip Patrol/ })).toBeVisible();
  expect(await variable(page, "demo")).not.toBe(0);
  const before = await cycles(page);
  await expect.poll(() => cycles(page)).toBeGreaterThan(before);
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
  const shown = () => page.evaluate(() => window.c64.text().join("\n"));
  await expect.poll(shown).toContain("READY.");
  await page.keyboard.type('PRINT "HI"', { delay: 120 });
  await expect.poll(shown).toContain('PRINT "HI"');
});

test("typing isn't lost when the page stalls, or keys come all at once", async ({ page }) => {
  await open(page);
  await page.getByRole("button", { name: /Choose what runs/ }).click();
  await page.getByRole("button", { name: /C64 prompt/ }).click();
  const shown = () => page.evaluate(() => window.c64.text().join("\n"));
  await expect.poll(shown).toContain("READY.");
  await page.evaluate(() => {
    setInterval(() => {
      const until = performance.now() + 200;
      while (performance.now() < until);
    }, 500);
  });
  await page.keyboard.type('PRINT "HELLO"');
  await expect.poll(shown).toContain('PRINT "HELLO"');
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

test("everything fits on a laptop's screen without scrolling", async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 720 });
  await open(page);
  expect(await page.evaluate(() => document.documentElement.scrollHeight)).toBe(720);
  // An NES has one more button.
  await open(page, "play", "deep-roots");
  await expect(page.getByRole("button", { name: "Sound off" })).toBeVisible();
  expect(await page.evaluate(() => document.documentElement.scrollHeight)).toBe(720);
  // Letters are wider on some computers, such as many with Linux.
  await page.evaluate(() => document.documentElement.style.setProperty("--sans", "Verdana, 'DejaVu Sans'"));
  expect(await page.evaluate(() => document.documentElement.scrollHeight)).toBe(720);
});
