import { expect, test } from "@playwright/test";
import { open, mazeBegins, openBasic, openBusy, playBegins, text, variable, VIEWS } from "./helpers";
import { putEarsIn } from "./speakers";

test("fits a phone, and a game can be started and played by touch", async ({ page }) => {
  await open(page);
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(375);
  const screen = (await page.getByRole("application").boundingBox())!;
  expect(screen.x).toBeGreaterThanOrEqual(0);
  expect(screen.x + screen.width).toBeLessThanOrEqual(375);

  // The game and its controls are on screen together, without scrolling.
  const fire = page.getByRole("button", { name: "Fire", exact: true });
  await expect(fire).toBeInViewport({ ratio: 1 });
  await expect(page.getByRole("button", { name: "Down" })).toBeInViewport({ ratio: 1 });

  await fire.tap();
  await playBegins(page);

  const start = await variable(page, "mole_x");
  const left = (await page.getByRole("button", { name: "Left" }).boundingBox())!;
  await page.touchscreen.tap(left.x + left.width / 2, left.y + left.height / 2);
  await expect.poll(() => variable(page, "mole_x")).toBeLessThan(start);
});

test("Turnip Patrol can be played by touch, ducking included", async ({ page }) => {
  await page.goto("./#program=turnip-patrol");
  await page.getByRole("application").waitFor();
  await page.getByRole("button", { name: "Fire", exact: true }).tap();
  await playBegins(page, "turnip-patrol");
  const down = (await page.getByRole("button", { name: "Down" }).boundingBox())!;
  await page.mouse.move(down.x + down.width / 2, down.y + down.height / 2);
  await page.mouse.down();
  await expect.poll(() => variable(page, "ducking", "turnip-patrol")).not.toBe(0);
  await page.mouse.up();
  await expect.poll(() => variable(page, "ducking", "turnip-patrol")).toBe(0);
});

test("the duckling in Koi Pond can be steered by touch", async ({ page }) => {
  await open(page, "play", "koi-pond");
  // It paints the pond before the duckling is there.
  await expect.poll(() => variable(page, "duck_y", "koi-pond"), { timeout: 20_000 }).toBeGreaterThan(0);
  const start = await variable(page, "duck_y", "koi-pond");
  const up = (await page.getByRole("button", { name: "Up", exact: true }).boundingBox())!;
  await page.mouse.move(up.x + up.width / 2, up.y + up.height / 2);
  await page.mouse.down();
  await expect.poll(() => variable(page, "duck_y", "koi-pond")).toBeLessThan(start - 4);
  await page.mouse.up();
});

test("an NES controller is under the screen, and takes two buttons at once", async ({ page, context, browserName }) => {
  await open(page, "play", "deep-roots");
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(375);
  const button = (name: string) => page.getByRole("button", { name, exact: true });
  for (const name of ["Down", "A", "B", "Start", "Select"]) await expect(button(name)).toBeInViewport({ ratio: 1 });
  const held = () =>
    page.evaluate(() => Object.entries(window.nes.controller1.buttons).filter(([, down]) => down).map(([name]) => name).sort());

  await button("Start").tap();
  await expect.poll(held).toEqual([]);

  // Only Chromium's tools can put two fingers down.
  test.skip(browserName !== "chromium", "needs two fingers");
  const session = await context.newCDPSession(page);
  const middle = async (name: string, id: number) => {
    const box = (await button(name).boundingBox())!;
    return { x: box.x + box.width / 2, y: box.y + box.height / 2, id };
  };
  const [right, down, a] = [await middle("Right", 1), await middle("Down", 1), await middle("A", 2)];
  const touch = (type: "touchStart" | "touchMove" | "touchEnd", ...touchPoints: { x: number; y: number; id: number }[]) =>
    session.send("Input.dispatchTouchEvent", { type, touchPoints });
  await touch("touchStart", right);
  await touch("touchStart", right, a);
  await expect.poll(held).toEqual(["a", "right"]);
  // Slide the thumb between two directions
  await touch("touchMove", { x: right.x, y: down.y, id: 1 }, a);
  await expect.poll(held).toEqual(["a", "down", "right"]);
  await touch("touchEnd");
  await expect.poll(held).toEqual([]);
});

test("a phone on its side has the whole NES controller around the screen", async ({ page }) => {
  await page.setViewportSize({ width: 812, height: 375 });
  await open(page, "play", "night-train");
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(812);
  await expect(page.getByRole("application")).toBeInViewport({ ratio: 1 });
  for (const name of ["Down", "A", "B", "Start", "Select"]) {
    await expect(page.getByRole("button", { name, exact: true })).toBeInViewport({ ratio: 1 });
  }
});

test("sound can be turned on by touch, in every view", async ({ page }) => {
  await putEarsIn(page);
  for (const view of VIEWS) {
    await open(page, view, "night-train");
    const button = page.getByRole("button", { name: "Sound off" });
    // Room for a thumb.
    expect((await button.boundingBox())!.height).toBeGreaterThanOrEqual(40);
    await button.tap();
    await expect(page.getByRole("button", { name: "Sound on" })).toBeVisible();
    // A slow computer can't keep it going without gaps, but some has to arrive.
    await expect.poll(() => page.evaluate(() => Math.max(...window.ears.waiting.map((seconds) => seconds ?? 0)))).toBeGreaterThan(0);
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(375);
    await page.reload();
  }
});

for (const view of ["split", "inside"] as const) {
  test(`${view} stacks its panels under a playable screen`, async ({ page }) => {
    await open(page, view);
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(375);
    await expect(page.getByRole("button", { name: "Fire", exact: true })).toBeInViewport({ ratio: 1 });
    const tops = await page.evaluate(() =>
      ["Screen", "Speed and stepping", "Status", "Registers", "What happens next", "Code", "Bytes"].map(
        (name) => document.querySelector(`section[aria-label="${name}"]`)!.getBoundingClientRect().top,
      ),
    );
    expect(tops).toEqual([...tops].sort((one, other) => one - other));
  });
}

test("all eight voices of an MMC5 fit, and can be muted by touch", async ({ page }) => {
  await open(page, "split", "stained-glass");
  await page.getByRole("tab", { name: "Sound", exact: true }).tap();
  const sound = page.getByRole("region", { name: "Sound", exact: true });
  const last = sound.getByRole("listitem", { name: "Recording 2", exact: true });
  await last.scrollIntoViewIfNeeded();
  const place = (await last.boundingBox())!;
  expect(place.x).toBeGreaterThanOrEqual(0);
  expect(place.x + place.width).toBeLessThanOrEqual(375);
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(375);
  await sound.getByRole("button", { name: "Only this, Pulse 4" }).tap();
  expect(await page.evaluate(() => window.nes.muted)).toEqual([true, true, true, true, true, true, false, true]);
});

test("Sprites and Line fit, and work by touch", async ({ page }) => {
  await open(page, "inside");
  await openBusy(page);
  const width = () => page.evaluate(() => document.documentElement.scrollWidth);
  await page.getByRole("tab", { name: "Sprites" }).tap();
  const sprite = page.getByRole("button", { name: /^Sprite 5,/ });
  await sprite.tap();
  await expect(sprite).toHaveAttribute("aria-pressed", "true");
  await expect(page.locator(".outline").first()).toBeVisible();
  expect(await width()).toBe(375);

  await page.getByRole("tab", { name: "Line", exact: true }).tap();
  const strip = page.getByRole("slider", { name: "Cycle of the line" });
  await strip.scrollIntoViewIfNeeded();
  const box = (await strip.boundingBox())!;
  expect(box.x + box.width).toBeLessThanOrEqual(375);
  await page.touchscreen.tap(box.x + (box.width * 19.5) / 63, box.y + box.height / 2);
  await expect(page.getByRole("region", { name: "Line", exact: true })).toContainText("cycle 20 of 63");
  await page.getByRole("button", { name: "The cycle after" }).tap();
  await expect(strip).toHaveAttribute("aria-valuenow", "21");
  expect(await width()).toBe(375);
});

test("what the notice about a slow computer covers can still be touched", async ({ page }) => {
  await open(page);
  await page.evaluate(() => {
    const { c64 } = window;
    const run = c64.run.bind(c64);
    c64.run = (cycles) => {
      for (const start = performance.now(); performance.now() - start < 60; );
      return run(cycles);
    };
  });
  const notice = page.locator(".notice", { hasText: "of the chosen speed" });
  await expect(notice).toBeVisible({ timeout: 15_000 });
  const isInTheWay = await notice.evaluate((notice) => {
    const { left, top, width, height } = notice.getBoundingClientRect();
    return notice.contains(document.elementFromPoint(left + width / 2, top + height / 2));
  });
  expect(isInTheWay).toBe(false);
});

test("the page stays put while a panel's words change under a finger", async ({ page }) => {
  test.setTimeout(90_000);
  await open(page, "inside");
  await page.getByRole("tab", { name: "Line", exact: true }).tap();
  // Letters are wider on some computers, such as many with Linux.
  for (const letters of [null, "Verdana, 'DejaVu Sans'"]) {
    const seen = await page.evaluate(async (letters) => {
      document.documentElement.style.setProperty("--sans", letters);
      await new Promise(requestAnimationFrame);
      const strip = document.querySelector("[aria-label='Cycle of the line']")!;
      const words = strip.closest("section")!.querySelector("dl")!;
      const [places, pages, heights] = [new Set<number>(), [] as number[], [] as number[]];
      const changes = () => heights.filter((height, index) => index > 0 && height !== heights[index - 1]).length;
      // Which cycle it shows is down to chance, so wait until the words have grown and shrunk.
      for (const start = performance.now(); performance.now() - start < 30_000 && changes() < 3; ) {
        await new Promise(requestAnimationFrame);
        places.add(Math.round(strip.getBoundingClientRect().top + scrollY));
        pages.push(document.documentElement.scrollHeight);
        heights.push(words.offsetHeight);
      }
      // With the page scrolled to its end, everything moves if it gets shorter.
      return { places: places.size, shorter: pages.filter((height, index) => height < pages[index - 1]).length, changes: changes() };
    }, letters);
    expect(seen.changes, "the words did change").toBe(3);
    expect(seen, `${letters}`).toMatchObject({ places: 1, shorter: 0 });
  }
});

test("a phone on its side has the controls beside the screen", async ({ page }) => {
  await page.setViewportSize({ width: 812, height: 375 });
  await open(page);
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(812);
  for (const part of [
    page.getByRole("application"),
    page.getByRole("button", { name: "Down" }),
    page.getByRole("button", { name: "Fire", exact: true }),
  ]) {
    await expect(part).toBeInViewport({ ratio: 1 });
  }
});

test("a screen reader can press the buttons, which only sends a click", async ({ page }) => {
  await open(page, "play", "pellet-eater");
  await page.getByRole("button", { name: "Fire", exact: true }).dispatchEvent("click");
  await playBegins(page, "pellet-eater");
  await page.getByRole("button", { name: "Left" }).dispatchEvent("click");
  const LEFT = 3;
  await expect.poll(() => variable(page, "heading", "pellet-eater")).toBe(LEFT);
});

test("the console fits, with tables that don't wrap", async ({ page }) => {
  await open(page);
  await page.getByRole("button", { name: "Console" }).click();
  const shown = page.locator(".xterm-rows");
  await expect(shown).toContainText("Try:");
  await page.keyboard.type("hot | head 5");
  await page.keyboard.press("Enter");
  await expect(shown).toContainText("percent");
  expect(await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth)).toBeLessThanOrEqual(0);
  const top = (name: string) => page.getByRole("button", { name, exact: true }).evaluate((button) => button.getBoundingClientRect().top);
  // The header is two lines: what runs and About, then the views and this.
  expect(await top("About")).toBeLessThan(await top("Console"));
  await page.getByRole("button", { name: "Close" }).click();
  await expect(page.getByRole("region", { name: "Console" })).toBeHidden();
});

test.describe("typing at BASIC", () => {
  test("touching the screen brings up the keyboard, and what is typed arrives", async ({ page }) => {
    await openBasic(page);
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(375);
    await expect(page.getByRole("button", { name: "Fire", exact: true })).toBeHidden();
    await page.getByRole("application").tap();
    await expect(page.getByRole("textbox", { name: "Type on the C64" })).toBeFocused();
    await page.keyboard.type("PRINT 2+3");
    await page.keyboard.press("Backspace");
    await page.keyboard.type("2");
    await page.keyboard.press("Enter");
    await expect.poll(() => text(page)).toMatch(/PRINT 2\+2\n 4\n/);
  });

  test("the screen stays in view above the keyboard, with Run/Stop", async ({ page }) => {
    await openBasic(page);
    await page.getByRole("button", { name: "Keyboard" }).tap();
    // About what an iPhone or Android keyboard leaves on a phone this size.
    await page.setViewportSize({ width: 375, height: 400 });
    await expect(page.getByRole("application")).toBeInViewport({ ratio: 1 });
    await expect(page.getByRole("button", { name: "Run/Stop" })).toBeInViewport({ ratio: 1 });
    // The same button puts it away.
    await page.getByRole("button", { name: "Keyboard" }).tap();
    await expect(page.getByRole("textbox", { name: "Type on the C64" })).not.toBeFocused();
  });

  test("Run/Stop stops a program, and leaves the keyboard up", async ({ page }) => {
    await openBasic(page);
    await page.getByRole("application").tap();
    await page.keyboard.type("run");
    await page.keyboard.press("Enter");
    await mazeBegins(page);
    await page.getByRole("button", { name: "Run/Stop" }).tap();
    await expect.poll(() => text(page)).toContain("BREAK IN");
    await expect(page.getByRole("textbox", { name: "Type on the C64" })).toBeFocused();
  });

  test("the cursor keys move, by touch or by a screen reader's click", async ({ page }) => {
    await openBasic(page);
    const CURSOR_ROW = 0xd6;
    const row = () => page.evaluate((address) => window.c64.peek(address), CURSOR_ROW);
    const start = await row();
    await page.getByRole("button", { name: "Cursor up" }).tap();
    await expect.poll(row).toBe(start - 1);
    await page.getByRole("button", { name: "Cursor down" }).dispatchEvent("click");
    await expect.poll(row).toBe(start);
  });

  test("the joystick can be chosen instead", async ({ page }) => {
    await openBasic(page);
    await page.getByRole("radio", { name: "Joystick" }).tap();
    await expect(page.getByRole("button", { name: "Fire", exact: true })).toBeVisible();
    await expect(page.getByRole("button", { name: "Run/Stop" })).toBeHidden();
  });

  test("on its side, the keys are beside the screen", async ({ page }) => {
    await page.setViewportSize({ width: 812, height: 375 });
    await openBasic(page);
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(812);
    for (const name of ["Keyboard", "Run/Stop", "Cursor down"]) {
      await expect(page.getByRole("button", { name })).toBeInViewport({ ratio: 1 });
    }
    await expect(page.getByRole("application")).toBeInViewport({ ratio: 1 });
  });
});

test("a line of code can be chosen by touch, and pauses there", async ({ page }) => {
  await open(page, "split");
  const code = page.getByRole("region", { name: "Code", exact: true });
  await page.getByRole("button", { name: "Pause", exact: true }).tap();
  const line = code.getByRole("option").nth(5);
  const address = await line.getAttribute("data-line");
  await line.locator(".address").tap();
  await expect(line).toHaveAttribute("aria-selected", "true");
  const button = code.getByRole("button", { name: "Pause here" });
  expect((await button.boundingBox())!.height).toBeGreaterThanOrEqual(40);
  await button.tap();
  await expect(code.locator(`[role=option][data-line="${address}"]`)).toContainText("Breakpoint");
  await page.getByRole("tab", { name: "Breakpoints" }).tap();
  await expect(page.getByRole("region", { name: "Breakpoints" }).getByRole("listitem")).toHaveCount(1);
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(375);
});

test("the graph works by touch: a line, a breakpoint, a way out and its size", async ({ page }) => {
  await open(page, "inside");
  await page.getByRole("button", { name: "Pause", exact: true }).tap();
  await page.getByRole("tab", { name: "Graph", exact: true }).tap();
  const graph = page.getByRole("region", { name: "Graph", exact: true });
  await graph.getByLabel("Go to a routine").fill("move_raider");
  await graph.getByRole("button", { name: "Go", exact: true }).tap();
  const line = graph.getByRole("option").filter({ hasText: "BNE" }).first();
  await line.tap();
  await expect(line).toHaveAttribute("aria-selected", "true");
  await graph.getByRole("button", { name: "Pause here" }).tap();
  await expect(line).toContainText("Breakpoint");
  for (const name of ["Smaller", "Fit", "Larger"]) {
    const { width, height } = (await graph.getByRole("button", { name, exact: true }).boundingBox())!;
    expect(Math.min(width, height), name).toBeGreaterThanOrEqual(40);
  }
  const wide = async () => (await line.boundingBox())!.width;
  const before = await wide();
  await graph.getByRole("button", { name: "Larger", exact: true }).tap();
  expect(await wide()).toBeGreaterThan(before);
  await graph.getByRole("button", { name: "Fit", exact: true }).tap();
  await graph.getByRole("option", { name: "Leaves for dive" }).tap();
  await expect(graph.getByRole("listbox")).toHaveAccessibleName(/^dive as blocks/);
  await graph.getByRole("button", { name: "Back to where you were" }).tap();
  await expect(graph.locator('[aria-selected="true"]')).toContainText("BNE");
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(375);
});

test("a variable can be changed by touch, and a jump followed", async ({ page }) => {
  await open(page, "inside", "pellet-eater");
  const variables = page.getByRole("region", { name: "Variables" });
  await page.getByRole("tab", { name: "Variables" }).tap();
  await variables.getByRole("searchbox").fill("lives");
  const value = variables.getByRole("button", { name: /^lives, 000A, is/ });
  expect((await value.boundingBox())!.height).toBeGreaterThanOrEqual(36);
  await value.tap();
  await page.keyboard.type("07");
  await page.keyboard.press("Enter");
  expect(await variable(page, "lives", "pellet-eater")).toBe(7);

  const code = page.getByRole("region", { name: "Code", exact: true });
  await code.getByLabel("Go to a line").fill("start");
  await code.getByRole("button", { name: "Go", exact: true }).tap();
  const jump = code.getByRole("option").filter({ hasText: "JSR" }).first();
  await jump.locator(".address").tap();
  const chosen = code.locator('[aria-selected="true"]');
  const name = (await chosen.locator(".names").textContent())!.slice("JSR ".length);
  await chosen.locator(".names").tap();
  await expect(chosen.locator(".label")).toHaveText(name);
  await code.getByRole("button", { name: "Back to where you were" }).tap();
  await expect(chosen).toContainText(`JSR ${name}`);
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(375);
});

test("the Explain button lets a tap explain, and holding a finger does too", async ({ page }) => {
  await open(page, "inside");
  await page.getByRole("button", { name: "Pause", exact: true }).tap();
  const flag = page.getByRole("list", { name: "Flags" }).getByRole("button", { name: "Zero" });
  const card = page.locator("[data-explanation]");
  const was = await flag.getAttribute("aria-pressed");
  const explain = page.getByRole("button", { name: "Explain", exact: true });
  await explain.tap();
  await flag.tap();
  await expect(card).toContainText("Answers one question");
  // It leaves what it is about in view, and the flag as it was.
  const [box, about] = [(await card.boundingBox())!, (await flag.boundingBox())!];
  expect(box.x >= 0 && box.x + box.width <= 376).toBe(true);
  expect(box.y >= about.y + about.height || box.y + box.height <= about.y).toBe(true);
  expect(await flag.getAttribute("aria-pressed")).toBe(was);
  await card.getByRole("button", { name: "Close" }).tap();

  // After that, a tap does what it did.
  await explain.scrollIntoViewIfNeeded();
  await explain.tap();
  await flag.tap();
  await expect(flag).not.toHaveAttribute("aria-pressed", was!);
  await expect(card).toHaveCount(0);

  // Holding a finger there.
  const now = await flag.getAttribute("aria-pressed");
  const place = (await flag.boundingBox())!;
  const at = { clientX: place.x + place.width / 2, clientY: place.y + place.height / 2, pointerType: "touch", isPrimary: true, bubbles: true };
  await flag.dispatchEvent("pointerdown", at);
  await expect(card).toBeVisible();
  await flag.dispatchEvent("pointerup", at);
  await flag.dispatchEvent("click", { bubbles: true, cancelable: true });
  expect(await flag.getAttribute("aria-pressed")).toBe(now);
  await expect(card).toBeVisible();
});
