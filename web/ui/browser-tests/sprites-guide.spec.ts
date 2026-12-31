// Follows docs/sprites.md step by step. If this fails, change that too.
import { expect, test } from "@playwright/test";
import { openBasic, text } from "./helpers";

test("the guide's sprite can be made and watched as it says", async ({ page }) => {
  test.setTimeout(240_000);
  await openBasic(page, "inside");
  const sprites = page.getByRole("region", { name: "Sprites" });
  const line = page.getByRole("region", { name: "Line", exact: true });
  const strip = page.getByRole("slider", { name: "Cycle of the line" });
  const speed = page.getByRole("slider", { name: "Speed" });
  const press = (name: string) => page.getByRole("button", { name, exact: true }).click();
  /** Type each line, and wait for BASIC to be ready again. */
  const type = async (...lines: string[]) => {
    await page.getByRole("application").focus();
    for (const line of lines) {
      await page.keyboard.type(line, { delay: 30 });
      await page.keyboard.press("Enter");
      // Long lines go over two rows, so leave out all the spaces.
      const shown = async () => (await text(page)).replace(/\s/g, "");
      // Until it has read the line, the last READY is still at the end.
      await expect.poll(async () => (await shown()).endsWith(`${line.replace(/\s/g, "").toUpperCase()}READY.`), { message: line }).toBe(true);
    }
  };
  /** Slow down, wait for the beam to be partway down the sprites, and pause. */
  const stopPartway = async () => {
    await speed.focus();
    await page.keyboard.press("Home");
    // Its steps are fine enough to stop close to 1,000.
    for (let i = 0; i < 100 && Number(await speed.inputValue()) < 50; i++) await page.keyboard.press("ArrowRight");
    await expect(speed).toHaveAttribute("aria-valuetext", /^(9\d\d|1,[01]\d\d) cycles a second$/);
    // The beam is out of sight for part of every line. Looking once a second, as toBeVisible
    // does, can find it there each time, so look whenever the page is drawn.
    await page.waitForFunction(() => !document.querySelector<HTMLElement>(".beam")!.hidden, undefined, { timeout: 10_000 });
    // The sprites go down to line 120. A slow computer can press Pause too late for that,
    // so do as the guide says: resume, and wait for the beam to come around.
    await expect(async () => {
      const resume = page.getByRole("button", { name: "Resume", exact: true });
      if (await resume.isVisible()) await resume.click();
      await page.waitForFunction(() => window.c64.vic.line >= 102 && window.c64.vic.line < 109, undefined, { timeout: 40_000 });
      await press("Pause");
      expect(await page.evaluate(() => window.c64.vic.line)).toBeLessThan(117);
    }).toPass({ timeout: 100_000 });
  };

  // Make one
  await type("new", "for i=832 to 894:poke i,255:next", "poke 2040,13", "poke 53248,100:poke 53249,100", "poke 53287,7", "poke 53269,1");

  // Look at it
  await page.getByRole("tab", { name: "Sprites" }).click();
  await expect(sprites).toContainText("1 on, seen once in this picture");
  await sprites.getByRole("button", { name: "Sprite 0, on" }).click();
  await expect(page.locator(".outline")).toBeVisible();
  for (const words of ["x 100, y 100", "Yellow", "Memory at 0340"]) await expect(sprites).toContainText(words);
  await sprites.getByLabel("x", { exact: true }).fill("200");
  await press("Frame");
  await press("Frame");
  await expect(sprites).toContainText("x 200, y 100");
  await press("Resume");

  // Stop in the middle of it
  await stopPartway();
  await page.getByRole("tab", { name: "Line", exact: true }).click();
  await expect(line).toContainText("pale: not reached yet");

  // Go through one line
  const at = async (cycle: number, ...words: (string | RegExp)[]) => {
    await strip.focus();
    await page.keyboard.press("Home");
    for (let i = 1; i < cycle; i++) await page.keyboard.press("ArrowRight");
    await expect(line).toContainText(`cycle ${cycle} of 63`);
    for (const each of words) await expect(line).toContainText(each);
  };
  await at(11, "doesn't forget");
  await at(16, "Reads 8 dots of the picture");
  // It may be in the middle of writing, and finishes that first.
  await at(55, /The chip needs the bus for sprite 0\. It asks three cycles early|Has been asked to wait, but may finish writing first/);
  await at(58, "Reads where sprite 0's shape is, from 07F8", "Reads 8 dots of sprite 0");
  await at(59, /First half Reads 8 dots of sprite 0.*Second half Reads 8 dots of sprite 0/);
  await at(60, /Processor (Reads|Writes|Runs)/);

  // Watch it happen
  await line.getByRole("button", { name: "Follow" }).click();
  for (let i = 0; i < 63 && !(await line.innerText()).includes("cycle 54 of 63"); i++) await press("Cycle");
  await expect(line).toContainText("cycle 54 of 63");
  const next = page.getByRole("region", { name: "What happens next" });
  const place = () => page.evaluate(() => window.c64.cpu.pc);
  const places: number[] = [];
  for (let cycle = 55; cycle <= 59; cycle++) {
    await press("Cycle");
    places.push(await place());
  }
  await expect(next).toContainText("waiting for sprite 0");
  // It may only have finished writing on the first of them.
  expect(new Set(places.slice(2)).size).toBe(1);
  await press("Cycle");
  await expect(next).not.toContainText("waiting for");

  // Then try all eight
  await speed.focus();
  await page.keyboard.press("End");
  await press("Resume");
  await type(
    "for i=0 to 7:poke 2040+i,13:next",
    "for i=0 to 7:poke 53248+2*i,30+30*i:next",
    "for i=0 to 7:poke 53249+2*i,100:next",
    "poke 53269,255",
  );
  await stopPartway();
  const cycles = await page.evaluate(() => window.c64.vic.line_cycles.map(({ asked_to_wait, waited }, index) => ({ cycle: index + 1, asked_to_wait, waited })));
  const around = cycles.filter(({ cycle }) => cycle <= 10 || cycle >= 55);
  expect(around.filter((it) => it.asked_to_wait)).toHaveLength(19);
  // It may have been in the middle of writing.
  for (const { cycle, waited } of around) if (![55, 56, 57].includes(cycle)) expect(waited, `cycle ${cycle}`).toBe(true);
});

test("the guide's twelve koi are six sprites, as it says", async ({ page }) => {
  await page.goto("./#view=split&program=koi-pond");
  const sprites = page.getByRole("region", { name: "Sprites", exact: true });
  await page.getByRole("tab", { name: "Sprites", exact: true }).click();
  await sprites.getByRole("button", { name: "Sprite 2, on, seen 2 times" }).click();
  await expect(page.locator(".outline")).toHaveCount(2);
  for (const words of ["time 1 of 2", "time 2 of 2", "Behind the picture", "What the program has set now"]) {
    await expect(sprites).toContainText(words);
  }

  await page.getByRole("button", { name: "Console" }).click();
  const shown = page.locator(".xterm-rows");
  await expect(shown).toContainText("break change_koi");
  await page.keyboard.type("break change_koi");
  await page.keyboard.press("Enter");
  await expect(shown).toContainText(/Paused at [0-9A-F]{4} \(change_koi\)/, { timeout: 20_000 });
  expect(await page.evaluate(() => window.c64.vic.line)).toBe(190);
});
