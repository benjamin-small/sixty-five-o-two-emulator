import { readFileSync } from "node:fs";
import { expect, type Page, test } from "@playwright/test";
import { cycles, file, open, variable } from "./helpers";

const cartridge = (game: string) => readFileSync(`../../crates/roms/${game}/${game}.nes`);
const panel = (page: Page) => page.getByRole("region", { name: "Cartridge" });

/** Which bank the first window shows, as the panel says. */
const shown = async (page: Page) => (await panel(page).locator(".window").first().textContent())!.match(/(\d+)\s*$/)![1];

/** Run the demo until it walks into a region that is in another bank. */
async function toNextRegion(page: Page) {
  await page.evaluate(() => {
    const before = window.nes.bankAt(0x8000);
    for (let frame = 0; frame < 6000 && window.nes.bankAt(0x8000) === before; frame++) window.nes.runFrame();
  });
}

test("changes computers from one list, with everything that belongs to each", async ({ page }) => {
  const errors: string[] = [];
  page.on("pageerror", (error) => errors.push(error.message));
  await open(page, "split");
  await expect(page.getByRole("tab", { name: "Cartridge" })).toBeHidden();
  await expect(page.getByText("Keys act as")).toBeVisible();

  await page.getByRole("button", { name: /Choose what runs/ }).click();
  await expect(page.getByRole("heading", { name: "Nintendo Entertainment System" })).toBeVisible();
  await page.getByRole("button", { name: /Deep Roots/ }).click();
  await expect(panel(page)).toBeVisible();
  await expect(page.getByText("X is A, Z is B")).toBeVisible();
  await expect(page.getByText("Keys act as")).toBeHidden();
  expect(await page.evaluate(() => [window.c64, window.nes.boardName])).toEqual([undefined, "MMC1"]);
  expect(new URL(page.url()).hash).toContain("program=deep-roots");
  // The picture has a different shape, and isn't stretched.
  const screen = (await page.locator("canvas").first().boundingBox())!;
  expect(screen.width / screen.height).toBeGreaterThan(1);

  await page.getByRole("button", { name: /Choose what runs/ }).click();
  await page.getByRole("button", { name: /Pellet Eater/ }).click();
  await expect(page.getByText("Keys act as")).toBeVisible();
  await expect(page.getByRole("tab", { name: "Tiles" })).toBeHidden();
  expect(errors).toEqual([]);
});

test("Enter starts Deep Roots, and the arrows move", async ({ page }) => {
  await open(page, "play", "deep-roots");
  await expect(page.getByRole("application")).toBeFocused();
  const PLAYING = await startDeepRoots(page);
  expect(await variable(page, "mode", "deep-roots")).toBe(PLAYING);
  const start = await place(page);
  // Whichever way isn't blocked. Look after each key, as all four can lead back to the start.
  const places = [];
  for (const key of ["ArrowRight", "ArrowLeft", "ArrowDown", "ArrowUp"]) {
    await page.keyboard.down(key);
    await page.waitForTimeout(500);
    await page.keyboard.up(key);
    places.push(await place(page));
  }
  expect(places).not.toEqual([start, start, start, start]);
});

const place = async (page: Page) => [await variable(page, "mole_x", "deep-roots"), await variable(page, "mole_y", "deep-roots")];

/** Press Start until a game goes on, and return the mode it is in then. */
async function startDeepRoots(page: Page): Promise<number> {
  const demo = await variable(page, "mode", "deep-roots");
  await expect
    .poll(async () => {
      await page.keyboard.press("Enter");
      await page.waitForTimeout(300);
      return page.evaluate(() => window.nes.controller1.buttons.start);
    })
    .toBe(false);
  await expect.poll(() => variable(page, "mode", "deep-roots")).not.toBe(demo);
  await page.waitForTimeout(1000);
  return variable(page, "mode", "deep-roots");
}

test("shows both banks a picture can switch between, and which it picked", async ({ page }) => {
  await open(page, "inside", "deep-roots");
  const odd = Buffer.from(cartridge("night-train"));
  odd[6] = (odd[6] & 0x0f) | 0x90; // Mapper 9, the MMC2
  await page.getByRole("button", { name: /Choose what runs/ }).click();
  await page.getByLabel(/Open a .prg file/).setInputFiles(file("boxers.nes", odd));
  await page.getByRole("button", { name: "Pause", exact: true }).click();
  await page.evaluate(() => {
    const { nes } = window;
    const board = { ...nes.board, picture_banks: [[1, 2], [3, 0]], second: [true, false] };
    nes.change({ cartridge: { ...nes.cartridge, board } as typeof nes.cartridge });
  });
  const choices = panel(page).getByRole("list", { name: "The picture picks" });
  await expect(choices.getByRole("listitem")).toHaveText([/0000\s*bank 1\s*after shape FD\s*bank 2\s*after shape FE/, /1000\s*bank 3.*bank 0/s]);
  await expect(choices.getByRole("button", { name: "showing" })).toHaveText(["bank 2", "bank 3"]);
  await choices.getByRole("button", { name: "Bank 1" }).click();
  await expect(page.getByRole("region", { name: "Tiles" })).toBeVisible();
});

test("shows what sprites, the background and the processor each see with an MMC5", async ({ page }) => {
  await open(page, "inside", "deep-roots");
  const odd = Buffer.from(cartridge("night-train"));
  odd[6] = (odd[6] & 0x0f) | 0x50; // Mapper 5
  odd[10] = 0x0a; // 64 KB of memory, as 64 shifted by 10
  await page.getByRole("button", { name: /Choose what runs/ }).click();
  await page.getByLabel(/Open a .prg file/).setInputFiles(file("castle.nes", odd));
  await page.getByRole("button", { name: "Pause", exact: true }).click();
  await expect(panel(page).getByRole("heading", { name: "The video chip sees" })).toBeVisible();
  await page.evaluate(() => {
    const { nes } = window;
    const board = { ...nes.board, tall: true, picture_banks: [3, 1, 2, 3, 4, 5, 6, 7, 9, 10, 11, 12], program_banks: [0, 2, 0x81, 0x82, 0xff] };
    nes.change({ cartridge: { ...nes.cartridge, board } as typeof nes.cartridge });
  });
  for (const name of ["Sprites see", "The background sees"]) await expect(panel(page).getByRole("heading", { name })).toBeVisible();
  await expect(panel(page)).toContainText("Program RAM, 64 KB in 8 banks of 8 KB");
  await expect(panel(page).getByRole("heading", { level: 3 })).toHaveText(["The processor sees", "The processor sees", "Sprites see", "The background sees", "The chip itself", "Latest switches"]);
  await expect(panel(page).getByRole("button", { name: "MMC5 board" })).toHaveCount(1);
  // Memory shows where it is in view.
  const memory = panel(page).locator('.bank[data-chip="ProgramRam"]');
  await expect(memory.nth(5)).toBeDisabled();
  await memory.nth(2).click();
  await expect(page.getByRole("region", { name: "Bytes" }).getByText("8000", { exact: true }).first()).toBeVisible();
  // The same bank is in view twice, and each window leads to its own place.
  await page.evaluate(() => {
    const { nes } = window;
    nes.change({ cartridge: { ...nes.cartridge, board: { ...nes.board, program_banks: [2, 2, 0x81, 0x82, 0xff] } as typeof nes.board } });
  });
  for (const start of ["6000", "8000"]) {
    await page.getByRole("tab", { name: "Cartridge" }).click();
    await panel(page).locator('.window[data-chip="ProgramRam"]').filter({ hasText: start }).click();
    await expect(page.getByRole("region", { name: "Bytes" }).getByText(start, { exact: true }).first()).toBeVisible();
  }
  // The shapes of one, and then of the other.
  await page.getByRole("tab", { name: "Tiles" }).click();
  const tiles = page.getByRole("region", { name: "Tiles" });
  const picture = () => tiles.locator("canvas").evaluate((canvas: HTMLCanvasElement) => canvas.toDataURL());
  await expect(tiles.getByRole("button", { name: "Background", exact: true, pressed: true })).toBeVisible();
  const before = await picture();
  await tiles.getByRole("button", { name: "Sprites", exact: true, pressed: false }).click();
  await expect.poll(picture).not.toBe(before);
});

test("shows what an MMC5 does by itself, and plays its voices", async ({ page }) => {
  await open(page, "inside", "deep-roots");
  const odd = Buffer.from(cartridge("night-train"));
  odd[6] = (odd[6] & 0x0f) | 0x50; // Mapper 5
  await page.getByRole("button", { name: /Choose what runs/ }).click();
  await page.getByLabel(/Open a .prg file/).setInputFiles(file("castle.nes", odd));
  await page.getByRole("button", { name: "Pause", exact: true }).click();
  await page.evaluate(() => {
    const { nes } = window;
    const orders = [[0x5104, 1], [0x5200, 0xd4], [0x5201, 30], [0x5202, 3], [0x5015, 1], [0x5000, 0xbf], [0x5002, 253], [0x5003, 0], [0x5011, 90]];
    for (const [address, value] of orders) nes.busWrite(address, value);
    nes.run(3);
  });
  await expect(panel(page).getByRole("heading", { name: "The chip itself" })).toBeVisible();
  await expect(panel(page)).toContainText("Columns 20 to 31, starting at line 30, bank 3");
  await expect(panel(page)).toContainText("Colors and shapes for each tile");
  await expect(panel(page)).toContainText(/The chip itself picks \d+ pieces? of 4 KB for the picture/);
  await page.getByRole("tab", { name: "Sound" }).click();
  const sound = page.getByRole("region", { name: "Sound", exact: true });
  await expect(sound.getByRole("heading", { level: 3 })).toHaveText(["Pulse 1", "Pulse 2", "Triangle", "Noise", "Recording", "Pulse 3", "Pulse 4", "Recording 2", "Latest writes"]);
  const pulse = sound.getByRole("listitem", { name: "Pulse 3" });
  await expect(pulse).toContainText("A4");
  await pulse.getByRole("button", { name: "Only this, Pulse 3" }).click();
  await expect(sound.getByRole("listitem", { name: "Recording 2" })).toContainText("Muted.");
  await expect(sound).toContainText("Recording 2: put the speaker at 90 of 255");
});

test("lists the banks of a chip that isn't in view", async ({ page }) => {
  await open(page, "inside", "deep-roots");
  const odd = Buffer.from(cartridge("night-train"));
  [odd[6], odd[7]] = [(odd[6] & 0x0f) | 0x70, 0x70]; // Mapper 119, TQROM
  await page.getByRole("button", { name: /Choose what runs/ }).click();
  await page.getByLabel(/Open a .prg file/).setInputFiles(file("ball.nes", odd));
  await page.getByRole("button", { name: "Pause", exact: true }).click();
  await expect(panel(page)).toContainText("Picture RAM, 8 KB in 8 banks of 1 KB");
  await expect(panel(page)).toContainText("Nothing from here");
  await panel(page).getByRole("button", { name: "Bank 5", exact: true }).last().click();
  await expect(page.getByRole("region", { name: "Tiles" })).toBeVisible();
});

test("the Cartridge panel shows a bank being switched, and by what", async ({ page }) => {
  await open(page, "split", "deep-roots");
  const before = await shown(page);
  await expect(panel(page)).toContainText("Program ROM, 128 KB in 8 banks of 16 KB");
  await toNextRegion(page);
  await expect.poll(() => shown(page)).not.toBe(before);
  const now = await shown(page);
  await expect(panel(page).getByRole("button", { name: `Bank ${now}, showing` }).first()).toBeVisible();
  const latest = panel(page).getByRole("list", { name: "Latest switches" }).getByRole("listitem").first();
  await expect(latest).toContainText(`${before} to ${now}`);
  await expect(latest).toContainText("by choose_bank");

  await latest.getByRole("button").click();
  // The last of the five writes that MMC1 takes, and the end of the routine. Where that is changes with the game.
  await expect(page.getByRole("region", { name: "Code" })).toContainText(/8D 00 E0 STA \$E000\s+[0-9A-F]{4} 60 RTS/);
});

test("nothing moves when a click takes the keys away from the screen", async ({ page }) => {
  await open(page, "inside", "deep-roots");
  const bank = panel(page).getByRole("button", { name: "Bank 3", exact: true });
  await page.getByRole("application").focus();
  const before = await bank.boundingBox();
  await page.getByRole("application").blur();
  await expect(page.getByText("Click the screen to use the keyboard.")).toBeVisible();
  expect(await bank.boundingBox()).toEqual(before);
});

test("choosing a bank shows its code, and the game goes on with its own", async ({ page }) => {
  await open(page, "inside", "deep-roots");
  const own = await shown(page);
  const other = own === "3" ? "2" : "3";
  await panel(page).getByRole("button", { name: `Bank ${other}`, exact: true }).click();
  await expect(panel(page).getByRole("status")).toContainText(`You are looking at bank ${other}`);
  await expect(page.getByRole("button", { name: "Resume" })).toBeVisible();
  await expect(page.getByRole("region", { name: "Code" })).toContainText("JMP move");
  expect(await page.evaluate(() => window.nes.bankAt(0x8000))).toBe(Number(other));

  await panel(page).getByRole("button", { name: "Put it back" }).click();
  await expect(panel(page).getByRole("status")).toBeHidden();
  expect(await page.evaluate(() => window.nes.bankAt(0x8000))).toBe(Number(own));
  await panel(page).getByRole("button", { name: `Bank ${other}`, exact: true }).click();
  await page.getByRole("button", { name: "Resume" }).click();
  expect(await page.evaluate(() => window.nes.bankAt(0x8000))).toBe(Number(own));
  const before = await cycles(page);
  await expect.poll(() => cycles(page)).toBeGreaterThan(before + 100_000);
  await expect(page.getByRole("button", { name: "Pause", exact: true })).toBeVisible();
});

test("the Tiles panel draws the shapes in view, and others when they change", async ({ page }) => {
  await open(page, "split", "night-train");
  await page.getByRole("button", { name: "Pause", exact: true }).click();
  await page.getByRole("tab", { name: "Tiles" }).click();
  const canvas = page.getByRole("region", { name: "Tiles" }).locator("canvas");
  const pixels = () => canvas.evaluate((canvas: HTMLCanvasElement) => canvas.toDataURL());
  await expect.poll(() => canvas.evaluate((canvas: HTMLCanvasElement) => {
    const { data } = canvas.getContext("2d")!.getImageData(0, 0, canvas.width, canvas.height);
    return new Set(new Uint32Array(data.buffer)).size;
  })).toBeGreaterThan(5);
  const before = await pixels();
  // Put the last banks where the first are, as a game would. Step only a cycle,
  // because the game puts its own back near the end of each picture.
  await page.evaluate(() => {
    window.nes.busWrite(0x8000, 0);
    window.nes.busWrite(0x8001, 12);
  });
  await page.getByRole("button", { name: "Cycle", exact: true }).click();
  await expect.poll(pixels).not.toBe(before);
});

test("what the games' guides say to type in the console works", async ({ page }) => {
  // The game has to get there by itself, twice.
  test.setTimeout(150_000);
  for (const [game, name] of [["night-train", "new_part"], ["deep-roots", "choose_bank"]] as const) {
    await page.goto("about:blank");
    await open(page, "inside", game);
    await page.getByRole("button", { name: "Console" }).click();
    const terminal = page.locator(".xterm-rows");
    await expect(terminal).toContainText("Try:");
    await page.keyboard.type(`break ${name}`);
    await page.keyboard.press("Enter");
    await expect(terminal).toContainText("Will pause at");
    await expect(page.getByRole("button", { name: "Resume" })).toBeVisible({ timeout: 60_000 });
    await expect(page.getByRole("region", { name: "Code" })).toContainText(name);
  }
});

test("someone's own cartridge runs, and one with an unknown board says so", async ({ page }) => {
  await open(page);
  await page.getByRole("button", { name: /Choose what runs/ }).click();
  await page.getByLabel(/Open a .prg file/).setInputFiles(file("mine.nes", cartridge("night-train")));
  await expect(page.getByRole("dialog")).toBeHidden();
  await expect(page.getByRole("button", { name: /mine\.nes/ })).toBeVisible();

  const odd = cartridge("deep-roots");
  odd[6] = (odd[6] & 0x0f) | 0xd0;
  await page.getByRole("button", { name: /Choose what runs/ }).click();
  await page.getByLabel(/Open a .prg file/).setInputFiles(file("castle.nes", odd));
  await expect(page.getByRole("dialog").getByRole("alert")).toContainText(/castle\.nes can't be used: .*mapper 13/);
  await page.keyboard.press("Escape");
  await expect(page.getByRole("button", { name: /mine\.nes/ })).toBeVisible();
  const before = await cycles(page);
  await expect.poll(() => cycles(page)).toBeGreaterThan(before);
});

test("a cartridge's saved memory is there after closing the page", async ({ page }) => {
  await open(page, "play", "deep-roots");
  await page.evaluate(() => window.nes.poke(0x7ffe, 0x5a));
  await page.reload();
  await page.getByRole("application").waitFor();
  expect(await page.evaluate(() => window.nes.peek(0x7ffe))).toBe(0x5a);
});
