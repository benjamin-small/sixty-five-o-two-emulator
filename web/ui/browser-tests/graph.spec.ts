// A routine as blocks, with lines for where the processor can go.
import { expect, test, type Page } from "@playwright/test";
import { open } from "./helpers";

const press = (page: Page, name: string) => page.getByRole("button", { name, exact: true }).click();
const region = (page: Page, name: string) => page.getByRole("region", { name, exact: true });
const graph = (page: Page) => region(page, "Graph");
const code = (page: Page) => region(page, "Code");
const tab = (page: Page, name: string) => page.getByRole("tab", { name, exact: true });
const blocks = (page: Page) => graph(page).getByRole("group", { name: /^Block / });
const waysOut = (page: Page) => graph(page).getByRole("option", { name: /^Leaves for / });
const chosen = (page: Page) => graph(page).locator('[aria-selected="true"]');
const now = (page: Page) => graph(page).locator("[aria-current]");
const title = (page: Page) => graph(page).getByRole("listbox");

const MOVE_RAIDER = 0x10f3;

async function goTo(page: Page, where: string) {
  await graph(page).getByLabel("Go to a routine").fill(where);
  await page.keyboard.press("Enter");
}

async function openGraph(page: Page, where: string) {
  await open(page, "inside");
  await press(page, "Pause");
  await tab(page, "Graph").click();
  await goTo(page, where);
  await expect(title(page)).toHaveAccessibleName(new RegExp(`^${where} as blocks`));
}

async function pauseAt(page: Page, address: number) {
  await page.evaluate((address) => (window.c64.breakpoints = [address]), address);
  await expect(page.getByRole("button", { name: "Resume" })).toBeVisible({ timeout: 30_000 });
}

test.beforeEach(({ page }) => page.setViewportSize({ width: 1440, height: 900 }));

test("a choice of what to do shows its branches, and the routines it goes on to", async ({ page }) => {
  await openGraph(page, "move_raider");
  const branches = graph(page).getByRole("group").getByRole("option").filter({ hasText: /\b(BNE|BEQ|BCC)\b/ });
  await expect(branches).toHaveCount(5);
  await expect(waysOut(page)).toHaveText(["dive", "pull", "climb"]);
  // Each says in words where it goes.
  await expect(blocks(page).first()).toHaveAccessibleName(/^Block 1 of \d+, move_raider; yes: \S+, no: \S+$/);
  await expect(graph(page).getByText("yes", { exact: true })).toHaveCount(5);
  await expect(graph(page).getByText("no", { exact: true })).toHaveCount(5);
});

test("nothing is over anything else, and all of it can be seen", async ({ page }) => {
  await openGraph(page, "move_raider");
  const boxes = await graph(page).locator(".box").evaluateAll((all) => all.map((it) => it.getBoundingClientRect()).map(({ left, right, top, bottom }) => ({ left, right, top, bottom })));
  for (const [index, one] of boxes.entries()) {
    for (const other of boxes.slice(index + 1)) {
      expect(one.right <= other.left || other.right <= one.left || one.bottom <= other.top || other.bottom <= one.top).toBe(true);
    }
  }
  // Nor is anything over the drawing.
  const covered = await graph(page).locator(".box").evaluateAll((all) => all.filter((it) => {
    it.scrollIntoView({ block: "center", inline: "center" });
    const { left, top, width, height } = it.getBoundingClientRect();
    return it !== document.elementFromPoint(left + width / 2, top + height / 2)?.closest(".box");
  }).length);
  expect(covered).toBe(0);
  // No text is cut off.
  const cut = await graph(page).locator(".box .text, .box .title span").evaluateAll((all) => all.filter((it) => it.getBoundingClientRect().right > it.closest(".box")!.getBoundingClientRect().right).length);
  expect(cut).toBe(0);
});

test("a line chosen in the graph is chosen in the code, and Space goes from one to the other", async ({ page }) => {
  await openGraph(page, "move_raider");
  await graph(page).getByRole("option").filter({ hasText: "CMP #$0A" }).click();
  await expect(chosen(page)).toHaveText(/CMP #\$0A/);
  await expect(region(page, "Source").locator('[aria-selected="true"]')).toContainText("cmp #POP_TURNS");
  await page.keyboard.press("Space");
  const line = code(page).locator('[aria-selected="true"]');
  await expect(line).toContainText("CMP #$0A");
  await expect(line).toBeInViewport();
  await expect(code(page).getByRole("listbox")).toBeFocused();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Space");
  await expect(title(page)).toBeFocused();
  await expect(chosen(page)).toContainText("BCC");
});

test("breakpoints and the line that runs next are the same as in the code", async ({ page }) => {
  await open(page, "inside");
  await tab(page, "Graph").click();
  await pauseAt(page, MOVE_RAIDER);
  await expect(title(page)).toHaveAccessibleName(/^move_raider as blocks/);
  await expect(now(page)).toContainText("LDY raider_state,X");
  await expect(now(page)).toContainText("Breakpoint");
  await expect(now(page)).toBeInViewport();
  await press(page, "Instruction");
  await expect(now(page)).toContainText("BNE");
  // Set one here and take it away in the code.
  await now(page).locator(".gutter").click();
  await expect(chosen(page)).toContainText("Breakpoint");
  await page.keyboard.press("Space");
  const line = code(page).locator('[aria-selected="true"]');
  await expect(line).toContainText("Breakpoint");
  await page.keyboard.press("b");
  await expect(line).not.toContainText("Breakpoint");
  await page.keyboard.press("Space");
  await expect(chosen(page)).not.toContainText("Breakpoint");
});

test("a way out leads to the other routine, and Escape comes back", async ({ page }) => {
  await openGraph(page, "move_raider");
  await waysOut(page).filter({ hasText: "pull" }).click();
  await expect(title(page)).toHaveAccessibleName(/^pull as blocks/);
  await title(page).focus();
  await page.keyboard.press("Escape");
  await expect(title(page)).toHaveAccessibleName(/^move_raider as blocks/);
  // A name in a line leads there as well.
  await goTo(page, "turn");
  const call = graph(page).getByRole("option").filter({ hasText: "JSR" }).nth(1);
  const name = (await call.locator("[data-name]").textContent())!;
  await call.click();
  await chosen(page).locator(".names").click();
  await expect(title(page)).toHaveAccessibleName(new RegExp(`^${name} as blocks`));
});

test("it all works by keyboard", async ({ page }) => {
  await openGraph(page, "move_raider");
  await title(page).focus();
  await expect(chosen(page)).toContainText("LDY raider_state,X");
  // To the end of the block, then on to the one after it, and back
  await page.keyboard.press("ArrowDown");
  await expect(chosen(page)).toContainText("BNE");
  await page.keyboard.press("ArrowDown");
  await expect(chosen(page)).toContainText("LDA #$FF");
  await page.keyboard.press("ArrowRight");
  await expect(chosen(page)).toContainText("INC raider_time,X");
  await page.keyboard.press("ArrowUp");
  await expect(chosen(page)).toContainText("BNE");
  // Tab reaches every block and way out, and then leaves.
  await page.keyboard.press("Home");
  const all = (await blocks(page).count()) + (await waysOut(page).count());
  const seen = new Set<string>();
  for (let index = 0; index < all; index++) {
    await expect(title(page)).toBeFocused();
    const id = (await title(page).getAttribute("aria-activedescendant"))!;
    await expect(page.locator(`[id="${id}"]`)).toHaveAttribute("aria-selected", "true");
    await expect(page.locator(`[id="${id}"]`)).toBeInViewport();
    seen.add(id);
    await page.keyboard.press("Tab");
  }
  expect(seen.size).toBe(all);
  await expect(title(page)).not.toBeFocused();
  await page.keyboard.press("Shift+Tab");
  await expect(title(page)).toBeFocused();
  // Enter follows a way out.
  await page.keyboard.press("Home");
  for (let index = 0; index < all && !/^Leaves/.test((await chosen(page).getAttribute("aria-label")) ?? ""); index++) await page.keyboard.press("Tab");
  const where = await chosen(page).textContent();
  await page.keyboard.press("Enter");
  await expect(title(page)).toHaveAccessibleName(new RegExp(`^${where!.trim()} as blocks`));
  await expect(title(page)).toBeFocused();
});

test("it can be made larger, moved by its background, and made to fit again", async ({ page }) => {
  await openGraph(page, "move_raider");
  const first = blocks(page).first();
  const wide = async () => (await first.boundingBox())!.width;
  const fits = await wide();
  for (let index = 0; index < 4; index++) await press(page, "Larger");
  expect(await wide()).toBeGreaterThan(fits * 1.2);
  const place = () => title(page).evaluate((it) => [it.scrollLeft, it.scrollTop]);
  const box = (await title(page).boundingBox())!;
  const before = await place();
  await page.mouse.move(box.x + 12, box.y + box.height - 20);
  await page.mouse.down();
  await page.mouse.move(box.x + 12, box.y + box.height - 120, { steps: 4 });
  await page.mouse.up();
  const after = await place();
  expect(after[1]).toBeGreaterThan(before[1] + 50);
  await press(page, "Fit");
  await expect.poll(wide).toBeCloseTo(fits, 0);
});

test("while the program runs it stays at one routine, and data says why it has none", async ({ page }) => {
  await open(page, "inside");
  await tab(page, "Graph").click();
  const was = await title(page).getAttribute("aria-label");
  await page.waitForTimeout(500);
  expect(await title(page).getAttribute("aria-label")).toBe(was);
  await press(page, "Pause");
  // Data shows in the code. The graph says why it has none.
  await goTo(page, "raider_state");
  await expect(code(page).locator('[aria-selected="true"]')).toBeInViewport();
  await expect(code(page).getByRole("listbox")).toBeFocused();
  await tab(page, "Graph").click();
  await expect(graph(page)).toContainText("probably data");
  await press(page, "Follow");
  await expect(now(page)).toBeInViewport();
});

test("Split has the graph too", async ({ page }) => {
  await open(page, "split");
  await press(page, "Pause");
  await tab(page, "Graph").click();
  await goTo(page, "move_raider");
  await expect(waysOut(page)).toHaveText(["dive", "pull", "climb"]);
});
