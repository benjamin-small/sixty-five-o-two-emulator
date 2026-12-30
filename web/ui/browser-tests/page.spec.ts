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
  await expect(shown).toContainText(last.stalled ? "waiting" : last.purpose);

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

test("runs someone's own program that plays a note, and has nothing to warn about", async ({ page }) => {
  await open(page);
  await page.getByRole("button", { name: /Choose what runs/ }).click();
  await page
    .getByLabel("Open a .prg file")
    // LDA #$11, STA $D404: a note
    .setInputFiles(prg("bird.prg", 0x00, 0xc0, 0xa9, 0x11, 0x8d, 0x04, 0xd4, 0x4c, 0x05, 0xc0));
  await expect(page.getByRole("dialog")).toBeHidden();
  await expect(page.getByRole("application")).toBeFocused();
  const before = await cycles(page);
  await expect.poll(() => cycles(page)).toBeGreaterThan(before);
  expect(await page.evaluate(() => window.c64.sid.voices[0].envelope.held)).toBe(true);
  await expect(page.getByText("can't do yet")).toBeHidden();
  await expect(page.getByRole("button", { name: "Sound off" })).toBeVisible();
});

test("shows a program's sprite, and has nothing to warn about", async ({ page }) => {
  await open(page);
  await page.getByRole("button", { name: /Choose what runs/ }).click();
  // LDA #$FF, LDX #$3E, STA $2FC0,X, DEX, BPL to there, LDX #$BF, STX $07F8, LDX #$64,
  // STX $D000, STX $D001, LDX #1, STX $D027, STX $D015: a solid white block.
  await page
    .getByLabel("Open a .prg file")
    .setInputFiles(
      prg(
        "block.prg", 0x00, 0xc0, 0xa9, 0xff, 0xa2, 0x3e, 0x9d, 0xc0, 0x2f, 0xca, 0x10, 0xfa,
        0xa2, 0xbf, 0x8e, 0xf8, 0x07, 0xa2, 0x64, 0x8e, 0x00, 0xd0, 0x8e, 0x01, 0xd0,
        0xa2, 0x01, 0x8e, 0x27, 0xd0, 0x8e, 0x15, 0xd0, 0x4c, 0x1f, 0xc0,
      ),
    );
  await expect(page.getByRole("dialog")).toBeHidden();
  // The sprite is at 100, 100, which is 108 across the picture and 85 down.
  const dot = (x: number) =>
    page
      .locator("canvas")
      .first()
      .evaluate((canvas: HTMLCanvasElement, x) => [...canvas.getContext("2d")!.getImageData(x, 90, 1, 1).data.slice(0, 3)], x);
  await expect.poll(() => dot(110)).toEqual([255, 255, 255]);
  expect(await dot(104)).not.toEqual([255, 255, 255]);
  expect(await page.evaluate(() => window.c64.missingHardware())).toEqual([]);
  await expect(page.getByText("can't do yet")).toBeHidden();
});

test("shows a program's bitmap, and has nothing to warn about", async ({ page }) => {
  await open(page);
  await page.getByRole("button", { name: /Choose what runs/ }).click();
  // LDA #$3B, STA $D011, LDA #$18, STA $D018, LDA #$FF, STA $2000, LDA #$21, STA $0400:
  // a bitmap with 8 dots in its corner, and those in red.
  await page
    .getByLabel("Open a .prg file")
    .setInputFiles(
      prg(
        "dots.prg", 0x00, 0xc0, 0xa9, 0x3b, 0x8d, 0x11, 0xd0, 0xa9, 0x18, 0x8d, 0x18, 0xd0,
        0xa9, 0xff, 0x8d, 0x00, 0x20, 0xa9, 0x21, 0x8d, 0x00, 0x04, 0x4c, 0x14, 0xc0,
      ),
    );
  await expect(page.getByRole("dialog")).toBeHidden();
  const corner = () =>
    page
      .getByRole("application")
      .locator("canvas")
      .first()
      .evaluate((canvas: HTMLCanvasElement) => [...canvas.getContext("2d")!.getImageData(32, 35, 1, 1).data]);
  await expect.poll(corner).toEqual([0x68, 0x37, 0x2b, 0xff]);
  expect(await page.evaluate(() => window.c64.missingHardware())).toEqual([]);
  await expect(page.getByText("can't do yet")).toBeHidden();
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
