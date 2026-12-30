// Reading all of memory as code, and what goes with it.
import { expect, test, type Page } from "@playwright/test";
import { after, open, prg, variable, why } from "./helpers";

const press = (page: Page, name: string) => page.getByRole("button", { name, exact: true }).click();
const code = (page: Page) => page.getByRole("region", { name: "Code", exact: true });
const lines = (page: Page) => code(page).getByRole("option");
const line = (page: Page, address: number) => code(page).locator(`[role=option][data-line="${address}"]`);
const chosen = (page: Page) => code(page).locator('[aria-selected="true"]');
const follow = (page: Page) => code(page).getByRole("button", { name: "Follow" });
const variables = (page: Page) => page.getByRole("region", { name: "Variables" });
const paused = (page: Page) => expect(page.getByRole("button", { name: "Resume" })).toBeVisible({ timeout: 20_000 });
const cycles = (page: Page) => page.evaluate(() => window.c64.cpu.cycles);

async function goTo(page: Page, where: string) {
  await code(page).getByLabel("Go to a line").fill(where);
  await page.keyboard.press("Enter");
}

async function openTurnipPatrol(page: Page, view: "split" | "inside") {
  await page.goto(`./#view=${view}&program=turnip-patrol`);
  await page.getByRole("application").waitFor();
}

/** Let it run for a second or so of the C64's time. */
async function wait(page: Page) {
  const before = await cycles(page);
  await expect.poll(() => cycles(page), { timeout: 20_000 }).toBeGreaterThan(before + 1_000_000);
}

for (const view of ["split", "inside"] as const) {
  test(`${view}: scrolling away stays there while it runs, and pausing comes back`, async ({ page }) => {
    await open(page, view);
    await expect(follow(page)).toHaveAttribute("aria-pressed", "true");
    await code(page).getByRole("listbox").hover();
    await page.mouse.wheel(0, 2400);
    await expect(follow(page)).toHaveAttribute("aria-pressed", "false");
    // Away from the mouse, which also keeps it still.
    await page.mouse.move(5, 5);
    // Let the scrolling come to rest.
    await page.waitForTimeout(500);
    const first = await lines(page).first().getAttribute("data-line");
    await wait(page);
    expect(await lines(page).first().getAttribute("data-line")).toBe(first);
    await press(page, "Pause");
    await expect(follow(page)).toHaveAttribute("aria-pressed", "true");
    await expect(code(page).locator("[aria-current]")).toBeInViewport();
  });
}

test("a game's tables are bytes and characters, and its routines are code", async ({ page }) => {
  await openTurnipPatrol(page, "inside");
  await goTo(page, "spot_x");
  await expect(chosen(page)).toContainText("spot_x");
  await expect(chosen(page)).toContainText("04 18 2C 40 54 68 7C 90");
  await expect(after(chosen(page))).toContainText("think_if_demo");
  await expect(after(chosen(page))).toContainText("LDA demo");
  await goTo(page, "status_text");
  await expect(chosen(page)).toContainText("SCORE");
});

test("reaches both ends of memory, by scrolling and by keyboard", async ({ page }) => {
  await open(page, "split");
  await press(page, "Pause");
  const list = code(page).getByRole("listbox");
  await list.evaluate((list) => (list.scrollTop = list.scrollHeight));
  // The last row starts somewhere in the last eight bytes. Its text isn't enough
  // to know it by, as the same byte is in other rows too.
  const start = () => lines(page).last().getAttribute("data-line").then(Number);
  await expect.poll(start).toBeGreaterThan(0xfff7);
  const end = String(await start());
  const last = await page.evaluate(() => window.c64.peek(0xffff).toString(16).toUpperCase().padStart(2, "0"));
  await expect(lines(page).last()).toContainText(last);
  await expect(lines(page).last()).toBeInViewport({ ratio: 0.9 });
  await list.focus();
  await page.keyboard.press("Home");
  await expect(chosen(page)).toHaveAttribute("data-line", "0");
  await page.keyboard.press("End");
  await expect(chosen(page)).toHaveAttribute("data-line", end);
  await expect(chosen(page)).toBeInViewport({ ratio: 0.9 });
});

test("follows a jump by key and by mouse, and finds the way back", async ({ page }) => {
  await openTurnipPatrol(page, "split");
  await press(page, "Pause");
  const back = code(page).getByRole("button", { name: "Back to where you were" });
  const forward = code(page).getByRole("button", { name: "Forward again" });
  await expect(back).toBeDisabled();
  await goTo(page, "take_turnip");
  const start = await chosen(page).getAttribute("data-line");
  await code(page).getByRole("listbox").focus();
  await page.keyboard.press("ArrowDown");
  await expect(chosen(page)).toContainText("BEQ set_spot");
  await page.keyboard.press("Enter");
  await expect(code(page).getByRole("status")).toHaveText(/^Now at [0-9A-F]{4} \(set_spot\)\.$/);
  await expect(chosen(page)).toContainText("STA patch,Y");
  await expect(chosen(page).locator(".label")).toHaveText("set_spot");
  await back.click();
  await expect(chosen(page)).toContainText("BEQ set_spot");
  // One click chooses a line, and one on its address follows that.
  await chosen(page).locator(".names").click();
  await expect(chosen(page).locator(".label")).toHaveText("set_spot");
  await back.click();
  await back.click();
  await expect(follow(page)).toHaveAttribute("aria-pressed", "true");
  await expect(back).toBeDisabled();
  await forward.click();
  await expect(chosen(page)).toContainText("BEQ set_spot");
  expect(await line(page, Number(start)).count()).toBe(1);
  await goTo(page, "pizza");
  await expect(code(page).getByRole("alert")).toContainText("Type an address from 0 to FFFF");
});

test("someone's own program is data until it runs, then code", async ({ page }) => {
  await open(page, "inside");
  await page.getByRole("button", { name: /Choose what runs/ }).click();
  // JMP (C010), which goes to C020: INX / JMP C000
  const bytes = Array.from({ length: 0x24 }, () => 0);
  bytes.splice(0, 3, 0x6c, 0x10, 0xc0);
  bytes.splice(0x10, 2, 0x20, 0xc0);
  bytes.splice(0x20, 4, 0xe8, 0x4c, 0x00, 0xc0);
  await page.getByLabel("Open a .prg file").setInputFiles(prg("jump.prg", 0x00, 0xc0, ...bytes));
  await wait(page);
  await goTo(page, "C020");
  await expect(chosen(page)).toContainText("INX");
  await expect(after(chosen(page))).toContainText("JMP $C000");
  await goTo(page, "C010");
  await expect(chosen(page).locator(".bytes")).toHaveText(/20 C0/);
});

test("a breakpoint can be at any byte in a row of data", async ({ page }) => {
  await open(page, "inside");
  await page.getByRole("button", { name: /Choose what runs/ }).click();
  // Wait until C010 is not zero, then JMP (C012), which goes to C023: INX / JMP C023
  const bytes = Array.from({ length: 0x27 }, () => 0);
  bytes.splice(0, 8, 0xad, 0x10, 0xc0, 0xf0, 0xfb, 0x6c, 0x12, 0xc0);
  bytes.splice(0x12, 2, 0x23, 0xc0);
  bytes.splice(0x20, 7, 0x01, 0x02, 0x03, 0xe8, 0x4c, 0x23, 0xc0);
  await page.getByLabel("Open a .prg file").setInputFiles(prg("later.prg", 0x00, 0xc0, ...bytes));
  await wait(page);
  await goTo(page, "C023");
  await expect(chosen(page).locator(".address")).not.toHaveText("C023");
  await expect(chosen(page).locator("b")).toHaveText("E8");
  await code(page).getByRole("button", { name: "Pause here" }).click();
  expect(await page.evaluate(() => window.c64.breakpoints.map((it) => it.first))).toEqual([0xc023]);
  // The dot beside the row takes it away, and puts it back at the byte chosen.
  await expect(chosen(page).locator(".gutter")).toContainText("Breakpoint");
  await chosen(page).locator(".gutter").click();
  expect(await page.evaluate(() => window.c64.breakpoints.length)).toBe(0);
  await goTo(page, "C023");
  await code(page).getByRole("button", { name: "Run to here" }).click();
  await page.evaluate(() => window.c64.poke(0xc010, 1));
  await paused(page);
  await expect(code(page).locator("[aria-current]")).toContainText("INX");
  await expect(code(page).locator("[aria-current] .address")).toHaveText("C023");
});

test("with larger text, the last row can still be seen", async ({ page }) => {
  // Room for the whole page, so that only the list has to scroll
  await page.setViewportSize({ width: 1600, height: 1200 });
  await open(page, "split");
  await press(page, "Pause");
  await page.evaluate(() => (document.documentElement.style.fontSize = "20px"));
  await code(page).getByRole("listbox").focus();
  await page.keyboard.press("End");
  await expect(chosen(page)).toBeInViewport({ ratio: 0.9 });
  expect(Number(await chosen(page).getAttribute("data-line"))).toBeGreaterThan(0xfff7);
  const [row, list] = [await chosen(page).boundingBox(), await code(page).getByRole("listbox").boundingBox()];
  expect(row!.height).toBe(25);
  expect(row!.y + row!.height).toBeLessThanOrEqual(list!.y + list!.height + 1);
  // A line that was chosen stays in view when there is less room.
  await page.evaluate(() => (document.documentElement.style.fontSize = "16px"));
  await expect.poll(async () => (await chosen(page).boundingBox())?.height).toBe(20);
  await page.keyboard.press("End");
  await expect(chosen(page)).toBeInViewport({ ratio: 0.9 });
  await page.evaluate(() => (document.documentElement.style.fontSize = "22px"));
  await expect.poll(async () => (await chosen(page).boundingBox())?.height).toBe(27.5);
  await expect(chosen(page)).toBeInViewport({ ratio: 0.9 });
  // The first row can be reached, too.
  await page.keyboard.press("Home");
  await expect(chosen(page)).toBeInViewport({ ratio: 0.9 });
});

test("a view that is switched to shows the same place", async ({ page }) => {
  await openTurnipPatrol(page, "inside");
  await press(page, "Pause");
  await goTo(page, "draw_patch");
  await press(page, "Split");
  await expect(chosen(page)).toContainText("draw_patch");
  await expect(chosen(page)).toBeInViewport();
});

test("changing a variable by name changes the game", async ({ page }) => {
  await openTurnipPatrol(page, "inside");
  await page.getByRole("tab", { name: "Variables" }).click();
  await variables(page).getByRole("searchbox").fill("mole_x");
  await expect(variables(page).getByRole("listitem")).toHaveCount(1);
  await variables(page).getByRole("button", { name: /^mole_x, 000F, is/ }).click();
  await paused(page);
  await page.keyboard.type("1F");
  await page.keyboard.press("Enter");
  expect(await variable(page, "mole_x", "turnip-patrol")).toBe(0x1f);
  await expect(variables(page).getByRole("button", { name: "mole_x, 000F, is 1F. Change it" })).toBeFocused();
  // Its name shows it in memory, whatever tab was open.
  await page.getByRole("tab", { name: "Map" }).click();
  await variables(page).getByRole("button", { name: "mole_x", exact: true }).click();
  await expect(page.locator('[data-address="000F"]')).toHaveAttribute("aria-selected", "true");
});

test("a byte listed twice opens one box, where it was clicked", async ({ page }) => {
  await openTurnipPatrol(page, "inside");
  // The second byte of the score, on its own
  await page.getByRole("tab", { name: "Variables" }).click();
  const box = variables(page).getByRole("searchbox");
  await box.fill("000b");
  await page.keyboard.press("Enter");
  const own = variables(page).getByRole("listitem").first();
  await own.getByRole("button", { name: /^000B, 000B, is/ }).click();
  await expect(variables(page).getByRole("textbox", { name: "New value for 000B" })).toHaveCount(1);
  await page.keyboard.type("42");
  await page.keyboard.press("Enter");
  expect(await page.evaluate(() => window.c64.peek(0x0b))).toBe(0x42);
  await expect(own.getByRole("button", { name: "000B, 000B, is 42. Change it" })).toBeFocused();
});

test("pauses when a variable changes, with one click", async ({ page }) => {
  await openTurnipPatrol(page, "split");
  await page.getByRole("tab", { name: "Variables" }).click();
  await variables(page).getByRole("searchbox").fill("score");
  const button = variables(page).getByRole("button", { name: "Pause when score changes" });
  await button.click();
  await expect(button).toHaveAttribute("aria-pressed", "true");
  await paused(page);
  await expect(why(page)).toContainText(/changed from [0-9A-F]{2} to [0-9A-F]{2} by/);
  await button.click();
  expect(await page.evaluate(() => window.c64.breakpoints.length)).toBe(0);
});

test("without names, addresses can be added and removed", async ({ page }) => {
  await open(page, "inside");
  await page.getByRole("button", { name: /Choose what runs/ }).click();
  // INC D020 forever
  await page.getByLabel("Open a .prg file").setInputFiles(prg("border.prg", 0x00, 0xc0, 0xee, 0x20, 0xd0, 0x4c, 0x00, 0xc0));
  await page.getByRole("tab", { name: "Variables" }).click();
  await expect(variables(page)).toContainText("This program came without names.");
  const box = variables(page).getByRole("searchbox");
  await box.fill("d020");
  await page.keyboard.press("Enter");
  await expect(box).toHaveValue("");
  await expect(variables(page).getByRole("listitem")).toContainText("D020");
  await press(page, "Restart");
  await expect(variables(page).getByRole("listitem")).toContainText("D020");
  await variables(page).getByRole("button", { name: "Remove D020" }).click();
  await expect(variables(page)).toContainText("This program came without names.");
  await box.fill("pizza");
  await expect(variables(page)).toContainText("Nothing has that name.");
});

test("says who called this, and choosing that shows the call", async ({ page }) => {
  await openTurnipPatrol(page, "inside");
  const list = page.getByRole("region", { name: "Breakpoints", exact: true });
  await page.getByRole("tab", { name: "Breakpoints" }).click();
  await list.getByLabel("Name or address").fill("take_turnip");
  await list.getByRole("button", { name: "Add" }).click();
  await paused(page);
  await page.getByRole("tab", { name: "Calls" }).click();
  const calls = page.getByRole("list", { name: "Calls, latest first" }).getByRole("listitem");
  await expect(calls.first()).toHaveText(/take_turnip\s*now/);
  await expect(calls.nth(1)).toContainText(/pull\s*called take_turnip at/);
  await calls.nth(1).getByRole("button").click();
  await expect(chosen(page)).toContainText("JSR take_turnip");
  const ran = page.getByRole("list", { name: "Last instructions" }).getByRole("listitem");
  await expect(ran.last()).toContainText("JSR take_turnip");
  await ran.nth(-2).getByRole("button").click();
  await expect(after(chosen(page))).toContainText("JSR take_turnip");
  await page.getByRole("tab", { name: "Stack" }).click();
  await page.getByRole("region", { name: "Stack" }).getByRole("button", { name: /back to pull/ }).click();
  const back = Number(await chosen(page).getAttribute("data-line"));
  expect(await page.evaluate((back) => window.c64.peek(back - 3), back)).toBe(0x20);
});

test("says at which line the video chip interrupts next", async ({ page }) => {
  await openTurnipPatrol(page, "inside");
  await press(page, "Pause");
  await page.getByRole("tab", { name: "Chips" }).click();
  const chips = page.getByRole("region", { name: "Chips" });
  await expect(chips).toContainText(/Interrupts\s*At line \d+/);
  await expect(chips).toContainText(/Drawing\s*Line \d+ of 312/);
  await expect(chips).toContainText(/Border\s*Black/);
});
