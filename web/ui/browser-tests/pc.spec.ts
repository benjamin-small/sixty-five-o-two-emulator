import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { expect, test } from "@playwright/test";
import { cycles, file, LETTERS, open, playBegins, sizeWith } from "./helpers";
import { angle, choose, com, gameBegins, held, isDemo, openPc, pcText, READER, run, SAVER, TYPEWRITER } from "./pc-helpers";
import { isDeaf } from "./speakers";

const picker = /Choose what runs/;

// Picking

test("nothing of the PC is downloaded before someone picks a DOS program", async ({ page }) => {
  const asked: string[] = [];
  page.on("request", (request) => asked.push(request.url()));
  await open(page);
  await page.keyboard.press("Space");
  await playBegins(page);
  await page.getByRole("button", { name: picker }).click();
  await expect(page.getByRole("button", { name: /Keeper's Light/ })).toBeVisible();
  expect(asked.filter((url) => /wasm.pc/.test(url))).toEqual([]);
  await page.getByRole("button", { name: /Keeper's Light/ }).click();
  await expect(page.getByRole("application", { name: "PC screen: Keeper's Light" })).toBeFocused();
  expect(asked.filter((url) => /wasm_pc_bg.*\.wasm/.test(url))).toHaveLength(1);
  expect(asked.filter((url) => !url.startsWith(new URL(page.url()).origin) && !/^(data|blob):/.test(url))).toEqual([]);
  await expect(page).toHaveURL(/program=keepers-light/);
});

test("the C64 waits while a PC is on, and goes on after it", async ({ page }) => {
  await open(page, "split", "pellet-eater");
  await page.getByRole("button", { name: picker }).click();
  await page.getByRole("button", { name: /Keeper's Light/ }).click();
  await page.getByRole("application", { name: /^PC screen/ }).waitFor();
  // The view stays, and nothing about a 6502 is left.
  await expect(page.getByRole("button", { name: "Split", exact: true })).toHaveAttribute("aria-pressed", "true");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("386");
  for (const name of ["Graph", "Source", "Used here", "Variables", "Routines", "Bus", "Look up", "Sound"]) await expect(page.getByRole("tab", { name })).toHaveCount(0);
  await expect(page.getByRole("region", { name: "All of memory" })).toHaveCount(0);
  expect(await page.evaluate(() => window.c64)).toBeUndefined();
  await page.getByRole("button", { name: picker }).click();
  await page.getByRole("button", { name: /Pellet Eater/ }).click();
  await expect(page.getByRole("application", { name: /^C64 screen/ })).toBeFocused();
  await expect(page.getByRole("button", { name: "Split", exact: true })).toHaveAttribute("aria-pressed", "true");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("6502");
  expect(await page.evaluate(() => window.pc)).toBeUndefined();
  const before = await cycles(page);
  await expect.poll(() => cycles(page)).toBeGreaterThan(before);
});

test("says so when the PC can't be downloaded", async ({ page }) => {
  await open(page);
  await page.route(/wasm_pc/, (route) => route.abort());
  await page.getByRole("button", { name: picker }).click();
  await page.getByRole("button", { name: /Keeper's Light/ }).click();
  await expect(page.getByRole("dialog").getByRole("alert")).toContainText("The PC couldn't be downloaded");
  const before = await cycles(page);
  await expect.poll(() => cycles(page)).toBeGreaterThan(before);
});

test("every DOS program on the list starts", async ({ page }) => {
  await openPc(page);
  for (const name of ["Count", "Sort", "Find", "Debug", "Macro Assembler", "Linker", "Keeper's Light"]) {
    await page.getByRole("button", { name: picker }).click();
    await page.getByRole("dialog").getByRole("button", { name: new RegExp(`^${name}`) }).click();
    await expect(page.getByRole("application", { name: `PC screen: ${name}` })).toBeVisible();
    await expect(page.getByRole("dialog")).toBeHidden();
  }
});

// The screen

test("the picture is as wide for its height as on a real screen", async ({ page }) => {
  for (const [width, height] of [[1440, 900], [1024, 768], [700, 900]]) {
    await page.setViewportSize({ width, height });
    await openPc(page);
    await expect.poll(() => page.locator("canvas").evaluate((canvas: HTMLCanvasElement) => [canvas.width, canvas.height])).toEqual([320, 200]);
    const box = (await page.locator("canvas").boundingBox())!;
    expect(Math.abs(box.width / box.height - 4 / 3)).toBeLessThan(0.01);
    await expect(page.getByRole("application")).toBeInViewport({ ratio: 1 });
    await expect(page.getByRole("button", { name: "Pause" })).toBeInViewport({ ratio: 1 });
  }
  // Text has other dots, and the same screen.
  await run(page, TYPEWRITER);
  await expect.poll(() => page.locator("canvas").evaluate((canvas: HTMLCanvasElement) => [canvas.width, canvas.height])).toEqual([720, 400]);
  const box = (await page.locator("canvas").boundingBox())!;
  expect(Math.abs(box.width / box.height - 4 / 3)).toBeLessThan(0.01);
});

test("nothing moves while the game runs, in any letters", async ({ page }) => {
  await openPc(page);
  for (const letters of LETTERS) {
    const size = await sizeWith(page, letters);
    expect(size[0]).toBeLessThanOrEqual(page.viewportSize()!.width);
    await page.waitForTimeout(500);
    expect(await sizeWith(page, letters)).toEqual(size);
  }
});

test("nothing in the corner of a PC's screen is cut off", async ({ page }) => {
  await openPc(page, "debug");
  // Its prompt is the first letter of the first row.
  await expect.poll(() => pcText(page)).toBe("-");
  const [frame, picture] = [(await page.getByRole("application").boundingBox())!, (await page.locator("canvas").boundingBox())!];
  const radius = await page.getByRole("application").evaluate((it) => parseFloat(getComputedStyle(it).borderTopLeftRadius));
  // A corner this round reaches this far into a square.
  const reach = radius * (1 - Math.SQRT1_2);
  for (const room of [picture.x - frame.x, picture.y - frame.y, frame.x + frame.width - picture.x - picture.width]) {
    expect(room).toBeGreaterThanOrEqual(reach);
  }
});

// Keys

test("Keeper's Light can be played with the keyboard", async ({ page }) => {
  await openPc(page);
  await gameBegins(page);
  await page.keyboard.press("Space");
  await expect.poll(() => isDemo(page)).toBe(0);
  const before = await angle(page);
  await page.keyboard.down("ArrowRight");
  await expect.poll(() => angle(page)).not.toBe(before);
  await page.keyboard.up("ArrowRight");
  await expect.poll(() => held(page)).toEqual([]);
});

test("a program gets the keys that a page would use, except the browser's own", async ({ page }) => {
  await run(page, TYPEWRITER);
  for (const key of ["Tab", "ArrowDown", "F3", "F10"]) {
    await page.keyboard.down(key);
    await expect.poll(() => held(page)).toHaveLength(1);
    await page.keyboard.up(key);
    await expect.poll(() => held(page)).toEqual([]);
  }
  await expect(page.getByRole("application")).toBeFocused();
  expect(await page.evaluate(() => scrollY)).toBe(0);
  // The way out for those without a mouse.
  await page.keyboard.press("Shift+Tab");
  await expect(page.getByRole("application")).not.toBeFocused();
});

test("leaving the screen lets go of its keys", async ({ page }) => {
  await openPc(page);
  await page.keyboard.down("ArrowLeft");
  await expect.poll(() => held(page)).toEqual(["left"]);
  await page.getByRole("button", { name: "Restart" }).focus();
  await expect.poll(() => held(page)).toEqual([]);
  await page.keyboard.up("ArrowLeft");
});

test("typing reaches a program that waits, and that shows as running", async ({ page }) => {
  await run(page, TYPEWRITER);
  await page.waitForTimeout(300);
  await expect(page.getByRole("button", { name: "Pause" })).toBeVisible();
  for (const key of ["Shift+H", "i", "Comma", "Space", "Shift+Digit8", "2"]) await page.keyboard.press(key, { delay: 30 });
  await expect.poll(() => pcText(page)).toBe("Hi, *2");
});

// Speeds

test("a program's speed can be chosen, and is remembered", async ({ page }) => {
  await openPc(page);
  const speed = page.getByLabel("Speed", { exact: true });
  await expect(speed).toHaveValue("20000000");
  await speed.selectOption({ label: "1981, IBM PC" });
  await expect.poll(() => page.evaluate(() => window.pc.cyclesPerSecond)).toBe(300_000);
  await page.reload();
  await page.getByRole("application", { name: /^PC screen/ }).waitFor();
  await expect(speed).toHaveValue("300000");
  expect(await page.evaluate(() => window.pc.cyclesPerSecond)).toBe(300_000);
  // That was only for this one.
  await run(page, TYPEWRITER);
  await expect(speed).toHaveValue("20000000");
});

test("can be paused and stepped, by instruction and by picture", async ({ page }) => {
  // INC AX, and back to it
  await run(page, com("LOOP.COM", 0x40, 0xeb, 0xfd));
  await page.getByRole("button", { name: "Pause" }).click();
  const ticks = () => page.evaluate(() => window.pc.ticks);
  const before = await ticks();
  await page.getByRole("button", { name: "Instruction" }).click();
  expect(await ticks()).toBe(before + 1);
  await page.getByRole("button", { name: "Frame" }).click();
  expect(await ticks()).toBeGreaterThan(before + 1000);
  // A PC here has nothing smaller than an instruction.
  await expect(page.getByRole("button", { name: "Cycle" })).toBeHidden();
  await page.getByRole("button", { name: "Resume" }).click();
  const later = await ticks();
  await expect.poll(ticks).toBeGreaterThan(later + 100_000);
});

test("the page's own keys work in the middle of a game, and the list has only those", async ({ page }) => {
  await openPc(page);
  await gameBegins(page);
  await page.keyboard.press("Control+Backslash");
  await expect(page.getByRole("button", { name: "Resume" })).toBeVisible();
  const ticks = await page.evaluate(() => window.pc.ticks);
  await page.keyboard.press("Control+Comma");
  await expect.poll(() => page.evaluate(() => window.pc.ticks)).toBeLessThan(ticks);
  await page.getByRole("button", { name: "Keys" }).click();
  const keys = page.getByRole("dialog", { name: "Debugger keys" });
  await expect(keys.getByRole("columnheader")).toHaveText(["What it does", "Anywhere", "In the code"]);
  await expect(keys).not.toContainText(/one cycle|what uses/i);
});

test("sound that was on goes on after a PC", async ({ page, browserName }) => {
  await open(page);
  await page.getByRole("button", { name: "Sound off" }).click();
  await page.getByRole("button", { name: picker }).click();
  await page.getByRole("button", { name: /Keeper's Light/ }).click();
  await page.getByRole("application", { name: /^PC screen/ }).waitFor();
  // It has none yet.
  await expect(page.getByRole("button", { name: /^Sound/ })).toBeHidden();
  const before = await page.evaluate(() => window.pc.ticks);
  await expect.poll(() => page.evaluate(() => window.pc.ticks)).toBeGreaterThan(before);
  await page.getByRole("button", { name: picker }).click();
  await page.getByRole("button", { name: /Turnip Patrol/ }).click();
  // Without a sound card it is still asked for, and the page says that there is none.
  await expect(page.getByRole("button", { name: isDeaf(browserName) ? "No sound" : "Sound on" })).toBeVisible();
});

// Someone's own files

test("a program among several files starts, and finds the others", async ({ page }) => {
  await open(page);
  await run(page, READER, file("level.dat", Buffer.from("Level one$")), file("a long name.txt", Buffer.from("x")));
  await expect.poll(() => pcText(page)).toBe("Level one");
  const files = page.getByRole("region", { name: "Files" });
  await expect(files.getByRole("listitem")).toHaveCount(2);
  await expect(files).toContainText("Left out: a long name.txt.");
});

test("a folder's program starts, and the page says which files it left out", async ({ page }) => {
  const folder = mkdtempSync(join(tmpdir(), "game-"));
  try {
    writeFileSync(join(folder, "READER.COM"), READER.buffer);
    writeFileSync(join(folder, "LEVEL.DAT"), "From a folder$");
    mkdirSync(join(folder, "maps"));
    writeFileSync(join(folder, "maps", "ONE.MAP"), "1");
    await open(page);
    await page.getByRole("button", { name: picker }).click();
    await page.getByLabel("Open its folder").setInputFiles(folder);
    await expect(page.getByRole("dialog")).toBeHidden();
    await expect.poll(() => pcText(page)).toBe("From a folder");
    await expect(page.getByRole("region", { name: "Files" })).toContainText("Left out: maps/ONE.MAP.");
  } finally {
    rmSync(folder, { recursive: true });
  }
});

test("with several programs, the page asks which starts", async ({ page }) => {
  await open(page);
  await choose(page, [TYPEWRITER, SAVER]);
  const question = page.getByRole("dialog", { name: "Which program starts?" });
  await expect(question.getByRole("button", { name: "SAVER.COM" })).toBeVisible();
  await question.getByRole("button", { name: "TYPE.COM" }).click();
  await expect(page.getByRole("application", { name: "PC screen: TYPE.COM" })).toBeFocused();
  await expect(page.getByRole("dialog")).toBeHidden();
  await page.keyboard.type("ok");
  await expect.poll(() => pcText(page)).toBe("ok");
});

test("dropped files run too", async ({ page }) => {
  await open(page);
  const data = await page.evaluateHandle(([program, level]) => {
    const data = new DataTransfer();
    data.items.add(new File([Uint8Array.from(program as number[])], "reader.com"));
    data.items.add(new File([level as string], "level.dat"));
    return data;
  }, [[...READER.buffer], "Dropped$"]);
  await page.dispatchEvent("body", "drop", { dataTransfer: data });
  await expect.poll(() => page.evaluate(() => window.pc?.text()?.[0].trimEnd())).toBe("Dropped");
  await expect(page.getByRole("application")).toBeFocused();
});

/** A file that begins as programs for Windows do, and those for a 32-bit PC. */
function newer(name: string, kind: string) {
  const bytes = Buffer.alloc(256);
  bytes.write("MZ");
  bytes[0x18] = bytes[0x3c] = 0x40;
  bytes.write(kind, 0x40);
  return file(name, bytes);
}

test("says what a program needs when it can't run here", async ({ page }) => {
  await open(page);
  const alert = page.getByRole("dialog").getByRole("alert");
  await choose(page, [newer("WORD.EXE", "PE")]);
  await expect(alert).toHaveText("WORD.EXE can't run here: this program needs Windows, and this is a PC with DOS.");
  await page.getByLabel("Open a DOS program").setInputFiles([newer("WAR2.EXE", "LE")]);
  await expect(alert).toContainText(/WAR2\.EXE can't run here: .*32-bit/);
  await page.getByLabel("Open a DOS program").setInputFiles([file("README.TXT", Buffer.from("hi"))]);
  await expect(alert).toContainText("There is no DOS program in README.TXT.");
  // What ran before goes on.
  const before = await cycles(page);
  await expect.poll(() => cycles(page)).toBeGreaterThan(before);
});

// The end

test("when a program ends, its screen stays and it can start again", async ({ page }) => {
  await openPc(page);
  await gameBegins(page);
  await page.keyboard.press("Escape");
  await expect(page.getByRole("alert").filter({ hasText: "Keeper's Light ended." })).toBeVisible();
  await expect(page.locator("canvas")).toBeVisible();
  await page.getByRole("button", { name: "Start again" }).click();
  await expect(page.getByRole("button", { name: "Start again" })).toBeHidden();
  await expect(page.getByRole("application")).toBeFocused();
  await expect.poll(() => isDemo(page)).toBe(1);
});

test("says what a program asked for that isn't here", async ({ page }) => {
  // INT 21 with a number that DOS never had
  await run(page, com("ASKS.COM", 0xb4, 0xf7, 0xcd, 0x21));
  const files = page.getByRole("region", { name: "Files" });
  await expect(files.getByRole("alert")).toContainText("ASKS.COM can't go on: ");
  await expect(files.getByRole("alert")).toContainText(/F7/i);
  await expect(files.getByRole("button", { name: "Start again" })).toBeVisible();
  // IN AL,DX from a sound card, and then for ever the same instruction
  await run(page, com("SOUNDS.COM", 0xba, 0x88, 0x03, 0xec, 0xeb, 0xfe));
  await expect(files).toContainText("It tried to use hardware that isn't here: AdLib sound card (port");
});

// Its files

test("a file that a program saves can be downloaded", async ({ page }) => {
  await run(page, SAVER);
  const saved = page.getByRole("listitem").filter({ hasText: "GAME.SAV" });
  await expect(saved).toContainText("New");
  await expect(saved).toContainText("2 bytes");
  const [download] = await Promise.all([page.waitForEvent("download"), page.getByRole("button", { name: "Download GAME.SAV" }).click()]);
  expect(download.suggestedFilename()).toBe("GAME.SAV");
  expect(readFileSync((await download.path())!, "utf8")).toBe("OK");
});

test("asks before a saved file is lost", async ({ page }) => {
  await run(page, SAVER);
  await expect(page.getByRole("listitem").filter({ hasText: "GAME.SAV" })).toBeVisible();
  const question = page.getByRole("dialog", { name: "Files you would lose" });
  const leave = async () => {
    await page.getByRole("button", { name: picker }).click();
    await page.getByRole("button", { name: /Turnip Patrol/ }).click();
  };
  await leave();
  await expect(question).toContainText("GAME.SAV");
  await question.getByRole("button", { name: "Go back" }).click();
  await expect(question).toBeHidden();
  expect(await page.evaluate(() => window.pc.files.length)).toBe(2);
  await page.keyboard.press("Escape");
  await leave();
  await question.getByRole("button", { name: "Start without keeping" }).click();
  await expect(page.getByRole("application", { name: /^C64 screen/ })).toBeFocused();
  await expect(page.getByRole("dialog")).toBeHidden();
});

test("an added file doesn't replace one that a program saved", async ({ page }) => {
  await run(page, SAVER);
  const files = page.getByRole("region", { name: "Files" });
  await expect(files.getByRole("listitem").filter({ hasText: "GAME.SAV" })).toContainText("New");
  await files.getByLabel("Add files").setInputFiles([file("game.sav", Buffer.from("older"))]);
  await expect(files.getByRole("status")).toContainText("Not added: GAME.SAV.");
  await Promise.all([page.waitForEvent("download"), files.getByRole("button", { name: "Download GAME.SAV" }).click()]);
  await files.getByLabel("Add files").setInputFiles([file("game.sav", Buffer.from("older"))]);
  await expect(files.getByRole("listitem").filter({ hasText: "GAME.SAV" })).toContainText("5 bytes");
  await expect(files.getByRole("status")).toBeHidden();
});

test("a link that someone stays instead of following leaves the address as it was", async ({ page }) => {
  await run(page, SAVER);
  await expect(page.getByRole("listitem").filter({ hasText: "GAME.SAV" })).toBeVisible();
  const before = page.url();
  await page.evaluate(() => void (location.hash = "#view=play&program=keepers-light"));
  const question = page.getByRole("dialog", { name: "Files you would lose" });
  await question.getByRole("button", { name: "Go back" }).click();
  await expect(question).toBeHidden();
  await expect.poll(() => page.url()).toBe(before);
  await expect(page.getByRole("application", { name: "PC screen: SAVER.COM" })).toBeVisible();
});

test("files can be added, and words given to a program", async ({ page }) => {
  await openPc(page, "count");
  const files = page.getByRole("region", { name: "Files" });
  await files.getByLabel("Add files").setInputFiles([file("poem.txt", Buffer.from("one two\r\nthree\r\n"))]);
  await expect(files.getByRole("listitem").filter({ hasText: "POEM.TXT" })).toBeVisible();
  await files.getByLabel("What to type after COUNT.EXE").fill("poem.txt");
  await files.getByRole("button", { name: "Run again" }).click();
  await expect.poll(() => pcText(page)).toMatch(/2\D+3\D+16/);
  await expect(files.getByRole("alert")).toContainText("Count ended.");
});
