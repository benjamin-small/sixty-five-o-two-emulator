// Follows docs/debugging.md step by step. If this fails, change that too.
import { expect, test } from "@playwright/test";
import { why, open } from "./helpers";

test("the guide's bug can be found and fixed as it says", async ({ page }) => {
  test.setTimeout(120_000);
  await page.goto("./#view=inside&program=turnip-patrol");
  await page.getByRole("application").waitFor();
  const code = page.getByRole("region", { name: "Code", exact: true });
  const chosen = code.locator('[aria-selected="true"]');
  const next = code.locator('[aria-current="true"]');
  const calls = page.getByRole("region", { name: "Calls" });
  const variables = page.getByRole("region", { name: "Variables" });
  const bytes = page.getByRole("region", { name: "Bytes" });
  const source = page.getByRole("region", { name: "Source", exact: true });
  const press = (name: string) => page.getByRole("button", { name, exact: true }).click();
  const paused = () => expect(page.getByRole("button", { name: "Resume" })).toBeVisible({ timeout: 60_000 });
  const patch = () => page.evaluate(() => Array.from(window.c64.peekRange(0x60f8, 8)));
  const change = async (address: string, value: string) => {
    await bytes.getByLabel("Go to a byte").fill(address);
    await page.keyboard.press("Enter");
    await page.locator(`[data-address="${address}"]`).click();
    await page.keyboard.type(value);
    await page.keyboard.press("Enter");
  };

  // Put the bug in
  await change("13DB", "01");
  await press("Resume");

  // Is the patch what it seems?
  await page.getByRole("tab", { name: "Variables" }).click();
  await variables.getByRole("searchbox").fill("patch");
  const row = variables.getByRole("listitem").filter({ has: page.getByRole("button", { name: "patch", exact: true }) });
  await expect(row).toContainText("60F8");
  await row.getByRole("button", { name: "patch", exact: true }).click();
  await expect(bytes.locator('[data-address="60F8"]')).toHaveAttribute("aria-selected", "true");

  // Pause where a turnip should go
  await code.getByLabel("Go to a line").fill("take_turnip");
  await page.keyboard.press("Enter");
  await expect(chosen).toContainText("LDA #$01");
  await chosen.locator(".gutter").click();
  await paused();
  expect(await patch()).toEqual([1, 1, 1, 1, 1, 1, 1, 1]);
  await expect(why(page)).toHaveText("Paused at 13DA (take_turnip): LDA #$01");
  await expect(source.locator("[role=option]", { hasText: "now A9 01" })).toHaveCount(1);

  // Who called this?
  await page.getByRole("tab", { name: "Calls" }).click();
  await expect(calls).toContainText(/pull\s*called take_turnip at 1176/);
  await calls.getByRole("button", { name: /^pull/ }).click();
  await expect(chosen).toContainText("JSR take_turnip");
  await code.getByRole("button", { name: "Follow" }).click();

  // Step
  await press("Instruction");
  await expect(next).toContainText("BEQ set_spot");
  await expect(page.locator('[data-register="A"]')).toHaveText("01");
  await expect(page.getByRole("region", { name: "What happens next" })).toContainText("Z is 0, so it carries on below");
  await press("Instruction");
  await expect(next).toContainText("plant_turnip");
  await press("Back");
  await expect(next).toContainText("BEQ set_spot");
  await press("Instruction");
  await expect(next).toContainText("plant_turnip");

  // Where should it have gone?
  await code.locator('[role=option][data-line="5084"]').click();
  await expect(source.locator("[role=option]", { hasText: "beq set_spot" })).toContainText("; Always");
  await code.locator('[role=option][data-line="5084"] .names').click();
  await expect(chosen).toContainText("STA patch,Y");
  await page.keyboard.press("Escape");
  await expect(chosen).toContainText("BEQ set_spot");
  await press("Out");
  await expect(next).toContainText("1179");
  expect(await patch()).toEqual([1, 1, 1, 1, 1, 1, 1, 1]);

  // Fix it
  await change("13DB", "00");
  await expect(source.getByText("now A9")).toHaveCount(0);
  await press("Resume");
  await paused();
  await press("Out");
  expect((await patch()).filter((it) => it === 0)).toHaveLength(1);
});

test("the graph shows what the guide says about move_raider", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await open(page, "inside");
  await page.getByRole("button", { name: "Pause", exact: true }).click();
  await page.getByRole("tab", { name: "Graph", exact: true }).click();
  const graph = page.getByRole("region", { name: "Graph", exact: true });
  await graph.getByLabel("Go to a routine").fill("move_raider");
  await page.keyboard.press("Enter");
  // An alien that isn't flying is done in two blocks.
  await expect(graph.getByRole("group", { name: /^Block 1 of/ })).toHaveAccessibleName(/no: move_raider\+4$/);
  await expect(graph.getByRole("group", { name: /^Block 2 of/ })).toHaveAccessibleName(/ends here$/);
  await expect(graph.getByText("yes", { exact: true })).toHaveCount(5);
  await expect(graph.getByRole("option", { name: /^Leaves for/ })).toHaveText(["dive", "pull", "climb"]);
});
