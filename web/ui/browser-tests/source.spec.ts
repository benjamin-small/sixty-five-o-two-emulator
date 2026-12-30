// The source beside the code, and what uses what.
import { expect, test, type Page } from "@playwright/test";
import { open, prg } from "./helpers";

const press = (page: Page, name: string) => page.getByRole("button", { name, exact: true }).click();
const region = (page: Page, name: string) => page.getByRole("region", { name, exact: true });
const code = (page: Page) => region(page, "Code");
const source = (page: Page) => region(page, "Source");
const uses = (page: Page) => region(page, "Uses");
const tab = (page: Page, name: string) => page.getByRole("tab", { name, exact: true });
const chosen = (page: Page, name: "Code" | "Source") => region(page, name).locator('[aria-selected="true"]');
const now = (page: Page, name: "Code" | "Source") => region(page, name).locator("[aria-current]");
const marked = (page: Page, name: string) => region(page, name).locator(".marked");

const TAKE_TURNIP = 0x13da;

async function goTo(page: Page, where: string) {
  await code(page).getByLabel("Go to a line").fill(where);
  await page.keyboard.press("Enter");
}

async function pauseAt(page: Page, address: number) {
  await page.evaluate((address) => (window.c64.breakpoints = [address]), address);
  await expect(page.getByRole("button", { name: "Resume" })).toBeVisible({ timeout: 30_000 });
}

test.beforeEach(({ page }) => page.setViewportSize({ width: 1280, height: 800 }));

test("the source follows each step, and says where it is from", async ({ page }) => {
  await open(page, "inside");
  await pauseAt(page, TAKE_TURNIP);
  await expect(source(page).getByLabel("File")).toHaveValue(/\d/);
  await expect(source(page).getByLabel("File").locator("option:checked")).toHaveText("patch.s");
  await expect(now(page, "Source")).toContainText("lda #0");
  await expect(now(page, "Source")).toBeInViewport();
  await press(page, "Instruction");
  await expect(now(page, "Source")).toContainText("beq set_spot");
  await press(page, "Out");
  await expect(source(page).getByLabel("File").locator("option:checked")).toHaveText("raiders.s");
  await expect(now(page, "Source")).toContainText("lda #CLIMBING");
  await expect(now(page, "Source")).toBeInViewport();
});

test("choosing a line in either shows it in the other, and both have the breakpoints", async ({ page }) => {
  await open(page, "inside");
  await press(page, "Pause");
  await goTo(page, "pull");
  await expect(chosen(page, "Source")).toContainText("lda raider_time,x");
  // A label is about what is under it.
  await source(page).getByRole("option").filter({ hasText: "ldy raider_spot,x" }).click();
  await expect(chosen(page, "Code")).toContainText("LDY raider_spot,X");
  await source(page).getByRole("option").filter({ hasText: /pull:/ }).click();
  await expect(chosen(page, "Code")).toContainText("116E");
  await source(page).getByRole("listbox").focus();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("ArrowDown");
  await expect(chosen(page, "Source")).toContainText("cmp #PULL_TURNS");
  await expect(chosen(page, "Code")).toContainText("CMP #$28");
  await page.keyboard.press("b");
  await expect(source(page).getByRole("status")).toHaveText("Will pause at 1170 (in pull).");
  for (const name of ["Code", "Source"] as const) await expect(chosen(page, name)).toContainText("Breakpoint");
  await chosen(page, "Source").locator(".gutter").click();
  for (const name of ["Code", "Source"] as const) await expect(chosen(page, name)).not.toContainText("Breakpoint");
});

test("in Split, or with less room, the source has a tab that opens at the right line", async ({ page }) => {
  await open(page, "split");
  await press(page, "Pause");
  await goTo(page, "pull");
  await tab(page, "Source").click();
  await expect(chosen(page, "Source")).toContainText("lda raider_time,x");
  await expect(chosen(page, "Source")).toBeInViewport();
  await press(page, "Inside");
  await expect(code(page)).toBeVisible();
  await expect(source(page)).toBeVisible();
  await page.setViewportSize({ width: 1024, height: 768 });
  await expect(tab(page, "Source")).toBeVisible();
  await expect(code(page).or(source(page))).toHaveCount(1);
});

test("says where memory isn't what the source made any more", async ({ page }) => {
  await open(page, "inside");
  await press(page, "Pause");
  await goTo(page, "take_turnip");
  await expect(chosen(page, "Source")).toContainText("lda #0");
  await expect(chosen(page, "Source")).not.toContainText("now");
  await page.evaluate((address) => window.c64.poke(address + 1, 1), TAKE_TURNIP);
  await expect(chosen(page, "Source")).toContainText("now A9 01");
});

test("in a ROM the source stays where it was, and says so", async ({ page }) => {
  await open(page, "inside");
  await press(page, "Pause");
  await goTo(page, "pull");
  await expect(chosen(page, "Source")).toBeVisible();
  await goTo(page, "e544");
  await expect(source(page)).toContainText("No line made what is at E544.");
  await expect(source(page).getByLabel("File").locator("option:checked")).toHaveText("raiders.s");
});

test("a program of one's own has no source, and nothing asks for any", async ({ page }) => {
  await open(page, "inside");
  const asked: string[] = [];
  await page.getByRole("button", { name: /Choose what runs/ }).click();
  page.on("request", (request) => asked.push(request.url()));
  await page.getByLabel("Open a .prg file").setInputFiles(prg("mine.prg", 0x00, 0xc0, 0xee, 0x20, 0xd0, 0x4c, 0x00, 0xc0));
  await expect(source(page)).toBeHidden();
  await expect(code(page)).toBeVisible();
  await expect(tab(page, "Source")).toBeHidden();
  expect(asked).toEqual([]);
});

test("if the source can't be fetched, it says so and can try again", async ({ page }) => {
  await page.route(/turnip-patrol-.*\.js/, (route) => route.abort());
  await open(page, "inside");
  await expect(source(page)).toContainText("It couldn't be fetched.");
  await expect(code(page).getByRole("option").first()).toBeVisible();
  await expect(source(page).getByRole("button", { name: "Try again" })).toBeVisible();
});

test("X lists what uses a variable, with those that write to it marked, and offers to pause at the rest", async ({ page }) => {
  await open(page, "inside", "pellet-eater");
  await press(page, "Pause");
  await goTo(page, "lives");
  await page.keyboard.press("x");
  await expect(uses(page)).toContainText(/lives: \d+ uses/);
  const rows = uses(page).getByRole("listitem");
  await expect(rows.first().getByRole("button")).toBeFocused();
  const listed = await rows.count();
  expect(listed).toBe(await page.evaluate(() => window.c64.uses(0x0a, 0x0a).length));
  const changes = rows.filter({ hasText: "changes" }).first();
  await expect(changes.locator(".isWrite")).toHaveText("changes");
  await expect(changes).toContainText("DEC lives");
  // The arrow keys go through them, and choosing one goes to its line but keeps the list.
  await page.keyboard.press("ArrowDown");
  await expect(rows.nth(1).getByRole("button")).toBeFocused();
  await changes.getByRole("button").click();
  await expect(chosen(page, "Code")).toContainText("DEC lives");
  await expect(code(page).getByRole("listbox")).toBeFocused();
  await expect(rows).toHaveCount(listed);

  await expect(uses(page)).toContainText("Uses through a pointer aren't listed.");
  const pause = uses(page).getByRole("button", { name: "Pause when lives is written" });
  await pause.click();
  await expect(pause).toHaveAttribute("aria-pressed", "true");
  expect(await page.evaluate(() => window.c64.breakpoints.map(({ first, last, when }) => [first, last, when]))).toEqual([[0x0a, 0x0a, "written"]]);
});

test("each routine says what uses it, and that leads there", async ({ page }) => {
  await open(page, "inside");
  await press(page, "Pause");
  await goTo(page, "take_turnip");
  const name = code(page).locator(".name").filter({ hasText: "take_turnip" });
  await expect(name).toContainText("used by pull+8");
  await name.getByText("pull+8").click();
  await expect(chosen(page, "Code")).toContainText("JSR take_turnip");
  await goTo(page, "random");
  await code(page).locator(".name").filter({ hasText: "random" }).locator(".more").click();
  await expect(uses(page)).toContainText(/random: \d+ uses/);
});

test("a name is marked everywhere it shows, by choosing it, by keyboard, or by pointing", async ({ page, browserName }) => {
  await open(page, "inside");
  await press(page, "Pause");
  await goTo(page, "pull");
  await code(page).getByRole("listbox").focus();
  for (let i = 0; i < 3; i++) await page.keyboard.press("ArrowDown");
  await expect(chosen(page, "Code")).toContainText("LDY raider_spot,X");
  for (const name of ["Code", "Source", "Used here"]) await expect(marked(page, name).first(), name).toHaveText("raider_spot");
  await region(page, "Used here").getByRole("button", { name: "raider_spot" }).click();
  // It is two bytes.
  await expect(marked(page, "Bytes")).toHaveCount(2);
  await tab(page, "Variables").click();
  await region(page, "Variables").getByRole("searchbox").fill("raider_spot");
  await expect(marked(page, "Variables")).toHaveText("raider_spot");
  expect(await marked(page, "Code").first().evaluate((it) => getComputedStyle(it).outlineStyle)).toBe("solid");

  await source(page).getByText("take_turnip", { exact: true }).first().hover();
  await expect(marked(page, "Code").first()).toHaveText("take_turnip");
  await expect(code(page).locator(".line.over")).toContainText("JSR take_turnip");
  await page.mouse.move(5, 5);
  await expect(marked(page, "Code").first()).toHaveText("raider_spot");
});

test("Used here has what the routine names, with their values, and marks the byte that X points at", async ({ page }) => {
  await open(page, "inside");
  await pauseAt(page, 0x1174);
  await page.evaluate(() => {
    window.c64.poke(0x49, 4);
    window.c64.poke(0x4a, 6);
    window.c64.change({ cpu: { x: 1 } });
  });
  const here = region(page, "Used here");
  await expect(here).toContainText("In pull");
  await expect(here.locator(".name")).toHaveText(["raider_time", "raider_spot", "raider_state"]);
  const row = here.getByRole("listitem").filter({ hasText: "raider_spot" });
  await expect(row).toContainText("0049");
  await expect(row.locator(".values")).toHaveText(/04\s*06/);
  await expect(row.locator("mark")).toHaveText("06");
});

test("Escape goes back to where someone was, and then to the processor", async ({ page }) => {
  await open(page, "inside");
  await press(page, "Pause");
  await code(page).getByRole("listbox").focus();
  await page.evaluate(() => window.c64.jumpTo(0x1176));
  await press(page, "Instruction");
  await press(page, "Back");
  await code(page).locator(`[role=option][data-line="${0x1176}"]`).click();
  await expect(chosen(page, "Code")).toContainText("JSR take_turnip");
  await page.keyboard.press("Enter");
  await expect(chosen(page, "Code")).toContainText("13DA");
  await page.keyboard.press("Escape");
  await expect(chosen(page, "Code")).toContainText("JSR take_turnip");
  await page.keyboard.press("Escape");
  await expect(chosen(page, "Code")).toHaveCount(0);
  await expect(code(page).getByRole("button", { name: "Follow" })).toHaveAttribute("aria-pressed", "true");
  await expect(now(page, "Code")).toBeInViewport();
});

test("routines are under the files they are in, or the busiest first", async ({ page }) => {
  await open(page, "inside", "pellet-eater");
  const routines = region(page, "Routines");
  await expect(routines.getByRole("heading", { name: "rules.s" })).toBeAttached();
  await expect(routines.getByRole("list", { name: "rules.s" }).getByRole("button", { name: /^bank_pellets/ })).toBeAttached();
  const button = routines.getByRole("button", { name: "Busiest first" });
  await button.click();
  await expect(routines.getByRole("listitem").first()).toContainText(/^\s*[a-z_]+.*\d+%\s*$/);
  await button.click();
  await routines.getByRole("button", { name: /^bank_pellets/ }).click();
  await expect(chosen(page, "Code")).toContainText("LDX cheeks");
  await expect(chosen(page, "Source")).toContainText("ldx cheeks");
});

test("on an NES, a routine in another bank shows that bank and its source", async ({ page }) => {
  await open(page, "inside", "deep-roots");
  await press(page, "Pause");
  const other = region(page, "Routines").getByRole("button").filter({ hasText: /[1-6]:[89AB]/ }).last();
  const name = (await other.locator(".name").textContent())!;
  await other.click();
  await expect(code(page).locator(".name").filter({ hasText: name }).first()).toBeVisible();
  await expect(chosen(page, "Source")).toBeInViewport();
  await expect(region(page, "Used here").or(uses(page)).first()).toBeVisible();
});
