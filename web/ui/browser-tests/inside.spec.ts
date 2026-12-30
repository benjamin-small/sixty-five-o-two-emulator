import { expect, test, type Page } from "@playwright/test";
import { cycles, open, prg, variable, VIEWS, LETTERS, sizeWith } from "./helpers";

const hex = (value: number, digits: number) => value.toString(16).toUpperCase().padStart(digits, "0");
const register = (page: Page, name: string) => page.locator(`[data-register="${name}"]`);
const byte = (page: Page, address: string) => page.locator(`[data-address="${address}"]`);
const pause = (page: Page) => page.getByRole("button", { name: "Pause", exact: true }).click();
const press = (page: Page, name: string) => page.getByRole("button", { name, exact: true }).click();

/** Step a cycle into the next instruction, once the video chip lets it start. */
async function startInstruction(page: Page) {
  do await press(page, "Cycle");
  while ((await page.evaluate(() => window.c64.nextInstruction())) !== undefined);
}

const openTab = (page: Page, name: string) => page.getByRole("tab", { name, exact: true }).click();

async function goTo(page: Page, where: string) {
  await page.getByLabel("Go to a byte").fill(where);
  await page.keyboard.press("Enter");
}

test.describe("views", () => {
  test("switching keeps the same game running", async ({ page }) => {
    await open(page);
    const marked = await page.evaluate(() => {
      Object.assign(window, { first: window.c64 });
      return window.c64.cpu.cycles;
    });
    for (const name of ["Split", "Inside", "Play"]) {
      await press(page, name);
      await expect(page.getByRole("button", { name, exact: true })).toHaveAttribute("aria-pressed", "true");
      await expect(page).toHaveURL(new RegExp(`#view=${name.toLowerCase()}&program=turnip-patrol$`));
    }
    expect(await page.evaluate(() => (window as unknown as { first: unknown }).first === window.c64)).toBe(true);
    expect(await cycles(page)).toBeGreaterThan(marked);
    await expect(page.getByRole("button", { name: "Pause", exact: true })).toBeVisible();
  });

  test("switching while paused changes nothing, and still shows the picture and speed", async ({ page }) => {
    await open(page);
    // Let it run a little first, so that there is something to show.
    const opened = await cycles(page);
    await expect.poll(() => cycles(page)).toBeGreaterThan(opened + 100_000);
    await page.getByRole("slider", { name: "Speed" }).focus();
    await page.keyboard.press("Home");
    await pause(page);
    const before = await cycles(page);
    await press(page, "Inside");
    await expect(page.getByRole("slider", { name: "Speed" })).toHaveAttribute("aria-valuetext", "1 cycle a second");
    expect(await cycles(page)).toBe(before);
    const colors = await page.locator("canvas").evaluateAll((canvases) =>
      (canvases as HTMLCanvasElement[]).map((canvas) => {
        const { data } = canvas.getContext("2d")!.getImageData(0, 0, canvas.width, canvas.height);
        return new Set(new Uint32Array(data.buffer)).size;
      }),
    );
    for (const count of colors) expect(count).toBeGreaterThan(3);
  });

  test("an address brings back its view and program", async ({ page }) => {
    await page.goto("./#view=inside&program=pellet-eater");
    await expect(page.getByRole("region", { name: "Just ran" })).toBeVisible();
    await expect(page.getByRole("button", { name: /Now: ?Pellet Eater/ })).toBeVisible();
    await page.evaluate(() => (location.hash = "#view=split"));
    await expect(page.getByRole("region", { name: "Just ran" })).toBeHidden();
    await expect(page.getByRole("region", { name: "Used here" })).toBeVisible();
  });

  test("all three fit a laptop without scrolling sideways, and Split and Inside fill it", async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 800 });
    for (const view of VIEWS) {
      await open(page, view);
      for (const letters of LETTERS) {
        expect([view, letters, ...(await sizeWith(page, letters))]).toEqual([view, letters, 1280, 800]);
      }
    }
  });
});

test.describe("watching", () => {
  test("Split names the busiest routines, with their shares", async ({ page }) => {
    await open(page, "split", "pellet-eater");
    await page.getByRole("tab", { name: "Routines" }).click();
    await press(page, "Busiest first");
    const busiest = page.getByRole("region", { name: "Routines" }).getByRole("listitem");
    await expect(busiest.first()).toContainText(/^\s*[a-z_]+.*\d+%\s*$/);
    await expect(busiest.filter({ hasText: "draw_column" })).toBeVisible();
  });

  test("partway through an instruction, the code marks that one", async ({ page }) => {
    await open(page, "inside");
    await pause(page);
    await press(page, "Instruction");
    const at = await page.evaluate(() => window.c64.nextInstruction()!);
    await startInstruction(page);
    await expect(page.getByRole("region", { name: "Code" }).locator("[aria-current]")).toContainText(hex(at, 4));
  });

  test("the bus shows each cycle, and what comes next", async ({ page }) => {
    await open(page, "inside");
    await pause(page);
    await openTab(page, "Bus");
    const rows = page.getByRole("region", { name: "Bus", exact: true }).locator("tbody tr");
    const next = await page.evaluate(() => window.c64.nextAccess());
    await expect(rows.last()).toContainText(hex(next.address, 4));
    await press(page, "Cycle");
    const last = await page.evaluate(() => window.c64.recentCycles(1)[0]);
    await expect(rows.nth(-2)).toContainText(hex(last.address, 4));
    await expect(rows.nth(-2)).toContainText(hex(last.value, 2));
  });

  test("the stack shows what was pushed", async ({ page }) => {
    await open(page, "inside");
    await page.getByRole("button", { name: /Choose what runs/ }).click();
    // LDX #$FF / TXS / LDA #$5A / PHA / JMP to itself
    const file = prg("push.prg", 0x00, 0xc0, 0xa2, 0xff, 0x9a, 0xa9, 0x5a, 0x48, 0x4c, 0x06, 0xc0);
    await page.getByLabel("Open a .prg file").setInputFiles(file);
    await openTab(page, "Stack");
    const stack = page.getByRole("region", { name: "Stack" });
    await expect(stack).toContainText("1 byte,");
    await expect(stack.getByRole("listitem")).toHaveText(/01FF\s*5A/);
  });

  test("the map tells running, reading and writing apart, and picks a byte", async ({ page }) => {
    await open(page, "inside");
    await page.getByRole("button", { name: /Choose what runs/ }).click();
    // Read 5000 and write 6000, over and over, from 8000
    const file = prg("busy.prg", 0x00, 0x80, 0xad, 0x00, 0x50, 0x8d, 0x00, 0x60, 0x4c, 0x00, 0x80);
    await page.getByLabel("Open a .prg file").setInputFiles(file);
    await openTab(page, "Map");
    const map = page.getByRole("img", { name: "Which bytes of memory are being run, read and written" });
    await expect
      .poll(() =>
        map.locator("canvas").evaluate((canvas: HTMLCanvasElement) => {
          const context = canvas.getContext("2d")!;
          const strongest = (address: number) => {
            const [red, green, blue] = context.getImageData(address % canvas.width, Math.floor(address / canvas.width), 1, 1).data;
            return ["red", "green", "blue"][[red, green, blue].indexOf(Math.max(red, green, blue))];
          };
          return [0x8000, 0x5000, 0x6000].map(strongest);
        }),
      )
      .toEqual(["green", "blue", "red"]);
    // A click goes to the byte named under the pointer.
    const { width, height } = (await map.boundingBox())!;
    await map.hover({ position: { x: width * 0.6, y: height * 0.7 } });
    expect((await map.boundingBox())!.height).toBe(height);
    const named = page.getByRole("region", { name: "Memory map" }).getByText(/^[0-9A-F]{4}: /);
    const address = (await named.textContent())!.slice(0, 4);
    expect(parseInt(address, 16)).toBeGreaterThan(0xb000);
    expect(parseInt(address, 16)).toBeLessThan(0xb500);
    await map.click({ position: { x: width * 0.6, y: height * 0.7 } });
    await expect(byte(page, address)).toHaveAttribute("aria-selected", "true");
  });

  test("goes to an address or a name, and explains anything else", async ({ page }) => {
    await open(page, "inside", "pellet-eater");
    await goTo(page, "D020");
    await expect(byte(page, "D020")).toHaveAttribute("aria-selected", "true");
    await goTo(page, "lives");
    await expect(byte(page, "000A")).toHaveAttribute("aria-selected", "true");
    await goTo(page, "nowhere");
    await expect(page.getByRole("alert").filter({ hasText: "from 0 to FFFF" })).toBeVisible();
    await expect(byte(page, "000A")).toHaveAttribute("aria-selected", "true");
  });
});

test.describe("changing", () => {
  test("a changed register is what the next instruction uses", async ({ page }) => {
    await open(page, "inside");
    await pause(page);
    await page.evaluate(() => window.c64.writeRam(0xc000, new Uint8Array([0x86, 0x02]))); // STX $02
    await register(page, "PC").getByRole("button").click();
    await page.keyboard.type("C000");
    await page.keyboard.press("Enter");
    await register(page, "X").getByRole("button").click();
    await page.keyboard.type("10");
    await page.keyboard.press("Enter");
    await expect(register(page, "X")).toHaveText("10");
    await expect(register(page, "X").getByRole("button")).toBeFocused();
    await press(page, "Instruction");
    expect(await page.evaluate(() => window.c64.peek(2))).toBe(0x10);
  });

  test("starting a change pauses, and XYZ changes nothing but says what will do", async ({ page }) => {
    await open(page, "inside", "pellet-eater");
    await goTo(page, "lives");
    await byte(page, "000A").click();
    await expect(page.getByRole("button", { name: "Resume" })).toBeVisible();
    const before = await variable(page, "lives", "pellet-eater");
    const box = page.getByLabel("New value for 000A");
    await box.fill("XYZ");
    await page.keyboard.press("Enter");
    await expect(page.getByRole("alert").filter({ hasText: "0 to 9 and A to F" })).toBeVisible();
    expect(await variable(page, "lives", "pellet-eater")).toBe(before);
    await box.fill("9");
    await page.keyboard.press("Enter");
    expect(await variable(page, "lives", "pellet-eater")).toBe(9);
    await expect(byte(page, "000A")).toHaveText("09");
  });

  test("Escape keeps the old value", async ({ page }) => {
    await open(page, "inside");
    await pause(page);
    const before = await register(page, "A").textContent();
    await register(page, "A").getByRole("button").click();
    await page.keyboard.type("77");
    await page.keyboard.press("Escape");
    await expect(register(page, "A")).toHaveText(before!.trim());
  });

  test("a flag flips when clicked", async ({ page }) => {
    await open(page, "split");
    await pause(page);
    const carry = page.getByRole("button", { name: "Carry" });
    const before = await page.evaluate(() => window.c64.cpu.flags.carry);
    await carry.click();
    expect(await page.evaluate(() => window.c64.cpu.flags.carry)).toBe(!before);
    await expect(carry).toHaveAttribute("aria-pressed", String(!before));
  });

  test("a number that is too long is refused, not cut short", async ({ page }) => {
    await open(page, "inside");
    await goTo(page, "C000");
    await page.evaluate(() => window.c64.poke(0xc000, 0x55));
    await byte(page, "C000").click();
    // Typed or pasted, as fill() would get around a limit on length
    await page.keyboard.insertText("0x123");
    await page.keyboard.press("Enter");
    await expect(page.getByRole("alert").filter({ hasText: "up to FF" })).toBeVisible();
    expect(await page.evaluate(() => window.c64.peek(0xc000))).toBe(0x55);
  });

  test("confirming PC as it was lets the instruction finish", async ({ page }) => {
    await open(page, "inside");
    await pause(page);
    await page.evaluate(() => {
      window.c64.writeRam(0xc000, new Uint8Array([0xa9, 0x42])); // LDA #$42
      window.c64.jumpTo(0xc000);
    });
    await startInstruction(page);
    await expect(register(page, "PC")).toHaveText("C001");
    await register(page, "PC").getByRole("button").click();
    await page.keyboard.press("Enter");
    await press(page, "Instruction");
    await expect(register(page, "A")).toHaveText("42");
    await expect(register(page, "PC")).toHaveText("C002");
  });

  test("one digit typed straight onto a byte is kept when tabbing away", async ({ page }) => {
    await open(page, "inside");
    await page.evaluate(() => window.c64.poke(0xc000, 0x27));
    await goTo(page, "C000");
    await byte(page, "C000").focus();
    await page.keyboard.press("a");
    // Backwards, as this can be the last stop on the page, and a test's Firefox
    // has no toolbar to go on to.
    await page.keyboard.press("Shift+Tab");
    expect(await page.evaluate(() => window.c64.peek(0xc000))).toBe(0x0a);
  });

  test("what a byte accepts can be read, even on the last line", async ({ page }) => {
    await open(page, "inside");
    await page.locator("[data-address]").last().click();
    await page.keyboard.type("xy");
    await page.keyboard.press("Enter");
    const rule = page.getByRole("alert").filter({ hasText: "0 to 9 and A to F" });
    await expect(rule).toBeInViewport({ ratio: 1 });
    // Nothing covers it or cuts it off.
    const onTop = await rule.evaluate((rule) => {
      const { left, right, top, bottom } = rule.getBoundingClientRect();
      return [[left + 12, top + 6], [right - 12, bottom - 6]].every(([x, y]) => rule.contains(document.elementFromPoint(x, y)));
    });
    expect(onTop).toBe(true);
  });

  test("the chosen byte stays in reach when the window gets smaller", async ({ page }) => {
    await page.setViewportSize({ width: 700, height: 800 });
    await open(page, "inside");
    await goTo(page, "043F");
    await goTo(page, "0438");
    await expect(byte(page, "0438")).toHaveAttribute("tabindex", "0");
    await page.setViewportSize({ width: 430, height: 800 });
    await expect(page.locator("[data-address]")).toHaveCount(32);
    await expect(byte(page, "0438")).toHaveAttribute("tabindex", "0");
  });

  test("bytes can be reached and changed with only a keyboard", async ({ page }) => {
    await open(page, "inside");
    await goTo(page, "C000");
    await page.getByLabel("Go to a byte").press("Tab");
    await page.keyboard.press("Tab");
    await expect(byte(page, "C000")).toBeFocused();
    await page.keyboard.press("ArrowRight");
    await page.keyboard.press("ArrowDown");
    const chosen = page.locator('[data-address][aria-selected="true"]');
    await expect(chosen).toBeFocused();
    const address = parseInt((await chosen.getAttribute("data-address"))!, 16);
    expect([0xc009, 0xc011]).toContain(address);
    await page.keyboard.type("4e");
    await page.keyboard.press("Enter");
    expect(await page.evaluate((address) => window.c64.peek(address), address)).toBe(0x4e);
    await expect(chosen).toBeFocused();
  });
});

test.describe("for everyone", () => {
  for (const view of VIEWS) {
    test(`${view}: every control has a name, and Tab goes through them all`, async ({ page, browserName }) => {
      await open(page, view);
      await pause(page);
      const controls = await page.evaluate(() => {
        const all = [...document.querySelectorAll<HTMLElement>("button:enabled, input, select, a, summary, [tabindex='0']")];
        return all
          .filter((control) => control.checkVisibility({ visibilityProperty: true }) && control.tabIndex >= 0)
          .map((control) => {
            const labels = (control as HTMLInputElement).labels;
            const name = control.getAttribute("aria-label") ?? control.textContent;
            return (name?.trim() || labels?.[0]?.textContent?.trim()) ?? "";
          });
      });
      expect(controls.filter((name) => !name)).toEqual([]);

      // Safari's Tab skips buttons unless someone turns that on.
      test.skip(browserName === "webkit", "Tab works differently here");
      await page.locator("button").first().focus();
      const visited = await page.evaluateHandle(() => new Set([document.activeElement]));
      for (let i = 1; i < controls.length; i++) {
        await page.keyboard.press("Tab");
        await visited.evaluate((visited) => visited.add(document.activeElement));
      }
      // The two radio buttons are one stop.
      expect(await visited.evaluate((visited) => visited.size)).toBeGreaterThanOrEqual(controls.length - 1);
    });

    test(`${view}: no large area flashes more than three times a second`, async ({ page }) => {
      await open(page, view);
      // The map is what could flash.
      if (view !== "play") await openTab(page, "Map");
      const flashes = await page.evaluate(async () => {
        const SECONDS = 3;
        const [ACROSS, DOWN] = [4, 2];
        // The first canvas is the game's own picture.
        const canvases = [...document.querySelectorAll("canvas")].slice(1);
        const copy = document.createElement("canvas");
        const context = copy.getContext("2d", { willReadFrequently: true })!;
        const areas = canvases.flatMap(() => Array.from({ length: ACROSS * DOWN }, () => ({ from: -1, way: 0, turns: 0 })));
        const linear = Float64Array.from({ length: 256 }, (_, part) => (part / 255) ** 2.2);
        const start = performance.now();
        while (performance.now() - start < SECONDS * 1000) {
          // Every picture that the page draws, so a slow computer misses none.
          await new Promise(requestAnimationFrame);
          canvases.forEach((canvas, index) => {
            const { width, height } = canvas;
            [copy.width, copy.height] = [width, height];
            context.fillStyle = getComputedStyle(canvas).backgroundColor;
            context.fillRect(0, 0, width, height);
            context.drawImage(canvas, 0, 0);
            const { data } = context.getImageData(0, 0, width, height);
            // Average every dot here. Shrinking the picture isn't the same, as
            // Firefox then looks at only a few of them.
            const lights = new Float64Array(ACROSS * DOWN);
            let at = 0;
            for (let y = 0; y < height; y++) {
              const row = Math.floor((y / height) * DOWN) * ACROSS;
              for (let x = 0; x < width; x++, at += 4) {
                lights[row + Math.floor((x / width) * ACROSS)] +=
                  0.2126 * linear[data[at]] + 0.7152 * linear[data[at + 1]] + 0.0722 * linear[data[at + 2]];
              }
            }
            for (let tile = 0; tile < ACROSS * DOWN; tile++) {
              const light = lights[tile] / ((width * height) / (ACROSS * DOWN));
              const area = areas[index * ACROSS * DOWN + tile];
              if (area.from < 0) area.from = light;
              // A tenth of full brightness is what counts as a change.
              const way = Math.abs(light - area.from) < 0.1 ? 0 : Math.sign(light - area.from);
              if (way === 0) continue;
              if (way !== area.way) area.turns++;
              area.way = way;
              area.from = light;
            }
          });
        }
        return areas.map(({ turns }) => turns / 2 / SECONDS);
      });
      expect(flashes.length).toBeGreaterThan(0);
      expect(Math.max(...flashes)).toBeLessThanOrEqual(3);
    });
  }

  test("panels with a lot to read change at most four times a second", async ({ page }) => {
    await open(page, "inside");
    expect(await updates(page, ["Code", "Source", "Just ran", "Used here", "Bytes", "Stack", "All of memory"])).toBeLessThanOrEqual(13);
  });

  test.describe("with less motion asked for", () => {
    test.use({ contextOptions: { reducedMotion: "reduce" } });

    for (const view of VIEWS) {
      test(`${view}: panels change at most twice a second`, async ({ page }) => {
        await open(page, view);
        await page.waitForTimeout(600);
        const changes = await updates(page, ["Processor", "Registers", "Status", "What happens next", "All of memory", "Code", "Just ran", "Stack", "Routines", "Used here", "Bytes"]);
        expect(changes).toBeGreaterThan(0);
        expect(changes).toBeLessThanOrEqual(7);
      });
    }
  });
});

/** The most times any of these panels changed in three seconds. */
function updates(page: Page, names: string[]) {
  return page.evaluate(async (names) => {
    const counts = names.map((name) => {
      const count = { updates: 0 };
      const panel = document.querySelector(`section[aria-label="${name}"]`);
      // Everything changed in one update arrives together.
      const observer = new MutationObserver(() => count.updates++);
      if (panel) observer.observe(panel, { subtree: true, characterData: true, childList: true, attributes: true });
      return count;
    });
    await new Promise((done) => setTimeout(done, 3000));
    return Math.max(...counts.map(({ updates }) => updates));
  }, names);
}
