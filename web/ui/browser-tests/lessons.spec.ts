import { expect, type Page, test } from "@playwright/test";
import { THINGS, type Thing } from "../src/lib/things";
import { open } from "./helpers";
import { controls, dragSpeed, expectMarked, lesson, mark, openStep } from "./lessons";

const done = (page: Page) => lesson(page).getByText("Done", { exact: true });
const next = (page: Page) => lesson(page).getByRole("button", { name: "Next", exact: true });

async function start(page: Page) {
  await page.getByRole("button", { name: "Learn", exact: true }).click();
  await page.getByRole("button", { name: "Start Stop a running game" }).click();
  await expect(lesson(page).getByText("Step 1 of 7")).toBeVisible();
}

test("the page doesn't offer a lesson by itself, and one button leads to them", async ({ page }) => {
  await open(page);
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await expect(lesson(page)).toHaveCount(0);
  for (const view of ["Play", "Split", "Inside"]) {
    await page.getByRole("button", { name: view, exact: true }).click();
    await page.getByRole("button", { name: "Learn", exact: true }).click();
    const list = page.getByRole("dialog", { name: "Learn" });
    await expect(list.getByRole("listitem")).toHaveCount(1);
    await expect(list).toContainText("With Turnip Patrol, about 5 minutes");
    await page.keyboard.press("Escape");
  }
});

test("someone takes the first lesson with a mouse", async ({ page }) => {
  await open(page);
  await start(page);
  await expect(page.getByRole("button", { name: "Split", exact: true })).toHaveAttribute("aria-pressed", "true");

  // Slow it down
  await expectMarked(page, '[data-explain="debugger/speed"]');
  await expect(done(page)).toHaveCount(0);
  await dragSpeed(page, 65);
  await expect(done(page)).toBeVisible();
  await expect(mark(page)).toHaveCount(0);
  // It stays there until they go on.
  await expect(lesson(page).getByText("Step 1 of 7")).toBeVisible();
  await next(page).click();

  // Stop it
  await expectMarked(page, '[data-explain="debugger/run"]');
  await controls(page).getByRole("button", { name: "Pause", exact: true }).click();
  await expect(done(page)).toBeVisible();
  await next(page).click();

  // Stop it somewhere
  await expectMarked(page, '[data-panels~="code"]');
  await lesson(page).getByRole("button", { name: "read_controls" }).click();
  const code = page.getByRole("region", { name: "Code", exact: true });
  await expect(code.getByText("LDA #$FF").first()).toBeInViewport();
  await page.getByRole("button", { name: "Pause here", exact: true }).last().click();
  await controls(page).getByRole("button", { name: "Resume", exact: true }).click();
  await expect(done(page)).toBeVisible({ timeout: 15_000 });
  await next(page).click();

  // Run one instruction
  await controls(page).getByRole("button", { name: "Instruction", exact: true }).click();
  await expect(done(page)).toBeVisible();
  await next(page).click();

  // Smaller still
  for (let cycle = 1; cycle <= 4; cycle++) {
    await expect(done(page)).toHaveCount(0);
    await controls(page).getByRole("button", { name: "Cycle", exact: true }).click();
  }
  await expect(done(page)).toBeVisible();
  await expect(page.getByTestId("cycle")).toContainText("wrote FF to DC00");
  await next(page).click();

  // Go back
  await controls(page).getByRole("button", { name: "Back", exact: true }).click();
  await expect(done(page)).toBeVisible();
  await next(page).click();

  // Let it go
  await lesson(page).getByRole("button", { name: "read_controls" }).click();
  await page.getByRole("button", { name: "Pause here", exact: true }).last().click();
  await dragSpeed(page, 110);
  await controls(page).getByRole("button", { name: "Resume", exact: true }).click();
  await expect(done(page)).toBeVisible();
  await expect(lesson(page).getByRole("link", { name: "find a bug in this game" })).toHaveAttribute("href", /\/blob\/main\/docs\/debugging\.md$/);
  await lesson(page).getByRole("button", { name: "Finish" }).click();
  await expect(lesson(page)).toHaveCount(0);

  // The list knows, also after a while, and can forget.
  await page.reload();
  await page.getByRole("application").waitFor();
  const list = page.getByRole("dialog", { name: "Learn" });
  await page.getByRole("button", { name: "Learn", exact: true }).click();
  await expect(list).toContainText("You finished this one");
  await list.getByRole("button", { name: "Forget what I finished" }).click();
  await expect(list).not.toContainText("You finished this one");
});

/** Press Tab until something has the keyboard. */
async function tabTo(page: Page, what: () => Promise<boolean>, key = "Tab") {
  for (let tries = 0; tries < 120; tries++) {
    if (await what()) return;
    await page.keyboard.press(key);
  }
  throw new Error("Tab never got there");
}

test("someone takes the first lesson with only a keyboard", async ({ page, browserName }) => {
  // Safari leaves buttons out unless someone turns that on, and Option is how to reach them all the same.
  const key = browserName === "webkit" ? "Alt+Tab" : "Tab";
  const press = async (where: "controls" | "lesson" | "page", name: string, back = false) => {
    await tabTo(page, () => page.evaluate(([where, name]) => {
      const at = document.activeElement as HTMLElement | null;
      const box = where === "controls" ? '[aria-label="Speed and stepping"]' : where === "lesson" ? '[aria-label^="Lesson:"]' : "body";
      return Boolean(at?.closest(box)) && (at!.getAttribute("aria-label") ?? at!.innerText).trim() === name && !(where === "page" && at!.closest('[aria-label^="Lesson:"]'));
    }, [where, name]), back ? `Shift+${key}` : key);
    await page.keyboard.press("Enter");
  };
  const go = async () => {
    await expect(done(page)).toBeVisible({ timeout: 15_000 });
    await press("lesson", "Next");
  };
  const title = (name: string) => expect(lesson(page).getByRole("heading", { name })).toBeFocused();

  await open(page);
  // That is above the game, which has the keyboard at first.
  await press("page", "Learn", true);
  await press("page", "Start Stop a running game");
  await expect(lesson(page)).toBeVisible();
  await tabTo(page, () => controls(page).getByRole("slider").evaluate((it) => it === document.activeElement), key);
  // By the slider and not by "Done", which comes a little later, and too slow isn't done either.
  for (let at = 100; at > 72; at--) await page.keyboard.press("ArrowLeft");
  await expect(controls(page).getByRole("slider")).toHaveValue("72");
  await go();
  // What to read next is where the keyboard is.
  await title("Stop it");
  await press("controls", "Pause", true);
  await go();
  await title("Stop it somewhere");
  await press("lesson", "read_controls");
  await press("page", "Pause here");
  await press("controls", "Resume", true);
  await go();
  await title("Run one instruction");
  await press("controls", "Instruction", true);
  await go();
  await press("controls", "Cycle", true);
  for (let more = 0; more < 3; more++) await page.keyboard.press("Enter");
  await go();
  await press("controls", "Back", true);
  await go();
  await press("lesson", "read_controls");
  await press("page", "Pause here");
  await tabTo(page, () => controls(page).getByRole("slider").evaluate((it) => it === document.activeElement), `Shift+${key}`);
  await page.keyboard.press("End");
  await press("controls", "Resume", true);
  await expect(done(page)).toBeVisible();
  await press("lesson", "Finish");
  await expect(lesson(page)).toHaveCount(0);
});

test("a step that is done says so, and leaves the keyboard with the game", async ({ page }) => {
  await openStep(page, 2);
  await page.getByRole("application").click();
  await page.keyboard.press("Control+\\");
  await expect(done(page)).toBeVisible();
  await expect(page.getByRole("application")).toBeFocused();
  await expect(page.getByRole("status").filter({ hasText: "Step 2 is done." })).toHaveCount(1);
});

test("every thing that a lesson can point to is there, in the words that the page uses", async ({ page }) => {
  await page.setViewportSize({ width: 1600, height: 1000 });
  const find = async (things: [string, Thing][]) => {
    for (const [name, { at, words, panel }] of things) {
      const tab = page.locator(`[data-tab="${panel}"]`);
      if (await tab.count()) await tab.first().click();
      // What the last cycle did shows once it is paused.
      if (name === "next") await controls(page).getByRole("button", { name: "Pause", exact: true }).click();
      await expect(page.locator(at), name).toHaveCount(1);
      await expect(page.locator(at), name).toBeVisible();
      // The picture has no name to read, and only a screen reader hears one.
      if (name === "screen") continue;
      const text = (await page.locator(at).innerText()).toLowerCase();
      expect(words.some((word) => text.includes(word.toLowerCase())), `${name}: ${text.slice(0, 80)}`).toBe(true);
    }
  };
  const all = Object.entries<Thing>(THINGS);
  await openStep(page, 1, "inside");
  await find(all.filter(([name]) => name !== "cartridge"));
  await expect(page.locator(THINGS.run.at)).toHaveText("Resume");
  await open(page, "inside", "deep-roots");
  await find(all.filter(([name]) => name === "cartridge"));
});

for (const [width, height] of [[1024, 700], [1280, 720], [1920, 1080]]) {
  test(`at ${width} by ${height}, all of a step and what it is about are in view`, async ({ page }) => {
    await page.setViewportSize({ width, height });
    for (const step of [1, 2, 3, 4, 5, 6, 7]) {
      await openStep(page, step);
      await expect(next(page).or(lesson(page).getByRole("button", { name: "Hint" })).first()).toBeInViewport({ ratio: 1 });
      await expect(mark(page)).toBeInViewport({ ratio: 0.95 });
    }
    // Its first line is in view too, whatever room there is.
    await openStep(page, 3);
    await lesson(page).getByRole("button", { name: "read_controls" }).click();
    await expect(page.getByRole("region", { name: "Code", exact: true }).getByText("LDA #$FF").first()).toBeInViewport();
  });
}

test("a word in the text shows where that is, from behind a tab and from another view", async ({ page }) => {
  await openStep(page, 4);
  await page.getByRole("button", { name: "Play", exact: true }).click();
  await lesson(page).getByRole("button", { name: "Registers" }).click();
  await expect(page.getByRole("button", { name: "Split", exact: true })).toHaveAttribute("aria-pressed", "true");
  await expectMarked(page, '[data-panels~="registers"]');
  await openStep(page, 3);
  await page.getByRole("tab", { name: "Graph", exact: true }).click();
  await lesson(page).getByRole("button", { name: "Code", exact: true }).click();
  await expect(page.getByRole("tab", { name: "Code", exact: true })).toHaveAttribute("aria-selected", "true");
  // Clicks go through the frame.
  await page.getByRole("tab", { name: "Graph", exact: true }).click();
  await expect(page.getByRole("tab", { name: "Graph", exact: true })).toHaveAttribute("aria-selected", "true");
});

test("hints come one at a time, and then the lesson does it", async ({ page }) => {
  await openStep(page, 3);
  const text = lesson(page);
  await expect(text).not.toContainText("breakpoint");
  await text.getByRole("button", { name: "Hint", exact: true }).click();
  await expect(text).toContainText("That is called a breakpoint.");
  await expect(text).not.toContainText("If the game runs on");
  await text.getByRole("button", { name: "Another hint" }).click();
  await expect(text).toContainText("If the game runs on");
  await text.getByRole("button", { name: "Show me" }).click();
  await expect(done(page)).toBeVisible({ timeout: 15_000 });
  await expect(text).toContainText("There it is.");
});

test("reloading, the way back, and another program", async ({ page }) => {
  await openStep(page, 3);
  await next(page).click();
  await expect(lesson(page)).toContainText("You skipped the step before this one");
  await expect(page).toHaveURL(/lesson=stop-a-game&step=4$/);
  await page.reload();
  await expect(lesson(page).getByText("Step 4 of 7")).toBeVisible();
  await expect(lesson(page)).not.toContainText("You skipped");
  await expect(page.getByText("Paused at 0B33").first()).toBeVisible();
  await page.evaluate(() => (location.hash = "#view=inside&program=koi-pond"));
  await expect(lesson(page)).toHaveCount(0);
  await page.goBack();
  await expect(lesson(page).getByText("Step 4 of 7")).toBeVisible();

  await page.getByRole("button", { name: /Choose what runs/ }).click();
  await page.getByRole("dialog").getByRole("button", { name: /Koi Pond/ }).click();
  await expect(lesson(page)).toContainText("This lesson is about Turnip Patrol");
  await lesson(page).getByRole("button", { name: "Go back to Turnip Patrol" }).click();
  await expect(page.getByRole("button", { name: /Choose what runs/ })).toContainText("Turnip Patrol");
  await expect(lesson(page)).not.toContainText("This lesson is about Turnip Patrol");
});

test("a DOS program can run in the middle of a lesson", async ({ page }) => {
  await openStep(page, 2);
  await page.getByRole("button", { name: /Choose what runs/ }).click();
  await page.getByRole("dialog").getByRole("button", { name: /Keeper's Light/ }).click();
  await expect(lesson(page)).toContainText("This lesson is about Turnip Patrol");
  await lesson(page).getByRole("button", { name: "Go back to Turnip Patrol" }).click();
  await controls(page).getByRole("button", { name: "Pause", exact: true }).click();
  await expect(done(page)).toBeVisible();
});

test("someone's own panes stay as they are, and the lesson joins them", async ({ page }) => {
  await open(page, "split");
  await page.getByRole("button", { name: "Arrange Registers" }).click();
  await page.getByRole("button", { name: "Fold", exact: true }).click();
  await start(page);
  await expect(lesson(page)).toBeInViewport();
  const isFolded = () => page.evaluate(() => JSON.stringify(localStorage["emu6502 panes split"]).includes("folded"));
  expect(await isFolded()).toBe(true);
  await lesson(page).getByRole("button", { name: "Leave" }).click();
  await expect(lesson(page)).toHaveCount(0);
  expect(await isFolded()).toBe(true);
});
