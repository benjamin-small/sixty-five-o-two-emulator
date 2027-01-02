import { expect, test } from "@playwright/test";
import { controls, expectMarked, lesson, openStep, restingBox } from "./lessons";

test("someone takes the first lesson by touch, and one touch always leads back to the text", async ({ page }) => {
  await page.goto("./");
  await page.getByRole("application").waitFor();
  await page.getByRole("button", { name: "Learn", exact: true }).tap();
  await page.getByRole("button", { name: "Start Stop a running game" }).tap();
  const text = lesson(page);
  const done = text.getByText("Done", { exact: true });
  const back = page.getByRole("button", { name: /Back to the lesson/ });
  const next = async () => {
    await expect(done).toBeVisible({ timeout: 15_000 });
    if (await back.isVisible()) await back.tap();
    await text.getByRole("button", { name: "Next", exact: true }).tap();
  };
  const press = (name: string) => controls(page).getByRole("button", { name, exact: true }).tap();
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(375);

  // The word leads there, and the bar leads back.
  await expect(back).toBeVisible();
  await back.tap();
  await expect(text.getByText("Step 1 of 7")).toBeInViewport();
  await text.getByRole("button", { name: "Speed", exact: true }).first().tap();
  await expect(controls(page).getByRole("slider")).toBeInViewport({ ratio: 1 });
  await expectMarked(page, '[data-explain="debugger/speed"]');
  const slider = await restingBox(controls(page).getByRole("slider"));
  await page.touchscreen.tap(slider.x + slider.width * 0.7, slider.y + slider.height / 2);
  await next();

  await press("Pause");
  await next();

  await text.getByRole("button", { name: "read_controls" }).tap();
  const here = page.getByRole("button", { name: "Pause here", exact: true }).last();
  await expect(here).toBeInViewport({ ratio: 1 });
  await expect(back).toBeVisible();
  await here.tap();
  await back.tap();
  await press("Resume");
  await next();

  await press("Instruction");
  await text.getByRole("button", { name: "Registers", exact: true }).tap();
  await expect(page.getByRole("region", { name: "Registers" }).first()).toBeInViewport();
  await next();

  for (let cycle = 0; cycle < 4; cycle++) await press("Cycle");
  await next();
  await press("Back");
  await next();

  await text.getByRole("button", { name: "read_controls" }).tap();
  await here.tap();
  const again = await restingBox(controls(page).getByRole("slider"));
  await page.touchscreen.tap(again.x + again.width - 2, again.y + again.height / 2);
  await press("Resume");
  await expect(done).toBeVisible();
  await text.getByRole("button", { name: "Finish" }).tap();
  await expect(text).toHaveCount(0);
  await expect(back).toHaveCount(0);
});

test("starting a lesson by touch leaves no card over the way back to it", async ({ page }) => {
  await page.goto("./");
  await page.getByRole("application").waitFor();
  const learn = page.getByRole("button", { name: "Learn", exact: true });
  // A tap gives a button the focus, but not in WebKit on a Mac, so that this would only fail on Linux.
  await learn.evaluate((it) => it.addEventListener("click", () => it.focus(), { capture: true }));
  await learn.tap();
  await page.getByRole("button", { name: "Start Stop a running game" }).tap();
  // The list gives the focus back, and nobody went there by keyboard.
  await expect(learn).toBeFocused();
  await page.waitForTimeout(900);
  await expect(page.locator("[data-explanation]")).toHaveCount(0);
  await page.getByRole("button", { name: /Back to the lesson/ }).tap();
  await expect(lesson(page).getByText("Step 1 of 7")).toBeInViewport();
});

for (const view of ["play", "split", "inside"]) {
  test(`what a step points to in ${view} isn't under anything`, async ({ page }) => {
    for (const [step, word] of [[1, "Speed"], [3, "Code"], [4, "Registers"], [5, "Last cycle"]] as const) {
      await openStep(page, step, view);
      await lesson(page).getByRole("button", { name: word, exact: true }).first().tap();
      const mark = page.getByTestId("mark");
      await expect(mark).toBeInViewport();
      await expect.poll(async () => {
        const before = await mark.boundingBox();
        await page.waitForTimeout(200);
        return JSON.stringify(before) === JSON.stringify(await mark.boundingBox());
      }).toBe(true);
      // Nothing that stays on the screen covers the top of it.
      const { x, y, height } = (await mark.boundingBox())!;
      expect(y).toBeGreaterThanOrEqual(0);
      const isCovered = await page.evaluate(([x, y]) => Boolean(document.elementFromPoint(x, y)?.closest(".notices, header")), [x + 20, y + Math.min(height / 2, 60)]);
      expect(isCovered).toBe(false);
    }
  });
}

test("with less motion asked for, the page goes there at once", async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await openStep(page, 4);
  await page.evaluate(() => {
    const scroll = Element.prototype.scrollIntoView;
    Element.prototype.scrollIntoView = function (how) {
      (window as unknown as { how: unknown[] }).how = [...((window as unknown as { how?: unknown[] }).how ?? []), (how as ScrollIntoViewOptions).behavior];
      scroll.call(this, how);
    };
  });
  await lesson(page).getByRole("button", { name: "Registers", exact: true }).tap();
  await expect(page.getByTestId("mark")).toBeInViewport();
  expect(await page.evaluate(() => (window as unknown as { how: unknown[] }).how)).toEqual(["auto"]);
});
