// People's own names for addresses, and what they write about them.
import { readFileSync } from "node:fs";
import { expect, test, type Page } from "@playwright/test";
import { file, open, prg } from "./helpers";

const press = (page: Page, name: string) => page.getByRole("button", { name, exact: true }).click();
const region = (page: Page, name: string) => page.getByRole("region", { name, exact: true });
const tab = (page: Page, name: string) => page.getByRole("tab", { name, exact: true });
const code = (page: Page) => region(page, "Code");
const list = (page: Page) => code(page).getByRole("listbox");
const line = (page: Page, text: string | RegExp) => code(page).getByRole("option").filter({ hasText: text });
const dialog = (page: Page) => page.getByRole("dialog");

/** Calls 0813 for ever, which counts at 0020. */
const MINE = prg("mine.prg", 0x01, 0x08, 0x0b, 0x08, 0x0a, 0, 0x9e, 0x32, 0x30, 0x36, 0x31, 0, 0, 0,
  0x20, 0x13, 0x08, 0x4c, 0x0d, 0x08, 0xe6, 0x20, 0x60);

async function openMine(page: Page) {
  await open(page, "inside");
  await page.getByRole("button", { name: /Choose what runs/ }).click();
  await page.getByLabel("Open a .prg file").setInputFiles(MINE);
  await expect(dialog(page)).toBeHidden();
  await press(page, "Pause");
}

async function goTo(page: Page, where: string) {
  await code(page).getByLabel("Go to a line").fill(where);
  await page.keyboard.press("Enter");
  await expect(list(page)).toBeFocused();
}

async function nameLine(page: Page, where: string, name: string) {
  await goTo(page, where);
  await page.keyboard.press("n");
  await expect(dialog(page).getByLabel("Name")).toBeFocused();
  await page.keyboard.type(name);
  await page.keyboard.press("Enter");
}

test.beforeEach(({ page }) => page.setViewportSize({ width: 1440, height: 900 }));

test("a name in someone's own file shows everywhere, and is there again after the page closes", async ({ page }) => {
  await openMine(page);
  await nameLine(page, "0813", "draw_player");
  await expect(dialog(page)).toBeHidden();
  await expect(list(page)).toBeFocused();
  await expect(line(page, "JSR draw_player")).toHaveCount(1);
  await expect(code(page).locator(".called", { hasText: "draw_player" })).toBeVisible();
  await expect(region(page, "Routines").getByRole("button", { name: /draw_player/ })).toBeVisible();

  await page.reload();
  await openMine(page);
  await goTo(page, "draw_player");
  await expect(line(page, "JSR draw_player")).toHaveCount(1);
});

test("a comment shows beside its line and in the graph, and goes when it is emptied", async ({ page }) => {
  await openMine(page);
  await goTo(page, "0813");
  await page.keyboard.press(";");
  await expect(dialog(page).getByLabel("Comment")).toBeFocused();
  await page.keyboard.type("counts how often it was called, for ever and ever");
  await page.keyboard.press("Enter");
  await expect(line(page, "INC $20")).toContainText("; counts how often it was called");
  await tab(page, "Graph").click();
  const first = region(page, "Graph").getByRole("option").filter({ hasText: "INC $20" });
  await expect(first).toContainText("; counts how often it was call");
  await expect(first).toContainText("…");
  await first.click();
  await page.keyboard.press(";");
  await dialog(page).getByLabel("Comment").fill("");
  await press(page, "Save");
  await expect(first).not.toContainText(";");
});

test("the next one can be named straight after saving", async ({ page }) => {
  await openMine(page);
  await goTo(page, "0813");
  await page.keyboard.press("n");
  await dialog(page).getByLabel("Name").fill("draw_player");
  // In one go, as the browser only says later that the dialog closed.
  await list(page).evaluate((code) => {
    document.querySelector<HTMLFormElement>("dialog[open] form")!.requestSubmit();
    code.dispatchEvent(new KeyboardEvent("keydown", { key: "n", bubbles: true }));
  });
  await expect(line(page, "JSR draw_player")).toHaveCount(1);
  await expect(dialog(page).getByLabel("Name")).toHaveValue("draw_player");
  await expect(dialog(page)).toContainText("Name or comment for 0813");
});

test("a name that is taken says where, and keeps what someone typed", async ({ page }) => {
  await open(page, "inside");
  await press(page, "Pause");
  await nameLine(page, "dive", "move_raider");
  await expect(dialog(page).getByRole("alert")).toHaveText("'move_raider' is already the name of 10F3.");
  await expect(dialog(page).getByLabel("Name")).toHaveValue("move_raider");
  await expect(dialog(page).getByLabel("Name")).toBeFocused();
  await dialog(page).getByLabel("Name").fill("swoop");
  await page.keyboard.press("Enter");
  await expect(code(page).locator(".called", { hasText: "swoop" })).toBeVisible();

  // Without it, the program's own is back.
  await page.keyboard.press("n");
  await expect(dialog(page)).toContainText("The program calls it dive.");
  await dialog(page).getByLabel("Name").fill("");
  await page.keyboard.press("Enter");
  await expect(code(page).locator(".called", { hasText: "dive" })).toBeVisible();
});

test("all of them are in a list, to go to, change and remove", async ({ page }) => {
  await openMine(page);
  await nameLine(page, "0813", "draw_player");
  await region(page, "Bytes").getByLabel("Go to a byte").fill("0020");
  await page.keyboard.press("Enter");
  await region(page, "Bytes").getByRole("button", { name: "Name 0020, or write about it" }).click();
  await dialog(page).getByLabel("Name").fill("counter");
  await press(page, "Save");
  await expect(line(page, "INC counter")).toHaveCount(1);
  await tab(page, "Variables").click();
  await expect(region(page, "Variables").getByRole("button", { name: "counter", exact: true })).toBeVisible();

  await code(page).getByRole("button", { name: "Name or comment" }).click();
  await press(page, "All of yours (2)");
  await expect(dialog(page).getByRole("listitem")).toHaveCount(2);
  await press(page, "Edit counter");
  await dialog(page).getByLabel("Comment").fill("goes up");
  await press(page, "Save");
  await expect(dialog(page).getByRole("listitem").first()).toContainText(/counter\s*; goes up/);
  await press(page, "Remove counter");
  await expect(dialog(page).getByRole("listitem")).toHaveCount(1);
  await expect(dialog(page).getByRole("button", { name: "Undo" })).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(dialog(page).getByRole("listitem")).toHaveCount(2);
  await press(page, "Go to draw_player");
  await expect(dialog(page)).toBeHidden();
  await expect(code(page).locator('[aria-selected="true"]')).toContainText("INC counter");
  await expect(list(page)).toBeFocused();
});

test("undoing leaves what another tab did in the meantime", async ({ page, context }) => {
  await openMine(page);
  await nameLine(page, "0813", "draw_player");
  await code(page).getByRole("button", { name: "Name or comment" }).click();
  await press(page, "All of yours (1)");
  await press(page, "Remove draw_player");
  const other = await context.newPage();
  await openMine(other);
  await nameLine(other, "0810", "again");
  await other.close();
  await expect(dialog(page).getByRole("listitem")).toContainText(["again"]);
  await press(page, "Undo");
  await expect(dialog(page).getByRole("listitem")).toContainText(["again", "draw_player"]);
});

test("a file of them can be saved and opened, and one with a mistake changes nothing", async ({ page }) => {
  await openMine(page);
  await nameLine(page, "0813", "draw_player");
  await page.keyboard.press("n");
  await press(page, "All of yours (1)");
  const saving = page.waitForEvent("download");
  await press(page, "Save to a file");
  const saved = await saving;
  // WebKit on Linux puts a line where the space is.
  expect(saved.suggestedFilename()).toMatch(/^mine[ _]names\.txt$/);
  const text = readFileSync(await saved.path(), "utf8");
  expect(text).toBe("; Names and comments for mine.prg\n0813 draw_player code\n");

  const input = dialog(page).getByLabel("Open a file");
  await input.setInputFiles(file("wrong.txt", Buffer.from("0020 counter\n0021 my name\n")));
  await expect(dialog(page).getByRole("alert")).toHaveText(/^Nothing was added\. Line 2: 'name' should be/);
  await expect(dialog(page).getByRole("listitem")).toHaveCount(1);
  await input.setInputFiles(file("right.txt", Buffer.from("0020 counter 1 ; goes up\n0813 count_up\n")));
  await expect(dialog(page).getByRole("status")).toHaveText("Opened right.txt, with 2 names and 1 comment.");
  await press(page, "Close");
  await expect(line(page, "JSR count_up")).toHaveCount(1);
  await expect(line(page, "INC counter")).toHaveCount(1);
});

test("the keys work on a name in a list, and another tab has what this one names", async ({ page, context }) => {
  await open(page, "inside");
  await press(page, "Pause");
  const other = await context.newPage();
  await other.setViewportSize({ width: 1440, height: 900 });
  await open(other, "inside");
  await press(other, "Pause");

  await page.bringToFront();
  await tab(page, "Variables").click();
  await region(page, "Variables").getByLabel("Find a variable").fill("raider_spot");
  await region(page, "Variables").getByRole("button", { name: "raider_spot", exact: true }).focus();
  await page.keyboard.press("n");
  await expect(dialog(page)).toContainText("The program calls it raider_spot.");
  await page.keyboard.type("nest");
  await page.keyboard.press("Enter");
  await region(page, "Variables").getByLabel("Find a variable").fill("nest");
  await expect(region(page, "Variables").getByRole("button", { name: "nest", exact: true })).toBeVisible();
  await other.bringToFront();
  await tab(other, "Variables").click();
  await region(other, "Variables").getByLabel("Find a variable").fill("nest");
  await expect(region(other, "Variables").getByRole("button", { name: "nest", exact: true })).toBeVisible();
});

test("the source says what someone calls and wrote about its lines", async ({ page }) => {
  await open(page, "inside");
  await press(page, "Pause");
  await nameLine(page, "move_raider", "sneak");
  await page.keyboard.press(";");
  await page.keyboard.type("once for each raider");
  await page.keyboard.press("Enter");
  await expect(region(page, "Source").getByText("called sneak: once for each raider")).toBeVisible();
});
