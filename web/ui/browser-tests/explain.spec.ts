import { expect, type Page, test } from "@playwright/test";
import { open, openBasic, VIEWS } from "./helpers";

const press = (page: Page, name: string) => page.getByRole("button", { name, exact: true }).click();
const pane = (page: Page, name: string) => page.getByRole("region", { name, exact: true });
const flag = (page: Page, name: string) => pane(page, "Registers").getByRole("button", { name, exact: true });
/** What shows while pointing, and what someone keeps open. */
const passing = (page: Page) => page.locator("[data-explanation][role=group]");
const kept = (page: Page) => page.locator("[data-explanation][role=dialog]");
const code = (page: Page) => pane(page, "Code").getByRole("listbox");

async function paused(page: Page, view: (typeof VIEWS)[number] = "inside") {
  await open(page, view);
  await press(page, "Pause");
}

test("resting on a flag explains it, reading stays possible, and Escape ends it", async ({ page }) => {
  await paused(page);
  await flag(page, "Zero").hover();
  await expect(passing(page)).toContainText("Answers one question about the last result: was it zero?");
  await expect(passing(page)).toContainText(/Z is [01], so B(EQ|NE) would jump/);
  const card = (await passing(page).boundingBox())!;
  const about = (await flag(page, "Zero").boundingBox())!;
  const apart = card.x >= about.x + about.width || card.x + card.width <= about.x || card.y >= about.y + about.height || card.y + card.height <= about.y;
  expect(apart).toBe(true);
  // Into the card, and it stays.
  await page.mouse.move(card.x + card.width / 2, card.y + card.height / 2, { steps: 4 });
  await page.waitForTimeout(500);
  await expect(passing(page)).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(passing(page)).toHaveCount(0);
});

test("a card goes away with the pointer, and passing over things shows none", async ({ page }) => {
  await paused(page);
  await flag(page, "Zero").hover();
  await expect(passing(page)).toBeVisible();
  await page.mouse.move(5, 5);
  await expect(passing(page)).toHaveCount(0);
  for (const name of ["Zero", "Carry", "Negative"]) await flag(page, name).hover();
  await page.mouse.move(5, 5);
  await page.waitForTimeout(700);
  await expect(passing(page)).toHaveCount(0);
});

test("nothing shows for what comes to a pointer that stands still, until it moves or the wheel turns", async ({ page }) => {
  await paused(page);
  const goTo = async (name: string) => {
    const box = pane(page, "Code").locator("input").first();
    await box.fill(name);
    await box.press("Enter");
    await expect(code(page)).toContainText(name);
  };
  await goTo("pull");
  // Somewhere that has an instruction before and after
  const word = (await code(page).locator("[aria-selected=true] [data-explain=instruction]").boundingBox())!;
  await page.mouse.move(word.x + 4, word.y + word.height / 2);
  await expect(passing(page)).toBeVisible();
  await page.keyboard.press("Escape");
  await goTo("find_cell");
  await page.waitForTimeout(900);
  await expect(passing(page)).toHaveCount(0);

  await page.mouse.move(word.x + 7, word.y + word.height / 2);
  await expect(passing(page)).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(passing(page)).toHaveCount(0);
  // Not every line it stops at is an instruction.
  await expect.poll(async () => {
    await page.mouse.wheel(0, 20);
    await page.waitForTimeout(800);
    return passing(page).count();
  }).toBe(1);
});

test("everything in the code and the registers explains itself", async ({ page }) => {
  await paused(page);
  const line = code(page).locator("[aria-current]");
  await line.locator("[data-explain=instruction]").hover();
  await expect(passing(page)).toContainText(/, next|, running now/);
  await expect(passing(page)).toContainText(/\d bytes?\. \d cycles/);
  for (const [name, says] of [["A", "accumulator"], ["X", "count"], ["PC", "program"]]) {
    // The last card may be over it.
    await page.mouse.move(5, 5);
    await expect(passing(page)).toHaveCount(0);
    await pane(page, "Registers").locator(`[data-explain="register/${name.toLowerCase()}"] dt`).hover();
    await expect(passing(page).getByRole("heading").first()).toContainText(name);
    await expect(passing(page)).toContainText(new RegExp(says, "i"));
    await expect(passing(page)).toContainText("Right now");
  }
});

test("while a game runs at full speed, a flag has no value to read", async ({ page }) => {
  await open(page, "inside");
  await flag(page, "Zero").hover();
  await expect(passing(page)).toContainText("Answers one question");
  await expect(passing(page)).not.toContainText("Right now");
});

test("an entry kept open follows the machine, leads to others and back, and gives focus back", async ({ page }) => {
  await openBasic(page, "inside");
  await press(page, "Pause");
  // LDX #0, LDX #1, and around again
  await page.evaluate(() => {
    window.c64.writeRam(0xc000, new Uint8Array([0xa2, 0, 0xa2, 1, 0x4c, 0, 0xc0]));
    window.c64.jumpTo(0xc000);
  });
  await press(page, "Instruction");
  await flag(page, "Zero").focus();
  await page.keyboard.press("?");
  await expect(kept(page)).toBeFocused();
  await expect(kept(page)).toContainText("It reads backwards at first");
  const place = await kept(page).boundingBox();
  await expect(kept(page)).toContainText("Z is 1, so BEQ would jump");
  await press(page, "Instruction");
  await expect(kept(page)).toContainText("Z is 0, so BNE would jump");
  expect(await kept(page).boundingBox()).toEqual(place);

  await kept(page).getByRole("button", { name: "BEQ" }).click();
  await expect(kept(page).getByRole("heading").first()).toContainText("branch if equal");
  await expect(kept(page)).toContainText("2 bytes. 2 cycles, 3 if it jumps");
  await kept(page).getByRole("button", { name: "LDA" }).click();
  await expect(kept(page).getByRole("row", { name: "LDA $1234,X" })).toContainText("4 cycles, or 5 into the next page");
  await kept(page).getByRole("button", { name: "Back", exact: true }).click();
  await kept(page).getByRole("button", { name: "Back", exact: true }).click();
  await expect(kept(page).getByRole("heading").first()).toContainText("the zero flag");
  await page.keyboard.press("Escape");
  await expect(kept(page)).toHaveCount(0);
  await expect(flag(page, "Zero")).toBeFocused();
  // It asked for no other by getting that back.
  await page.waitForTimeout(800);
  await expect(page.locator("[data-explanation]")).toHaveCount(0);
});

test("? is about the card that shows, until someone goes on by keyboard", async ({ page }) => {
  await paused(page);
  await code(page).focus();
  await flag(page, "Zero").hover();
  await expect(page.locator("[data-explanation]")).toContainText("Z");
  await page.keyboard.press("?");
  await expect(kept(page).getByRole("heading").first()).toContainText("the zero flag");
  await page.keyboard.press("Escape");
  await expect(code(page)).toBeFocused();

  await flag(page, "Carry").hover();
  await expect(page.locator("[data-explanation]")).toHaveCount(1);
  await page.keyboard.press("ArrowDown");
  await expect(page.locator("[data-explanation]")).toHaveCount(0);
  await page.keyboard.press("?");
  const chosen = code(page).locator("[aria-selected=true] [data-explain=instruction]");
  await expect(kept(page).getByRole("heading").first()).toContainText((await chosen.innerText()).replace("*", "").trim());
});

test("? explains the chosen line of code, and goes to a box that has the keyboard", async ({ page }) => {
  await paused(page);
  await code(page).focus();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("?");
  const chosen = code(page).locator("[aria-selected=true] [data-explain=instruction]");
  await expect(kept(page).getByRole("heading").first()).toContainText((await chosen.innerText()).replace("*", "").trim());
  await page.keyboard.press("Escape");
  await expect(code(page)).toBeFocused();

  const box = pane(page, "Code").locator("input").first();
  await box.focus();
  await box.pressSequentially("?");
  await expect(box).toHaveValue("?");
  await expect(kept(page)).toHaveCount(0);
});

test("going to a flag by keyboard explains it to a screen reader too", async ({ page, browserName }) => {
  test.skip(browserName === "webkit", "Safari goes to buttons with Option and Tab");
  await paused(page);
  await flag(page, "Negative").focus();
  await page.keyboard.press("Tab");
  await expect(passing(page)).toBeVisible();
  await expect(flag(page, "Overflow")).toHaveAccessibleDescription(/./);
});

test("someone can turn it off, and ? still works", async ({ page }) => {
  await paused(page);
  await press(page, "Keys");
  await page.getByLabel(/Explain what I point at/).uncheck();
  await page.reload();
  await page.getByRole("application").waitFor();
  await flag(page, "Zero").hover();
  await page.waitForTimeout(800);
  await expect(passing(page)).toHaveCount(0);
  await flag(page, "Zero").focus();
  await page.keyboard.press("?");
  await expect(kept(page)).toBeVisible();
});

test("a card gets out of the way while something is dragged, and a pane that moved still explains itself", async ({ page }) => {
  await paused(page);
  await flag(page, "Zero").focus();
  await page.keyboard.press("?");
  await expect(kept(page)).toBeVisible();
  const drag = async (name: string) => {
    const from = (await pane(page, name).getByRole("heading", { name, exact: true }).boundingBox())!;
    const to = (await code(page).boundingBox())!;
    await page.mouse.move(from.x + 10, from.y + from.height / 2);
    await page.mouse.down();
    await page.mouse.move(to.x + 12, to.y + to.height / 2, { steps: 8 });
  };
  await drag("Source");
  await expect(kept(page)).toBeHidden();
  await page.keyboard.press("Escape");
  await page.mouse.up();
  await expect(kept(page)).toBeVisible();
  await kept(page).getByRole("button", { name: "Close" }).click();
  await drag("Registers");
  await page.mouse.up();
  await expect(page.getByRole("button", { name: "Put panes back" })).toBeVisible();
  await flag(page, "Carry").hover();
  await expect(passing(page)).toContainText("the carry flag");
});

test("cards stay in the window with text twice as large, and in high contrast", async ({ page }) => {
  await page.emulateMedia({ forcedColors: "active" });
  await paused(page);
  await page.addStyleTag({ content: "html { font-size: 200% !important }" });
  const { width, height } = page.viewportSize()!;
  for (const name of ["Zero", "Negative"]) {
    await flag(page, name).scrollIntoViewIfNeeded();
    await flag(page, name).hover();
    await expect(passing(page)).toBeVisible();
    const card = (await passing(page).boundingBox())!;
    expect(card.x >= 0 && card.y >= 0 && card.x + card.width <= width + 1 && card.y + card.height <= height + 1).toBe(true);
    await page.keyboard.press("Escape");
  }
});

test("if the entries can't be fetched, asking for one says so", async ({ page }) => {
  await page.route(/\/(flags|registers|ideas|modes|instructions|undocumented|computers)-[^/]*\.js/, (route) => route.abort());
  await paused(page);
  await flag(page, "Zero").hover();
  await page.waitForTimeout(700);
  await expect(passing(page)).toHaveCount(0);
  await flag(page, "Zero").focus();
  await page.keyboard.press("?");
  await expect(page.getByRole("alert")).toContainText("The explanations didn't arrive.");
  await expect(kept(page)).toHaveCount(0);
});

test("the console says the same", async ({ page }) => {
  await paused(page);
  await press(page, "Console");
  const terminal = page.getByRole("region", { name: "Console" });
  await terminal.locator("textarea").pressSequentially("explain z\n");
  await expect(terminal).toContainText("Answers one question about the last result");
  await expect(terminal).toContainText("Right now: Z is");
});
