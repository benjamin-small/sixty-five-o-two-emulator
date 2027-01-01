import { expect, test, type Page } from "@playwright/test";
import { cycles, open, variable, why } from "./helpers";

const press = (page: Page, name: string) => page.getByRole("button", { name, exact: true }).click();
const code = (page: Page) => page.getByRole("region", { name: "Code", exact: true });
const list = (page: Page) => page.getByRole("region", { name: "Breakpoints", exact: true });
const next = (page: Page) => page.evaluate(() => window.c64.nextInstruction());
const paused = (page: Page) => expect(page.getByRole("button", { name: "Resume" })).toBeVisible({ timeout: 20_000 });

/** Add a breakpoint with the form. */
async function add(page: Page, place: string, when?: string, condition?: string) {
  await page.getByRole("tab", { name: "Breakpoints" }).click();
  await list(page).getByLabel("Name or address").fill(place);
  if (when) await list(page).getByLabel("When to pause").selectOption(when);
  if (condition) await list(page).getByLabel("Only if").fill(condition);
  await list(page).getByRole("button", { name: "Add" }).click();
}

/** Pause at the start of a routine, by name. */
async function pauseIn(page: Page, routine: string) {
  await add(page, routine);
  await paused(page);
  await expect(why(page)).toContainText(`(${routine})`);
}

for (const view of ["split", "inside"] as const) {
  test(`${view}: clicking beside a line pauses there, and clicking again doesn't`, async ({ page }) => {
    await open(page, view, "pellet-eater");
    await pauseIn(page, "draw_column");
    await expect(code(page).locator("[aria-current]")).toContainText("draw_column");
    await expect(code(page).locator("[aria-current]")).toContainText("Breakpoint");
    await expect(list(page).getByRole("listitem")).toContainText("1 time");

    // Three lines further on, by keyboard, as the list may end before that. The first press chooses this one.
    await code(page).getByRole("listbox").focus();
    for (let press = 0; press < 4; press++) await page.keyboard.press("ArrowDown");
    const address = Number(await code(page).locator("[aria-selected=true]").getAttribute("data-line"));
    const line = code(page).locator(`[role=option][data-line="${address}"]`);
    await line.locator(".gutter").click();
    await expect(line).toContainText("Breakpoint");
    await press(page, "Resume");
    await paused(page);
    expect(await next(page)).toBe(address);
    await code(page).locator(`[role=option][data-line="${address}"] .gutter`).click();
    await expect(code(page).locator(`[role=option][data-line="${address}"]`)).not.toContainText("Breakpoint");
    await expect(list(page).getByRole("listitem")).toHaveCount(1);
  });
}

test("adding a breakpoint leaves the game running, and the list still while pointing", async ({ page }) => {
  await open(page, "split");
  await code(page).getByRole("listbox").hover();
  const third = code(page).getByRole("option").nth(3);
  const address = await third.getAttribute("data-line");
  const before = await cycles(page);
  await expect.poll(() => cycles(page), { timeout: 20_000 }).toBeGreaterThan(before + 1_000_000);
  expect(await third.getAttribute("data-line")).toBe(address);
  await third.locator(".address").click();
  await expect(third).toHaveAttribute("aria-selected", "true");
  await expect(page.getByRole("button", { name: "Pause", exact: true })).toBeVisible();
  // It stays there after the mouse has gone, until asked to follow.
  await page.mouse.move(5, 5);
  await expect(code(page).getByRole("button", { name: "Follow" })).toHaveAttribute("aria-pressed", "false");
  await expect(code(page).locator(`[role=option][data-line="${address}"]`)).toBeVisible();
  await press(page, "Follow");
  await expect(code(page).locator('[aria-selected="true"]')).toHaveCount(0);
});

test("lines can be chosen and marked with the keyboard, and it says so", async ({ page }) => {
  await open(page, "split", "pellet-eater");
  await pauseIn(page, "draw_column");
  await code(page).getByRole("listbox").focus();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("ArrowDown");
  const chosen = code(page).locator('[aria-selected="true"]');
  const address = Number(await chosen.getAttribute("data-line"));
  expect(address).toBeGreaterThan((await next(page))!);
  await page.keyboard.press("b");
  await expect(code(page).getByRole("status")).toHaveText(/^Will pause at [0-9A-F]{4} \(in draw_column\)\.$/);
  await expect(chosen).toContainText("Breakpoint");
  await expect(code(page).getByRole("button", { name: "Pause here" })).toHaveAttribute("aria-pressed", "true");
  await page.keyboard.press("b");
  await expect(code(page).getByRole("status")).toContainText("Will no longer pause");
  // Past both ends of what is in view, one line at a time.
  for (const [key, sign] of [["ArrowDown", 1], ["ArrowUp", -1]] as const) {
    let last = Number(await chosen.getAttribute("data-line"));
    for (let i = 0; i < 40; i++) {
      await page.keyboard.press(key);
      await expect(chosen).toHaveCount(1);
      const now = Number(await chosen.getAttribute("data-line"));
      expect(Math.sign(now - last), `${key} ${i} from ${last} to ${now}`).toBe(sign);
      expect(Math.abs(now - last)).toBeLessThanOrEqual(3);
      last = now;
    }
  }
  await page.keyboard.press("Escape");
  await expect(chosen).toHaveCount(0);
});

test("a condition with a variable's name", async ({ page }) => {
  await open(page, "split", "pellet-eater");
  await add(page, "lives", "When it changes", "lives < 2");
  await expect(list(page).getByRole("listitem")).toContainText("When it changes, if lives < 02");
  const lives = (count: number) => page.evaluate((count) => {
    // A routine that takes one away: DEC lives; then forever, JMP to itself.
    window.c64.poke(0x0a, count);
    [0xc6, 0x0a, 0x4c, 0x02, 0xc0].forEach((byte, index) => window.c64.poke(0xc000 + index, byte));
    window.c64.change({ cpu: { flags: { interrupt_disable: true } } });
    window.c64.jumpTo(0xc000);
  }, count);
  await lives(3);
  await expect.poll(() => variable(page, "lives", "pellet-eater")).toBe(2);
  await expect(page.getByRole("button", { name: "Pause", exact: true })).toBeVisible();
  await lives(2);
  await paused(page);
  await expect(why(page)).toHaveText("Paused: 000A (lives) changed from 02 to 01 by DEC $0A, at C000 (in RAM).");
});

test("mistakes are explained beside the box, and keep what was typed", async ({ page }) => {
  await open(page, "split", "pellet-eater");
  await add(page, "pizza");
  const place = list(page).getByLabel("Name or address");
  await expect(list(page).getByRole("alert")).toContainText("'pizza' is not a name or a hexadecimal address");
  await expect(place).toHaveValue("pizza");
  await expect(place).toBeFocused();
  await add(page, "lives", "When it changes", "banana");
  await expect(list(page).getByRole("alert")).toBeVisible();
  await expect(list(page).getByLabel("Only if")).toHaveValue("banana");
  await expect(list(page).getByLabel("Only if")).toBeFocused();
  await expect(list(page).getByRole("checkbox")).toHaveCount(0);
});

test("a breakpoint can be switched off, shown and removed", async ({ page }) => {
  await open(page, "split", "pellet-eater");
  await pauseIn(page, "draw_column");
  await list(page).getByRole("checkbox").uncheck();
  await press(page, "Resume");
  const before = await cycles(page);
  await expect.poll(() => cycles(page), { timeout: 20_000 }).toBeGreaterThan(before + 1_000_000);
  await list(page).getByRole("button", { name: "draw_column", exact: true }).click();
  await expect(code(page).locator('[aria-selected="true"]')).toContainText("draw_column");
  await expect(code(page).locator('[aria-selected="true"]')).toContainText("Breakpoint, off");
  await list(page).getByRole("button", { name: "Remove draw_column" }).click();
  await expect(list(page)).toContainText("Nothing will pause it");
  await expect(list(page).getByLabel("Name or address")).toBeFocused();
});

test("over, out and run to here", async ({ page }) => {
  await open(page, "split");
  // JSR C007; INX; JMP to the start. At C007: DEY; BNE to it; RTS.
  await press(page, "Pause");
  await page.evaluate(() => {
    [0x20, 0x07, 0xc0, 0xe8, 0x4c, 0x00, 0xc0, 0x88, 0xd0, 0xfd, 0x60].forEach((byte, index) =>
      window.c64.poke(0xc000 + index, byte));
    window.c64.change({ cpu: { flags: { interrupt_disable: true } } });
    window.c64.jumpTo(0xc000);
  });
  await expect(code(page).locator("[aria-current]")).toContainText("C000");
  await press(page, "Over");
  await expect(code(page).locator("[aria-current]")).toContainText("C003");
  await code(page).locator(`[role=option][data-line="${0xc007}"]`).click();
  await press(page, "Run to here");
  await expect(code(page).locator("[aria-current]")).toContainText("C007");
  await press(page, "Out");
  await expect(code(page).locator("[aria-current]")).toContainText("C003");

  // It never gets here, so it says what it is waiting for until stopped.
  await code(page).locator(`[role=option][data-line="${0xc003}"]`).click();
  await page.evaluate(() => [0x4c, 0x07, 0xc0].forEach((byte, index) => window.c64.poke(0xc007 + index, byte)));
  await press(page, "Run to here");
  await expect(why(page)).toHaveText("Running to C003 (in RAM).");
  await press(page, "Pause");
  await expect(why(page)).toHaveText("");
});

for (const view of ["split", "inside"] as const) {
  test(`${view}: Back shows how things were, in every panel and on the screen`, async ({ page }) => {
    await open(page, view, "pellet-eater");
    await pauseIn(page, "draw_column");
    const shown = async () => [
      // The code scrolls only when it has to, so other lines may be in view.
      ...(await page.locator('section:not([aria-label="Code"], [aria-label="Source"])').allInnerTexts()),
      ...(await page.locator('[aria-label="Code"] [aria-current], [aria-label="Source"] [aria-current]').allInnerTexts()),
      await page.evaluate(() => document.querySelector<HTMLCanvasElement>("[role=application] canvas, canvas")!.toDataURL()),
    ];
    for (let step = 0; step < 6; step++) await press(page, "Instruction");
    const before = await shown();
    const at = await cycles(page);
    for (let step = 0; step < 3; step++) await press(page, "Instruction");
    expect(await shown()).not.toEqual(before);
    for (let step = 0; step < 3; step++) await press(page, "Back");
    expect(await cycles(page)).toBe(at);
    // Except for the breakpoints, which keep their counts, all of it is back.
    expect(await shown()).toEqual(before);
    await press(page, "Resume");
    await paused(page);
    expect(await cycles(page)).toBeGreaterThan(at);
  });
}

test("Back says when there is nothing further back, and works again after a step", async ({ page }) => {
  await open(page, "split");
  await press(page, "Pause");
  const back = page.getByRole("button", { name: "Back", exact: true });
  await expect(back).toHaveAttribute("aria-disabled", "false");
  await page.evaluate(() => { window.c64.back(10_000_000); });
  await expect(back).toHaveAttribute("aria-disabled", "true");
  await expect(back).toHaveAttribute("data-does", /nothing further back/);
  const at = await cycles(page);
  await back.click({ force: true }); // Playwright waits for it to be available.
  await expect(page.getByRole("alert")).toContainText("nothing further back");
  expect(await cycles(page)).toBe(at);
  await press(page, "Instruction");
  await expect(back).toHaveAttribute("aria-disabled", "false");
});

test("breakpoints from the console are in the list, and tabs work by keyboard", async ({ page }) => {
  await open(page, "split");
  await page.evaluate(() => (window.c64.breakpoints = [{ address: 0x0400, last: 0x07e7, when: "read", condition: "x = 5", enabled: false }]));
  await page.getByRole("tab", { name: "Breakpoints" }).click();
  await expect(list(page).getByRole("listitem")).toContainText("0400-07E7");
  await expect(list(page).getByRole("listitem")).toContainText("When it is read, if x = 05");
  await page.keyboard.press("ArrowRight");
  await expect(page.getByRole("tab", { name: "Variables" })).toBeFocused();
  await expect(page.getByRole("region", { name: "Variables" })).toBeVisible();
  await expect(list(page)).toBeHidden();
  // A tab stays open in the other view, if that has it.
  await page.getByRole("tab", { name: "Map" }).click();
  await press(page, "Inside");
  await expect(page.getByRole("region", { name: "Memory map" })).toBeVisible();
});

test("Play keeps its plain steps", async ({ page }) => {
  await open(page);
  await expect(page.getByRole("button", { name: "Instruction" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Over", exact: true })).toBeHidden();
});

test("another program starts with no breakpoints or chosen line, and Restart keeps them", async ({ page }) => {
  await open(page, "split");
  await add(page, "9000");
  await list(page).getByRole("button", { name: "9000", exact: true }).click();
  await press(page, "Restart");
  await expect(list(page).getByRole("checkbox")).toHaveCount(1);
  await page.evaluate(() => (location.hash = "#view=split&program=pellet-eater"));
  await expect(page.getByRole("button", { name: /Now: ?Pellet Eater/ })).toBeVisible();
  await expect(list(page).getByRole("checkbox")).toHaveCount(0);
  await expect(code(page).getByRole("button", { name: "Follow" })).toHaveAttribute("aria-pressed", "true");
});
