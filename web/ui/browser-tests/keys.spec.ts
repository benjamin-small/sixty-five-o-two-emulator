import { expect, test, type Page } from "@playwright/test";
import { cycles, open, openBasic, text, VIEWS } from "./helpers";

const code = (page: Page) => page.getByRole("region", { name: "Code", exact: true });
const list = (page: Page) => code(page).getByRole("listbox");
const next = (page: Page) => page.evaluate(() => window.c64.nextInstruction());
const depth = (page: Page) => page.evaluate(() => window.c64.calls.length);
const paused = (page: Page) => expect(page.getByRole("button", { name: "Resume" })).toBeVisible({ timeout: 20_000 });
const running = (page: Page) => expect(page.getByRole("button", { name: "Pause", exact: true })).toBeVisible();

/** Pause at the start of a routine, by name. */
async function pauseIn(page: Page, routine: string) {
  const breakpoints = page.getByRole("region", { name: "Breakpoints", exact: true });
  await page.getByRole("tab", { name: "Breakpoints" }).click();
  await breakpoints.getByLabel("Name or address").fill(routine);
  await breakpoints.getByRole("button", { name: "Add" }).click();
  await paused(page);
}

for (const view of VIEWS) {
  test(`${view}: Ctrl and a key pauses, steps and resumes from the middle of a game`, async ({ page }) => {
    await open(page, view);
    await expect(page.getByRole("application")).toBeFocused();
    await page.keyboard.press("Control+Backslash");
    await paused(page);
    // It can pause partway through an instruction, so finish that one first.
    await page.keyboard.press("Control+Semicolon");
    const before = await cycles(page);
    await page.keyboard.press("Control+Semicolon");
    const step = (await cycles(page)) - before;
    expect(step).toBeGreaterThan(1);
    expect(step).toBeLessThan(60); // The video chip can hold the processor up.
    await page.keyboard.press("Control+Comma");
    expect(await cycles(page)).toBe(before);
    await expect(page.getByRole("application")).toBeFocused();
    await page.keyboard.press("Control+Backslash");
    await running(page);
  });

  test(`${view}: the controls are above the screen, and both are in view`, async ({ page }) => {
    await open(page, view);
    const controls = page.getByRole("region", { name: "Speed and stepping" });
    const screen = page.getByRole("application");
    const [above, below] = [(await controls.boundingBox())!, (await screen.boundingBox())!];
    expect(above.y + above.height).toBeLessThanOrEqual(below.y);
    await expect(controls).toBeInViewport({ ratio: 1 });
    await expect(screen).toBeInViewport({ ratio: 1 });
  });
}

for (const [width, height] of [[1280, 600], [1280, 720], [800, 640]]) {
  test(`play: the console leaves the whole screen in view at ${width} by ${height}`, async ({ page }) => {
    await page.setViewportSize({ width, height });
    await open(page);
    await page.getByRole("button", { name: "Console" }).click();
    const console = page.getByRole("region", { name: "Console" });
    await expect(console).toBeVisible();
    const [screen, drawer] = [(await page.getByRole("application").boundingBox())!, (await console.boundingBox())!];
    expect(screen.y).toBeGreaterThanOrEqual(0);
    expect(screen.y + screen.height).toBeLessThanOrEqual(drawer.y);
    expect(screen.width).toBeGreaterThan(150);
  });
}

test("Ctrl and a key steps over a routine and out of one", async ({ page }) => {
  await open(page, "split", "pellet-eater");
  await pauseIn(page, "draw_column");
  const deep = await depth(page);
  await page.keyboard.press("Control+Shift+Semicolon");
  await expect.poll(() => depth(page)).toBe(deep - 1);
  // On to the next call, then over it.
  await list(page).focus();
  const isCall = () => page.evaluate(() => window.c64.peek(window.c64.nextInstruction()!) === 0x20);
  for (let i = 0; i < 200 && !(await isCall()); i++) await page.keyboard.press("Control+Semicolon");
  expect(await isCall()).toBe(true);
  const [from, level] = [(await next(page))!, await depth(page)];
  await page.evaluate(() => { window.c64.breakpoints = []; });
  await page.keyboard.press("Control+Quote");
  await expect.poll(() => next(page)).toBe(from + 3);
  expect(await depth(page)).toBe(level);
});

test("letters work in the code, and only there", async ({ page }) => {
  await open(page, "inside", "pellet-eater");
  await list(page).focus();
  await page.keyboard.press("c");
  await paused(page);
  const before = await cycles(page);
  await page.keyboard.press("t");
  expect(await cycles(page)).toBe(before + 1);
  await page.keyboard.press("s");
  const after = await cycles(page);
  expect(after).toBeGreaterThan(before + 1);
  await page.keyboard.press("s");
  await page.keyboard.press("Shift+S");
  expect(await cycles(page)).toBe(after);

  // Go to a line by name, then on with the keys: pause there, and run to it.
  await page.keyboard.press("g");
  await expect(code(page).getByLabel("Go to a line")).toBeFocused();
  await page.keyboard.type("draw_column");
  await page.keyboard.press("Enter");
  await expect(list(page)).toBeFocused();
  const chosen = code(page).locator('[aria-selected="true"]');
  await expect(chosen).toContainText("draw_column");
  const address = Number(await chosen.getAttribute("data-line"));
  await page.keyboard.press("b");
  await expect(chosen).toContainText("Breakpoint");
  await page.keyboard.press("b");
  await expect(chosen).not.toContainText("Breakpoint");
  await page.keyboard.press("u");
  await expect.poll(() => next(page), { timeout: 20_000 }).toBe(address);
  await paused(page);
  const deep = await depth(page);
  await page.keyboard.press("Shift+O");
  await expect.poll(() => depth(page)).toBe(deep - 1);

  // Elsewhere they are only letters.
  const now = await cycles(page);
  await page.getByRole("button", { name: "Resume" }).focus();
  await page.keyboard.press("s");
  await page.keyboard.press("c");
  expect(await cycles(page)).toBe(now);
});

test("typing at BASIC is left alone", async ({ page }) => {
  await openBasic(page, "split");
  await page.getByRole("application").focus();
  await page.keyboard.type("PRINT 2;3");
  await page.keyboard.press("Enter");
  await expect.poll(() => text(page)).toMatch(/PRINT 2;3\n 2  3/);
  await running(page);
});

test("the keys work from the console, and not behind a dialog", async ({ page }) => {
  await open(page, "split");
  await page.getByRole("button", { name: "Console" }).click();
  await expect(page.locator(".xterm-rows")).toContainText("Try:");
  await page.keyboard.press("Control+Backslash");
  await paused(page);
  await page.keyboard.press("Control+Backslash");
  await running(page);

  await page.getByRole("button", { name: "Keys", exact: true }).click();
  const keys = page.getByRole("dialog", { name: "Debugger keys" });
  await expect(keys.getByRole("row", { name: /Pause or resume/ })).toContainText("Ctrl+\\");
  await page.keyboard.press("Control+Backslash");
  await page.keyboard.press("Escape");
  await expect(keys).toBeHidden();
  await running(page);
});

test("the buttons say which key does the same", async ({ page }) => {
  await open(page, "split");
  await expect(page.getByRole("button", { name: "Over", exact: true })).toHaveAttribute("data-does", /Ctrl\+'$/);
  await expect(page.getByRole("button", { name: "Out", exact: true })).toHaveAttribute("aria-keyshortcuts", "Control+Shift+;");
  await expect(page.getByRole("button", { name: "Cycle", exact: true })).toHaveAttribute("data-does", /T in the code$/);
});
