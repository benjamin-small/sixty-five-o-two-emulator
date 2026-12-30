import { expect, type Page, test } from "@playwright/test";
import { cycles, open, playBegins, variable, VIEWS } from "./helpers";

const console = (page: Page) => page.getByRole("region", { name: "Console" });
/** What the terminal shows. */
const shown = (page: Page) => console(page).locator(".xterm-rows");

async function openConsole(page: Page) {
  await page.getByRole("button", { name: "Console" }).click();
  await expect(shown(page)).toContainText("Try:");
}

async function type(page: Page, line: string) {
  await page.keyboard.type(line);
  await page.keyboard.press("Enter");
}

test("is only downloaded when it is first opened", async ({ page }) => {
  const asked: string[] = [];
  const problems: string[] = [];
  page.on("request", (request) => asked.push(request.url()));
  page.on("console", (message) => message.type() === "error" && problems.push(message.text()));
  page.on("pageerror", (error) => problems.push(error.message));
  await open(page);
  await page.waitForTimeout(500);
  const before = asked.length;
  expect(asked.filter((url) => /bterm|xterm|terminal/.test(url))).toEqual([]);
  await openConsole(page);
  expect(asked.slice(before).some((url) => url.includes("bterm"))).toBe(true);
  expect(asked.every((url) => new URL(url).host === new URL(page.url()).host)).toBe(true);
  expect(problems).toEqual([]);
});

test("says so if it can't be downloaded, and can be tried again", async ({ page }) => {
  await open(page);
  await page.route(/bterm/, (route) => route.abort());
  await page.getByRole("button", { name: "Console" }).click();
  await expect(console(page).getByRole("alert")).toContainText("Check your connection");
  const before = await cycles(page);
  await expect.poll(() => cycles(page)).toBeGreaterThan(before);
  await page.unroute(/bterm/);
  await console(page).getByRole("button", { name: "Close" }).click();
  await openConsole(page);
  await expect(console(page).getByRole("alert")).toHaveCount(0);
});

test("changes the game as it runs", async ({ page }) => {
  await open(page, "play", "pellet-eater");
  await page.keyboard.press("Space");
  await playBegins(page, "pellet-eater");
  await openConsole(page);
  await type(page, "poke lives 9");
  await expect(shown(page)).toContainText("000A");
  expect(await variable(page, "lives", "pellet-eater")).toBe(9);
  const before = await cycles(page);
  await expect.poll(() => cycles(page)).toBeGreaterThan(before);
  await expect(page.getByRole("button", { name: "Pause", exact: true })).toBeVisible();
});

test("a breakpoint shows in the console, the code and the pause button", async ({ page }) => {
  await open(page, "split", "pellet-eater");
  await openConsole(page);
  await type(page, "break draw_column");
  await expect(shown(page)).toContainText("Paused at 143A (draw_column): LDA strip");
  await expect(page.getByRole("button", { name: "Resume" })).toBeVisible();
  await expect(page.getByRole("region", { name: "Code", exact: true })).toContainText("LDA strip");
  await type(page, "delete draw_column");
  await type(page, "continue");
  await expect(page.getByRole("button", { name: "Pause", exact: true })).toBeVisible();
});

test("watching a byte says what changed it", async ({ page }) => {
  await open(page);
  await openConsole(page);
  await type(page, "watch turns");
  await expect(shown(page)).toContainText(/Paused: 0002 \(turns\) changed from .. to .. by INC turns/);
});

test("results go through the console's own filters", async ({ page }) => {
  await open(page, "play", "pellet-eater");
  await openConsole(page);
  await type(page, "hot | head 5 | length");
  await expect(shown(page).locator("> div").filter({ hasText: /^\s*5\s*$/ })).toBeVisible();
  await type(page, "names bank | filter {|n| $n.kind == 'variable'} | get address");
  await expect(shown(page)).toContainText("000E");
});

test("every byte can be typed, whatever it looks like", async ({ page }) => {
  // The console sees 05 and 1e3 as ordinary numbers unless told otherwise.
  await open(page);
  await openConsole(page);
  const bytes = Array.from({ length: 256 }, (_, value) => value);
  for (let start = 0; start < 256; start += 32) {
    const words = bytes.slice(start, start + 32).map((value) => value.toString(16).padStart(2, "0"));
    await type(page, `poke ${(0xc000 + start).toString(16)} ${words.join(" ")}`);
  }
  await expect
    .poll(() => page.evaluate(() => [...window.c64.peekRange(0xc000, 256)]))
    .toEqual(bytes);
});

test("Tab finishes a name, and Escape leaves", async ({ page }) => {
  await open(page, "play", "pellet-eater");
  await openConsole(page);
  await page.keyboard.type("break bank");
  await page.keyboard.press("Tab");
  // The greeting has these words too, but not after a prompt.
  await expect(shown(page)).toContainText("❯ break bank_pellets");
  const before = await shown(page).innerText();
  await page.keyboard.press("Escape");
  await expect(console(page)).toBeHidden();
  await expect(page.getByRole("button", { name: "Console" })).toBeFocused();
  // It is all still there the next time.
  await page.keyboard.press("Enter");
  await expect(console(page)).toBeVisible();
  await page.waitForTimeout(300); // Time for it to refit its text, if it were to.
  expect(await shown(page).innerText()).toBe(before);
  await page.keyboard.press("Enter");
  await expect(shown(page)).toContainText("Will pause at 09C1 (bank_pellets)");
});

test("comes back after its own hide command", async ({ page }) => {
  await open(page, "play", "pellet-eater");
  await openConsole(page);
  await type(page, "mux hide");
  await expect(shown(page)).toBeHidden();
  await console(page).getByRole("button", { name: "Close" }).click();
  await page.getByRole("button", { name: "Console" }).click();
  await expect(shown(page)).toBeVisible();
  await type(page, "names lives");
  await expect(shown(page)).toContainText("000A");
});

test("typing in it doesn't reach the game", async ({ page }) => {
  await open(page);
  await openConsole(page);
  await page.keyboard.type("   ");
  await page.waitForTimeout(300);
  expect(await variable(page, "demo")).not.toBe(0);
});

test("opening, closing and changing view leave the C64 and the console alone", async ({ page }) => {
  await open(page, "play", "pellet-eater");
  await openConsole(page);
  await type(page, "names lives");
  let before = await cycles(page);
  for (const view of VIEWS) {
    await page.getByRole("button", { name: view, exact: false }).and(page.locator("[aria-pressed]")).click();
    await expect(shown(page)).toContainText("000A");
    const width = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
    expect(width, view).toBeLessThanOrEqual(0);
    const now = await cycles(page);
    expect(now).toBeGreaterThan(before);
    before = now;
  }
});

test("follows the page into the dark", async ({ page }) => {
  await open(page);
  await openConsole(page);
  const background = () =>
    console(page).locator(".xterm-scrollable-element")
      .evaluate((element) => getComputedStyle(element).backgroundColor);
  const light = await background();
  await page.emulateMedia({ colorScheme: "dark" });
  await expect.poll(background).not.toBe(light);
});
