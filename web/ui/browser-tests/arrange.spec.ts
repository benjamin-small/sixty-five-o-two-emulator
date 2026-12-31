// Resizing, folding and moving the panes, by mouse and by keyboard.
import { expect, test, type Locator, type Page } from "@playwright/test";
import { cycles, LETTERS, open, prg, sizeWith } from "./helpers";

const press = (page: Page, name: string) => page.getByRole("button", { name, exact: true }).click();
const region = (page: Page, name: string) => page.getByRole("region", { name, exact: true });
const tab = (page: Page, name: string) => page.getByRole("tab", { name, exact: true });
const boundary = (page: Page, one: string, other: string) => page.getByRole("separator", { name: `Between ${one} and ${other}`, exact: true });
const width = async (page: Page, name: string) => (await region(page, name).boundingBox())!.width;
const height = async (page: Page, name: string) => (await region(page, name).boundingBox())!.height;
const tabsBeside = (page: Page, name: string) => page.getByRole("tablist").filter({ has: tab(page, name) }).getByRole("tab").allInnerTexts();

const middle = async (it: Locator) => {
  const { x, y, width, height } = (await it.boundingBox())!;
  return [x + width / 2, y + height / 2] as const;
};

async function drag(page: Page, from: Locator, to: readonly [number, number]) {
  const [x, y] = await middle(from);
  await page.mouse.move(x, y);
  await page.mouse.down();
  await page.mouse.move(x + 8, y + 8);
  await page.mouse.move(...to, { steps: 5 });
  await page.mouse.up();
}

/** Do something from a pane's menu. */
async function arrange(page: Page, name: string, button: string) {
  await press(page, `Arrange ${name}`);
  await page.getByRole("dialog", { name: `Arrange ${name}` }).getByRole("button", { name: button }).click();
}

test("a boundary can be dragged, by keyboard too, and a double click puts it back", async ({ page }) => {
  await open(page, "inside");
  const before = await width(page, "Routines");
  const line = boundary(page, "Routines", "Code, Source and 3 more");
  const [x, y] = await middle(line);
  await drag(page, line, [x + 90, y]);
  expect(await width(page, "Routines")).toBeCloseTo(before + 90, -1);

  await line.focus();
  await page.keyboard.press("ArrowLeft");
  expect(await width(page, "Routines")).toBeCloseTo(before + 74, -1);
  // It can't get smaller than is any use.
  await page.keyboard.press("Home");
  expect(await width(page, "Routines")).toBeGreaterThan(120);
  expect(await width(page, "Routines")).toBeLessThan(135);
  expect(Number(await line.getAttribute("aria-valuenow"))).toBeLessThan(20);
  await line.dblclick();
  expect(await width(page, "Routines")).toBeCloseTo(before, 0);
  await expect(line).toBeFocused();
});

test("Escape in the middle of a drag leaves everything as it was", async ({ page }) => {
  await open(page, "inside");
  const before = await width(page, "Routines");
  const [x, y] = await middle(boundary(page, "Routines", "Code, Source and 3 more"));
  await page.mouse.move(x, y);
  await page.mouse.down();
  await page.mouse.move(x + 100, y);
  await expect.poll(() => width(page, "Routines")).toBeGreaterThan(before + 80);
  await page.keyboard.press("Escape");
  expect(await width(page, "Routines")).toBeCloseTo(before, 0);
  await page.mouse.up();
  await expect(page.getByRole("button", { name: "Put panes back" })).toBeHidden();
});

test("what fits its contents keeps its height, and both of its boundaries move what is around it", async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await open(page, "inside");
  const [registers, stack] = [await height(page, "Registers"), await height(page, "Stack")];
  const line = boundary(page, "Screen", "Stack");
  await expect(line).toHaveCount(1);
  const [x, y] = await middle(line);
  await drag(page, line, [x, y - 10]);
  expect(await height(page, "Registers")).toBeCloseTo(registers, 0);
  expect(await height(page, "Stack")).toBeCloseTo(stack + 10, 0);
  // The picture and what is under it need some room, and the boundary goes no further.
  await line.focus();
  await page.keyboard.press("Home");
  const least = await height(page, "Screen");
  await page.keyboard.press("ArrowDown");
  expect(await height(page, "Screen")).toBeCloseTo(least + 16, 0);
});

test("a pane folds to its title and opens again, and what is beside it gets the room", async ({ page }) => {
  await open(page, "inside");
  const before = await width(page, "Code");
  await arrange(page, "Routines", "Fold");
  await expect(region(page, "Routines")).toBeHidden();
  expect(await width(page, "Code")).toBeGreaterThan(before + 50);
  const title = page.getByRole("button", { name: "Variables", exact: true });
  await expect(title).toHaveAttribute("aria-expanded", "false");
  await expect(page.getByRole("button", { name: "Routines", exact: true })).toBeFocused();
  // Its other tab opens at once.
  await title.click();
  await expect(region(page, "Variables")).toBeVisible();
  await expect(tab(page, "Variables")).toBeFocused();
  expect(await width(page, "Code")).toBeCloseTo(before, 0);

  await tab(page, "Stack").dblclick();
  await expect(region(page, "Stack")).toBeHidden();
  await press(page, "Stack");
  await expect(region(page, "Stack")).toBeVisible();
});

test("the game still runs with its screen folded, and the page can start another", async ({ page }) => {
  await open(page, "inside");
  await arrange(page, "Screen", "Fold");
  await expect(page.getByRole("application")).toBeHidden();
  const before = await cycles(page);
  await expect.poll(() => cycles(page)).toBeGreaterThan(before + 500_000);
  await page.getByRole("button", { name: /Choose what runs/ }).click();
  await page.getByRole("dialog").getByRole("button", { name: /Night Train/ }).click();
  await expect(tab(page, "Cartridge")).toBeVisible();
  await press(page, "Screen");
  await expect(page.getByRole("application")).toBeVisible();
});

test("one pane can fill the window, and a jump to another ends that", async ({ page }) => {
  await open(page, "inside");
  await press(page, "Pause");
  await arrange(page, "Code", "Fill the window");
  expect(await width(page, "Code")).toBeGreaterThan(1200);
  await expect(region(page, "Registers")).toBeHidden();
  await expect(region(page, "Status")).toBeVisible();
  await press(page, "Back to its place");
  await expect(region(page, "Registers")).toBeVisible();
  await expect(page.getByRole("button", { name: "Arrange Code" })).toBeFocused();

  await arrange(page, "Code", "Fill the window");
  await region(page, "Code").getByRole("option").first().locator(".address").click();
  await page.keyboard.press("Shift+X");
  await expect(region(page, "Uses")).toBeVisible();
  await expect(tab(page, "Uses")).toHaveAttribute("aria-selected", "true");
  // It is only for a while, so there is nothing to put back.
  await expect(page.getByRole("button", { name: "Put panes back" })).toBeHidden();
});

test("a tab can be dragged into other tabs, to another place among them, and to a pane of its own", async ({ page }) => {
  await open(page, "inside");
  await drag(page, tab(page, "Map"), await middle(tab(page, "Calls")));
  await expect.poll(() => tabsBeside(page, "Calls")).toContain("Map");
  await expect(tab(page, "Map")).toHaveAttribute("aria-selected", "true");
  await expect(region(page, "Memory map")).toBeVisible();

  const { x, y, height: tall } = (await tab(page, "Memory").boundingBox())!;
  await drag(page, tab(page, "Chips"), [x + 3, y + tall / 2]);
  expect(await tabsBeside(page, "Memory")).toEqual(["Chips", "Memory", "Sprites", "Line", "Sound", "Bus"]);

  const code = (await region(page, "Code").boundingBox())!;
  await drag(page, tab(page, "Calls"), [code.x + code.width / 2, code.y + code.height - 12]);
  await expect(tab(page, "Calls")).toHaveCount(0);
  const calls = (await region(page, "Calls").boundingBox())!;
  expect(calls.y).toBeGreaterThan(code.y + 80);
  expect(calls.x).toBeCloseTo(code.x, 0);
  await expect(page.getByTestId("panes")).toHaveText("Calls is now below Code.");
});

test("everything can be moved with only a keyboard, and the page says what happened", async ({ page, browserName }) => {
  test.skip(browserName === "webkit", "Tab works differently here");
  await open(page, "inside");
  await page.getByRole("button", { name: "Arrange Stack" }).focus();
  await page.keyboard.press("Enter");
  const menu = page.getByRole("dialog", { name: "Arrange Stack" });
  await expect(menu.getByRole("button", { name: "Fold" })).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(menu).toBeHidden();
  await expect(page.getByRole("button", { name: "Arrange Stack" })).toBeFocused();

  await page.keyboard.press("Enter");
  await menu.getByLabel("Where").selectOption("to the right of");
  await menu.getByLabel("Which pane").selectOption("Code");
  await menu.getByRole("button", { name: "Move", exact: true }).focus();
  await page.keyboard.press("Enter");
  await expect(page.getByTestId("panes")).toHaveText("Stack is now to the right of Code.");
  await expect(page.getByRole("button", { name: "Arrange Stack" })).toBeFocused();
  const [stack, code] = [(await region(page, "Stack").boundingBox())!, (await region(page, "Code").boundingBox())!];
  expect(stack.x).toBeGreaterThan(code.x + code.width - 5);

  await tab(page, "Memory").focus();
  await arrange(page, "Memory", "Tab later →");
  expect((await tabsBeside(page, "Memory")).slice(0, 2)).toEqual(["Map", "Memory"]);
  await expect(tab(page, "Memory")).toBeFocused();
});

test("panes stay as they were left, on both computers, until they are put back", async ({ page }) => {
  await open(page, "inside");
  await expect(page.getByRole("button", { name: "Put panes back" })).toBeHidden();
  await drag(page, tab(page, "Map"), await middle(tab(page, "Calls")));
  await arrange(page, "Routines", "Fold");
  // Each view has its own.
  await press(page, "Split");
  await expect(page.getByRole("button", { name: "Put panes back" })).toBeHidden();
  expect(await tabsBeside(page, "Map")).toContain("Memory");

  await open(page, "inside", "night-train");
  await page.reload();
  await page.getByRole("application").waitFor();
  expect(await tabsBeside(page, "Map")).toContain("Calls");
  expect(await tabsBeside(page, "Memory")).toEqual(["Cartridge", "Tiles", "Sound", "Memory", "Bus", "Chips"]);
  await expect(region(page, "Routines")).toBeHidden();

  // By keyboard, as Safari's buttons don't take it from the mouse.
  await page.getByRole("button", { name: "Put panes back" }).focus();
  await page.keyboard.press("Enter");
  await expect(region(page, "Routines")).toBeVisible();
  expect(await tabsBeside(page, "Map")).toContain("Memory");
  await expect(page.getByRole("button", { name: "Undo", exact: true })).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(region(page, "Routines")).toBeHidden();
  await press(page, "Put panes back");
  await page.reload();
  await expect(region(page, "Routines")).toBeVisible();
});

test("a link can ask for the usual panes, and leaves someone's own alone", async ({ page }) => {
  await open(page, "inside");
  await arrange(page, "Routines", "Fold");
  await page.goto("./#view=inside&program=turnip-patrol&panes=usual");
  await expect(region(page, "Routines")).toBeVisible();
  await arrange(page, "Stack", "Fold");
  await page.reload();
  await expect(region(page, "Stack")).toBeVisible();
  await press(page, "Use my panes");
  await expect(region(page, "Routines")).toBeHidden();
  await expect(region(page, "Stack")).toBeVisible();
  expect(new URL(page.url()).hash).toBe("#view=inside&program=turnip-patrol");
});

test("an arrangement that makes no sense is left aside, and nothing breaks", async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("emu6502 panes inside", '{"way":"across","parts":[{"panels":["crystal ball"]}]}'));
  await open(page, "inside");
  await expect(region(page, "Code")).toBeVisible();
  await expect(region(page, "Routines")).toBeVisible();
});

test("without source, or with less room, an arrangement still fits", async ({ page }) => {
  await page.setViewportSize({ width: 1600, height: 1000 });
  await open(page, "inside");
  await arrange(page, "Source", "Fold");
  await arrange(page, "Used here", "Fold");
  for (const [width, height] of [[1024, 768], [1280, 800]]) {
    await page.setViewportSize({ width, height });
    for (const letters of LETTERS) expect(await sizeWith(page, letters)).toEqual([width, height]);
  }
  await page.getByRole("button", { name: /Choose what runs/ }).click();
  await page.getByLabel("Open a .prg file").setInputFiles(prg("own.prg", 0x00, 0xc0, 0x4c, 0x00, 0xc0));
  await expect(page.getByRole("button", { name: "Source", exact: true })).toBeHidden();
  await expect(region(page, "Code")).toBeVisible();
  // One column always has the usual panes, all of them open.
  await page.setViewportSize({ width: 800, height: 900 });
  await expect(region(page, "Used here")).toBeVisible();
  await expect(page.getByRole("separator")).toHaveCount(0);
});

test("dragging a boundary back and forth doesn't slow the game", async ({ page }) => {
  await open(page, "inside");
  const [x, y] = await middle(boundary(page, "Routines", "Code, Source and 3 more"));
  await page.mouse.move(x, y);
  await page.mouse.down();
  const before = await page.evaluate(() => [window.c64.cpu.cycles, performance.now()]);
  for (let step = 0; step < 150; step++) await page.mouse.move(x + 60 + 60 * Math.sin(step / 5), y);
  const after = await page.evaluate(() => [window.c64.cpu.cycles, performance.now()]);
  await page.mouse.up();
  const speed = (after[0] - before[0]) / (((after[1] - before[1]) / 1000) * 985_248);
  expect(Math.abs(speed - 1)).toBeLessThan(0.05);
});

test("two of the browser's tabs keep one arrangement between them", async ({ page, context }) => {
  await open(page, "inside");
  const other = await context.newPage();
  await open(other, "inside");
  await arrange(other, "Routines", "Fold");
  await expect(region(page, "Routines")).toBeHidden();
  await arrange(page, "Stack", "Fold");
  await expect(region(other, "Stack")).toBeHidden();
  await other.reload();
  await expect(region(other, "Code")).toBeVisible();
  for (const name of ["Routines", "Stack"]) await expect(region(other, name)).toBeHidden();
});

test("a boundary that ends up where it began has changed nothing", async ({ page }) => {
  await open(page, "inside");
  const [x, y] = await middle(boundary(page, "Routines", "Code, Source and 3 more"));
  await page.mouse.move(x, y);
  await page.mouse.down();
  await page.mouse.move(x + 60, y, { steps: 3 });
  await page.mouse.move(x, y, { steps: 3 });
  await page.mouse.up();
  await expect(page.getByRole("button", { name: "Put panes back" })).toBeHidden();
});

test("letting go where nothing can go leaves the keyboard working", async ({ page }) => {
  await open(page, "inside");
  for (const how of ["let go", "Escape"]) {
    const [x, y] = await middle(tab(page, "Calls"));
    await page.mouse.move(x, y);
    await page.mouse.down();
    await page.mouse.move(x, y + 20);
    await page.mouse.move(300, 20, { steps: 4 });
    if (how === "Escape") await page.keyboard.press("Escape");
    await page.mouse.up();
    await page.getByRole("button", { name: "Arrange Stack" }).focus();
    await page.keyboard.press("Enter");
    await expect(page.getByRole("dialog", { name: "Arrange Stack" }), how).toBeVisible();
    await page.keyboard.press("Escape");
  }
  await expect(page.getByRole("button", { name: "Put panes back" })).toBeHidden();
});

test("a finger can resize and move panes", async ({ browser, browserName, baseURL }) => {
  test.skip(browserName !== "chromium", "Only here can a test drag a finger");
  const context = await browser.newContext({ hasTouch: true, viewport: { width: 1280, height: 800 }, baseURL });
  const page = await context.newPage();
  await open(page, "inside");
  const cdp = await context.newCDPSession(page);
  const swipe = async (from: Locator, to: readonly [number, number]) => {
    const [x, y] = await middle(from);
    const touch = (type: "touchStart" | "touchMove" | "touchEnd", ...at: [number, number][]) =>
      cdp.send("Input.dispatchTouchEvent", { type, touchPoints: at.map(([x, y]) => ({ x, y })) });
    await touch("touchStart", [x, y]);
    for (let step = 1; step <= 6; step++) await touch("touchMove", [x + ((to[0] - x) * step) / 6, y + ((to[1] - y) * step) / 6]);
    await touch("touchEnd");
  };
  const before = await width(page, "Routines");
  const line = boundary(page, "Routines", "Code, Source and 3 more");
  const [x, y] = await middle(line);
  await swipe(line, [x + 60, y]);
  await expect.poll(() => width(page, "Routines")).toBeGreaterThan(before + 50);
  await swipe(tab(page, "Map"), await middle(tab(page, "Calls")));
  await expect.poll(() => tabsBeside(page, "Calls")).toContain("Map");
  await page.getByRole("button", { name: "Arrange Routines" }).tap();
  await page.getByRole("dialog").getByRole("button", { name: "Fold" }).tap();
  await expect(region(page, "Routines")).toBeHidden();
  await context.close();
});
