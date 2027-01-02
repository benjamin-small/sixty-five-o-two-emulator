import { expect, type Page, test } from "@playwright/test";
import { open, why } from "./helpers";
import { com, openPc, run, SAVER } from "./pc-helpers";

const region = (page: Page, name: string) => page.getByRole("region", { name, exact: true });
const button = (page: Page, name: string) => page.getByRole("button", { name, exact: true });
const line = (page: Page, address: string) => region(page, "Code").getByRole("option").filter({ hasText: address });

/** Puts AX in memory, for ever: MOV [0200],AX; JMP back. */
const KEEPS_AX = com("KEEP.COM", 0xa3, 0x00, 0x02, 0xeb, 0xfb);

/** Opens a file that isn't there, for ever. */
const OPENER = com(
  "OPENER.COM",
  0xb8, 0x00, 0x3d, 0xba, 0x0a, 0x01, 0xcd, 0x21, 0xeb, 0xf6, // MOV AX,3D00; MOV DX,010A; INT 21; JMP back
  "LEVEL1.DAT\0",
);

/** Open the page inside a program, and pause it. */
async function inside(page: Page, file: ReturnType<typeof com>) {
  await open(page, "inside");
  await run(page, file);
  await button(page, "Pause").click();
  await expect(button(page, "Resume")).toBeVisible();
}

test("code reads as segment and offset, and either way to write an address leads there", async ({ page }) => {
  await inside(page, KEEPS_AX);
  await expect(line(page, "0742:0100")).toContainText("MOV [0200],AX");
  await expect(line(page, "0742:0103")).toContainText("JMP 0100");
  const box = region(page, "Code").getByRole("combobox");
  for (const address of ["$7520", "0742:0100"]) {
    await box.fill("F000:0000");
    await box.press("Enter");
    await expect(line(page, "F000:0000")).toBeInViewport();
    // The processor isn't here, so no line is the one that runs next.
    await expect(region(page, "Code").locator(".now")).toHaveCount(0);
    await box.fill(address);
    await box.press("Enter");
    await expect(line(page, "0742:0100")).toHaveAttribute("aria-selected", "true");
    await expect(line(page, "0742:0100")).toBeInViewport();
  }
  // The bytes there have another name, and the code keeps to the one that was typed.
  await box.fill("0752:0100");
  await box.press("Enter");
  await expect(line(page, "0752:0100")).toBeInViewport();
  await expect(line(page, "0742:0200")).toHaveCount(0);
  await box.fill("$200000");
  await box.press("Enter");
  await expect(region(page, "Code").getByRole("alert")).toContainText("No program for 16 bits can run there");
  await expect(line(page, "0752:0100")).toBeInViewport();
  await box.fill("nowhere");
  await box.press("Enter");
  await expect(region(page, "Code").getByRole("alert")).toContainText("Type an address such as 0742:0100");
});

test("offers names and comments only where there are any", async ({ page }) => {
  await page.goto("#view=inside");
  await button(page, "Pause").click();
  const pencil = page.getByRole("button", { name: /^Name / });
  await expect(pencil).toHaveCount(2); // in the code and in memory
  await pencil.first().click();
  const dialog = page.getByRole("dialog", { name: /^Name or comment/ });
  await expect(dialog).toBeVisible();
  // A DOS program that is dropped on the page takes its place.
  const data = await page.evaluateHandle((bytes) => {
    const data = new DataTransfer();
    data.items.add(new File([Uint8Array.from(bytes)], "KEEP.COM"));
    return data;
  }, [0xa3, 0x00, 0x02, 0xeb, 0xfb]);
  await page.dispatchEvent("body", "drop", { dataTransfer: data });
  await expect(region(page, "Requests")).toBeVisible();
  await expect(dialog).toBeHidden();
  await expect(pencil).toHaveCount(0);
});

test("a program goes on with a register that someone changed", async ({ page }) => {
  await inside(page, KEEPS_AX);
  await page.getByRole("button", { name: /^EAX is/ }).click();
  await page.getByLabel("New value for EAX").fill("12345678");
  await page.keyboard.press("Enter");
  await expect(page.getByRole("button", { name: "EAX is 12345678. Change it" })).toBeVisible();
  await button(page, "Resume").click();
  await expect.poll(() => page.evaluate(() => window.pc.peek(0x7620) + 256 * window.pc.peek(0x7621))).toBe(0x5678);
});

test("going back undoes what a program wrote to a file", async ({ page }) => {
  await open(page, "inside");
  await run(page, SAVER);
  await page.getByRole("tab", { name: "Files" }).click();
  const saved = region(page, "Files").getByText("GAME.SAV");
  await expect(saved).toBeVisible();
  const before = await page.evaluate(() => window.pc.ticks);
  for (let back = 0; back < 40 && (await saved.isVisible()); back++) await button(page, "Back").click();
  await expect(saved).toBeHidden();
  expect(await page.evaluate(() => window.pc.ticks)).toBeLessThan(before);
  // And it can go the same way again.
  await button(page, "Resume").click();
  await expect(saved).toBeVisible();
});

test("lists what a program asked for, and stops before it asks again", async ({ page }) => {
  await inside(page, OPENER);
  const requests = region(page, "Requests");
  await expect(requests).toContainText("Asked DOS to open a file: LEVEL1.DAT, to read");
  // It may be just about to hear how that went.
  for (let step = 0; step < 5 && !/no such file/i.test(await requests.innerText()); step++) await button(page, "Instruction").click();
  await expect(requests).toContainText(/no such file/i);
  await requests.getByRole("button", { name: "0742:0106" }).first().click();
  await expect(line(page, "0742:0106")).toHaveAttribute("aria-selected", "true");
  const pause = requests.getByRole("button", { name: "Pause before DOS 3D (open a file)" }).first();
  await pause.click();
  await expect(pause).toHaveAttribute("aria-pressed", "true");
  await button(page, "Resume").click();
  await expect(why(page)).toContainText("Paused at 0742:0106 (in Program), before it asks DOS to open a file: LEVEL1.DAT, to read.");
  await expect(region(page, "What happens next")).toContainText("asks DOS to open a file");
  await page.getByRole("tab", { name: "Breakpoints" }).click();
  await expect(region(page, "Breakpoints")).toContainText("DOS 3D (open a file)");
});

test("pauses at a line, and when a byte changes", async ({ page }) => {
  await inside(page, KEEPS_AX);
  await line(page, "0742:0103").click();
  await button(page, "Pause here").click();
  await button(page, "Resume").click();
  await expect(why(page)).toContainText("Paused at 0742:0103 (in Program): JMP 0100");
  await button(page, "Pause here").click();
  await page.getByRole("tab", { name: "Breakpoints" }).click();
  await page.getByLabel("Address, or dos 3d to pause for").fill("ds:0200");
  await page.getByLabel("When to pause").selectOption("changed");
  await button(page, "Add").click();
  await page.evaluate(() => window.pc.setRegister("ax", 0x1234));
  await button(page, "Resume").click();
  await expect(why(page)).toContainText(/Paused: 0742:0200 changed from .. to 34 by MOV \[0200\],AX, at 0742:0100/);
});

// If this fails, so will someone who follows docs/dos.md.
test("the guide's steps lead to why a boat turns", async ({ page }) => {
  // The game has to run for a while, twice. On a slow computer that takes much longer.
  test.setTimeout(120_000);
  await openPc(page);
  await button(page, "Inside").click();
  await page.getByRole("tab", { name: "Breakpoints" }).click();
  await page.getByLabel("Address, or dos 3d to pause for").fill("0836:15BA");
  await page.getByLabel("When to pause").selectOption("changed");
  await button(page, "Add").click();
  await button(page, "Restart").click();
  await expect(why(page)).toHaveText("Paused: 0836:15BA changed from 00 to 4B by MOV WORD [SI+000A],004B, at 0752:07AD.", { timeout: 50_000 });
  await expect(region(page, "Breakpoints")).toContainText("0836:15BA");

  const next = region(page, "What happens next");
  await button(page, "Back").click();
  await expect(next).toContainText("MOV WORD [SI+000A],004B");
  await button(page, "Back").click();
  await expect(next).toContainText("JAE 07B2");
  await expect(next).toContainText("carries on below, as CF = 1");
  await line(page, "0752:07A8").click();
  await page.keyboard.press("Enter");
  await expect(line(page, "0752:0564")).toHaveAttribute("aria-selected", "true");
  await expect(line(page, "0752:0564")).toContainText("PUSH BX");

  const bytes = region(page, "Bytes");
  await page.getByRole("tab", { name: "Memory" }).click();
  const to = bytes.getByLabel("Go to a byte, by address");
  await to.fill("0752:07AB");
  await to.press("Enter");
  await bytes.getByRole("gridcell", { name: "0752:07AB is 73" }).click();
  await page.keyboard.type("EB");
  await page.keyboard.press("Enter");
  await expect(next).toContainText("JMP 07B2");
  await page.getByRole("tab", { name: "Breakpoints" }).click();
  await region(page, "Breakpoints").getByRole("button", { name: /^Remove/ }).click();
  await button(page, "Resume").click();
  // How many were lost, and how many got home.
  const count = (at: number) => page.evaluate((at) => window.pc.peek(at), 0x8360 + at);
  await expect.poll(() => count(0x164c), { timeout: 50_000 }).toBeGreaterThan(0);
  expect(await count(0x164a)).toBe(0);
});

test("how someone arranges a PC's panels changes nothing for a C64", async ({ page }) => {
  await open(page, "inside");
  const panels = () => page.getByRole("region").evaluateAll((all) => all.map((it) => it.getAttribute("aria-label")).sort());
  const tabs = () => page.getByRole("tab").allInnerTexts();
  const before = [await panels(), await tabs()];
  await openPc(page);
  await button(page, "Inside").click();
  await region(page, "Just ran").waitFor();
  await page.getByRole("button", { name: "Arrange Just ran" }).click();
  await page.getByRole("button", { name: "Fold", exact: true }).click();
  await expect(region(page, "Just ran")).toBeHidden();
  await page.getByRole("button", { name: /Choose what runs/ }).click();
  await page.getByRole("button", { name: /Turnip Patrol/ }).click();
  await expect(region(page, "Just ran")).toBeVisible();
  expect([await panels(), await tabs()]).toEqual(before);
  // It is as they left it.
  await page.getByRole("button", { name: /Choose what runs/ }).click();
  await page.getByRole("button", { name: /Keeper's Light/ }).click();
  await expect(region(page, "Registers")).toBeVisible();
  await expect(region(page, "Just ran")).toBeHidden();
});

test("the console works for whichever computer is on", async ({ page }) => {
  await open(page);
  const shown = page.getByRole("region", { name: "Console" }).locator(".xterm-rows");
  const type = async (text: string) => {
    await page.keyboard.type(text);
    await page.keyboard.press("Enter");
  };
  await button(page, "Console").click();
  await expect(shown).toContainText("This is the C64");
  await run(page, OPENER);
  await expect(shown).toContainText("Now running OPENER.COM");
  await page.locator(".xterm-screen").click();
  await type("mem 0742:010a 16");
  await expect(shown).toContainText("LEVEL1.DAT");
  await type("voices");
  await expect(shown).toContainText("The PC here has no sound yet.");
  await type("break dos 3d");
  await expect(shown).toContainText("before it asks DOS to open a file");
  await page.getByRole("button", { name: /Choose what runs/ }).click();
  await page.getByRole("button", { name: /Turnip Patrol/ }).click();
  await expect(shown).toContainText("Now running Turnip Patrol");
  await page.locator(".xterm-screen").click();
  await type("mem d020 1");
  await expect(shown).toContainText("d020".toUpperCase());
});

for (const [width, height] of [[1600, 1000], [1280, 800], [1024, 768]]) {
  test(`Split and Inside show a PC in a window of ${width} by ${height}, and nothing overflows`, async ({ page }) => {
    const problems: string[] = [];
    // Safari says so whenever a pane changes another, and it harms nothing.
    page.on("pageerror", ({ message }) => /ResizeObserver loop/.test(message) || problems.push(message));
    await page.setViewportSize({ width, height });
    await openPc(page);
    for (const view of ["Split", "Inside"]) {
      await button(page, view).click();
      await expect(region(page, "Code")).toBeInViewport();
      await expect(page.getByRole("application")).toBeInViewport({ ratio: 1 });
      const box = (await page.locator("canvas").boundingBox())!;
      expect(Math.abs(box.width / box.height - 4 / 3)).toBeLessThan(0.02);
      for (const name of await page.getByRole("tab").allInnerTexts()) await page.getByRole("tab", { name, exact: true }).click();
      expect(await page.evaluate(() => [document.documentElement.scrollWidth - innerWidth, document.documentElement.scrollHeight - innerHeight])).toEqual([0, 0]);
    }
    expect(problems).toEqual([]);
  });
}
