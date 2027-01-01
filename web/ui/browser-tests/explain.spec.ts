import { expect, type Page, test } from "@playwright/test";
import { open, openBasic, prg, VIEWS } from "./helpers";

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
  // Not every line it stops at is an instruction. Turning it again starts the wait again, so leave time for a slow computer.
  await expect(async () => {
    await page.mouse.wheel(0, 20);
    await expect(passing(page)).toBeVisible({ timeout: 2000 });
  }).toPass({ timeout: 20_000 });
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

test("after something scrolled by itself, moving on the same thing explains it", async ({ page }) => {
  await paused(page);
  const { x, y, width, height } = (await flag(page, "Zero").boundingBox())!;
  await page.mouse.move(x + width / 3, y + height / 2);
  // As when a pane finds its size, or a program goes on. It may be about something else now, so the wait is over.
  await page.evaluate(() => document.dispatchEvent(new Event("scroll")));
  await page.waitForTimeout(900);
  await expect(passing(page)).toHaveCount(0);
  await page.mouse.move(x + width / 2, y + height / 2);
  await expect(passing(page)).toContainText("was it zero?");
});

test("cards stay in the window with text twice as large, and in high contrast", async ({ page }) => {
  await page.emulateMedia({ forcedColors: "active" });
  await paused(page);
  await page.addStyleTag({ content: "html { font-size: 200% !important }" });
  const { width, height } = page.viewportSize()!;
  for (const name of ["Zero", "Negative"]) {
    await flag(page, name).scrollIntoViewIfNeeded();
    // Browsers say that something scrolled in their next picture, and that ends resting on it.
    await page.evaluate(() => new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve))));
    await flag(page, name).hover();
    await expect(passing(page)).toBeVisible();
    const card = (await passing(page).boundingBox())!;
    expect(card.x >= 0 && card.y >= 0 && card.x + card.width <= width + 1 && card.y + card.height <= height + 1).toBe(true);
    await page.keyboard.press("Escape");
  }
});

test("resting on something before the entries have arrived explains it once they do", async ({ page }) => {
  let arrive = () => {};
  const arrived = new Promise<void>((resolve) => (arrive = resolve));
  await page.route(/\/flags-[^/]*\.js/, async (route) => {
    await arrived;
    await route.continue();
  });
  await paused(page);
  await flag(page, "Zero").hover();
  await page.waitForTimeout(700);
  await expect(passing(page)).toHaveCount(0);
  arrive();
  await expect(passing(page)).toContainText("was it zero?");
});

test("if the entries can't be fetched, asking for one says so", async ({ page }) => {
  await page.route(/\/(flags|registers|ideas|modes|instructions|undocumented|memory|c64-memory|c64-video|c64-sound|c64-timers|nes-memory|nes-video|nes-sound|boards|debugger)-[^/]*\.js/, (route) => route.abort());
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

const lookUp = (page: Page) => pane(page, "Look up");

test("everything can be looked up, by word or by address, and a click opens it", async ({ page }) => {
  await paused(page);
  await page.getByRole("tab", { name: "Look up" }).click();
  const list = lookUp(page);
  await expect(list).toContainText(/3\d\d entries/);
  await expect(list.getByRole("heading", { name: "Instructions", exact: true })).toBeVisible();
  const box = list.getByRole("searchbox");
  await box.fill("carry");
  await expect(list.getByRole("listitem").first()).toContainText("the carry flag");
  await expect(list.getByRole("listitem").filter({ hasText: "ADC" })).toHaveCount(1);
  await list.getByRole("listitem").first().click();
  await expect(kept(page).getByRole("heading").first()).toContainText("the carry flag");
  await kept(page).getByRole("button", { name: "Close" }).click();

  await box.fill("$d011");
  await box.press("Enter");
  await expect(kept(page).getByRole("heading").first()).toContainText("Screen control");
  await expect(kept(page)).toContainText("D011 reads");
  await page.keyboard.press("Escape");
  await expect(kept(page)).toHaveCount(0);

  // An address is about that very byte.
  await box.fill("$0400");
  await box.press("Enter");
  await expect(kept(page).getByRole("heading").first()).toContainText("Screen memory");
  await expect(kept(page)).toContainText("0400 holds");
  // And the box is ready for the next.
  await page.keyboard.press("Escape");
  await expect(box).toBeFocused();

  await box.fill("zebra");
  await expect(list).toContainText('Nothing says "zebra"');
});

test("the list works with only a keyboard, and gives focus back", async ({ page }) => {
  await paused(page);
  await page.getByRole("tab", { name: "Look up" }).click();
  const box = lookUp(page).getByRole("searchbox");
  await box.fill("pointer");
  await box.press("ArrowDown");
  const first = lookUp(page).getByRole("listitem").first().getByRole("button");
  await expect(first).toBeFocused();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("ArrowUp");
  await expect(first).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(kept(page)).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(first).toBeFocused();
  await page.keyboard.press("ArrowUp");
  await expect(box).toBeFocused();
});

test("a cartridge explains its board, its banks and what a store tells it", async ({ page }) => {
  await open(page, "inside", "deep-roots");
  await press(page, "Pause");
  const cartridge = pane(page, "Cartridge");
  await cartridge.locator("[data-explain=board]").hover();
  await expect(passing(page).getByRole("heading").first()).toContainText("MMC1");
  await expect(passing(page)).toContainText(/Has heard \d of the 5 bits/);
  await page.keyboard.press("Escape");
  await cartridge.locator("[data-start]").first().hover();
  await expect(passing(page)).toContainText(/The processor sees bank \d of 0 to 7 at 8000/);
  await page.keyboard.press("Escape");

  // STA $E000
  await page.evaluate(() => {
    [0x8d, 0x00, 0xe0].forEach((byte, index) => window.nes.poke(0x300 + index, byte));
    window.nes.jumpTo(0x300);
  });
  await expect(code(page).locator("[aria-current]")).toContainText("STA $E000");
  await code(page).locator("[aria-current] [data-explain=operand]").first().hover();
  await expect(passing(page).getByRole("heading").first()).toContainText("which program");
  await expect(passing(page).getByRole("table")).toContainText("Now");
});

test("words that only explain can be reached and opened by keyboard", async ({ page }) => {
  await open(page, "inside", "deep-roots");
  await press(page, "Pause");
  /** Open it, and come back to it. */
  const ask = async (name: string | RegExp, within: string, says: string, key: string) => {
    const button = pane(page, within).getByRole("button", { name });
    await button.focus();
    await page.keyboard.press(key);
    await expect(kept(page).getByRole("heading").first()).toContainText(says);
    await page.keyboard.press("Escape");
    await expect(button).toBeFocused();
  };
  await ask("MMC1 board", "Cartridge", "MMC1", "?");
  await ask("MMC1 board", "Cartridge", "MMC1", "Enter");
  await ask(/^Program ROM, /, "Cartridge", "The cartridge's program", "Enter");
  await page.getByRole("tab", { name: "Tiles" }).click();
  await ask(/Faint ones/, "Tiles", "Shapes", "Enter");

  // The key to the strip is one stop, and the arrow keys go along it.
  const all = pane(page, "All of memory");
  await all.getByRole("button", { name: "About Code", exact: true }).focus();
  for (const _ of [1, 2, 3]) await page.keyboard.press("ArrowRight");
  await expect(all.getByRole("button", { name: "About Stack", exact: true })).toBeFocused();
  await expect(all.locator("button[tabindex='0']")).toHaveCount(1);
  await ask("About Stack", "All of memory", "The stack", "?");
});

test("every byte and the key to all of memory explain themselves", async ({ page }) => {
  await paused(page);
  await page.getByRole("tab", { name: "Memory" }).click();
  await pane(page, "Bytes").getByRole("gridcell").first().hover();
  await expect(passing(page)).toContainText("Screen memory");
  await page.keyboard.press("Escape");
  await pane(page, "All of memory").getByText("Stack", { exact: true }).hover();
  await expect(passing(page).getByRole("heading").first()).toContainText("The stack");
});

test("a store in the sound chip's volume says what it was set to", async ({ page }) => {
  await paused(page);
  await page.evaluate(() => {
    [0x8d, 0x18, 0xd4].forEach((byte, index) => window.c64.poke(0x0300 + index, byte));
    window.c64.busWrite(0xd418, 0x1f);
    window.c64.jumpTo(0x0300);
  });
  const store = code(page).locator("[aria-current]");
  await expect(store).toContainText("D418");
  await store.locator("[data-explain=operand]").first().hover();
  await expect(passing(page).getByRole("heading").first()).toContainText("Volume");
  await expect(passing(page)).toContainText("D418 was set to 1F");
});

test("the panels about a C64's chips explain what they show", async ({ page }) => {
  await paused(page);
  const ask = async (tab: string, name: string, says: string) => {
    await page.getByRole("tab", { name: tab, exact: true }).click();
    await pane(page, tab).getByRole("button", { name, exact: true }).first().click();
    await expect(kept(page).getByRole("heading").first()).toContainText(says);
    await page.keyboard.press("Escape");
    await expect(kept(page)).toHaveCount(0);
  };
  await ask("Chips", "Timer chip 2", "CIA 2");
  await ask("Chips", "Border", "The border's color");
  await ask("Sound", "Voice 1", "Voice");
  await ask("Sound", "Filter", "Filter");
  await ask("Line", "Processor", "Bad line");
  await ask("Sprites", "sprite", "Sprite");

  // A click on a write goes to its instruction, and resting on it explains the register.
  await page.getByRole("tab", { name: "Sound", exact: true }).click();
  const write = pane(page, "Sound").locator("ol button").first();
  const address = (await write.locator(".written").textContent())!.slice(0, 4);
  await write.scrollIntoViewIfNeeded();
  await page.waitForTimeout(200);
  await write.hover();
  await expect(passing(page)).toContainText(`${address} `);
  await page.keyboard.press("Escape");

  // Where a sprite is, with the keyboard, for that sprite alone.
  await page.getByRole("tab", { name: "Sprites", exact: true }).click();
  await pane(page, "Sprites").getByRole("button", { name: /^Sprite 3,/ }).click();
  await pane(page, "Sprites").getByLabel("On", { exact: true }).focus();
  await page.keyboard.press("?");
  await expect(kept(page).getByRole("heading").first()).toContainText("Sprites, on or off");
  await page.keyboard.press("Escape");
  const across = pane(page, "Sprites").getByRole("spinbutton", { name: "x" });
  await across.scrollIntoViewIfNeeded();
  await page.waitForTimeout(200);
  await across.hover();
  await expect(passing(page)).toContainText("D006 reads");
});

test("the panels about an NES's chips explain what they show, by keyboard too", async ({ page }) => {
  await open(page, "inside", "night-train");
  await press(page, "Pause");
  const ask = async (tab: string, name: string | RegExp, says: string, within?: string) => {
    await page.getByRole("tab", { name: tab, exact: true }).click();
    const place = within ? pane(page, tab).getByRole("listitem", { name: within, exact: true }) : pane(page, tab);
    const button = place.getByRole("button", { name, exact: true }).first();
    await button.focus();
    await page.keyboard.press("Enter");
    await expect(kept(page).getByRole("heading").first()).toContainText(says);
    await page.keyboard.press("Escape");
    await expect(button).toBeFocused();
  };
  await ask("Chips", "Shows", "What to show");
  await ask("Chips", "Triangle", "Triangle");
  await ask("Chips", "Board", "MMC3");
  await ask("Chips", "Held", "The controllers");
  await ask("Sound", "Noise", "Noise");
  await ask("Sound", "About its wave", "A pulse's shape and volume", "Pulse 2");
  await ask("Sound", "About its wave", "The noise's speed", "Noise");
  await ask("Tiles", "Background", "Background");
  await ask("Tiles", "colors", "Colors");

  // Where there is room, the bars for how loud a voice is too. It is still paused.
  await open(page, "split", "night-train");
  await ask("Sound", "About its volume", "The noise's volume", "Noise");
  const bar = await pane(page, "Sound").locator(".volume i").first().boundingBox();
  expect(bar!.height).toBeGreaterThan(8);

  // Both pulses have such a register, and the card is about the one of this voice.
  await page.getByRole("tab", { name: "Sound", exact: true }).click();
  const wave = pane(page, "Sound").getByRole("listitem", { name: "Pulse 2", exact: true }).getByRole("button", { name: "About its wave" });
  await wave.scrollIntoViewIfNeeded();
  await page.waitForTimeout(200);
  await wave.hover();
  await expect(passing(page)).toContainText("4004 was set to");
});

test("everything about a C64's sound can be reached and opened by keyboard", async ({ page }) => {
  await paused(page);
  // A write by hand, which no instruction did
  await page.evaluate(() => window.c64.busWrite(0xd418, 0x1f));
  await page.getByRole("tab", { name: "Sound", exact: true }).click();
  const sound = pane(page, "Sound");
  const ask = async (button: ReturnType<typeof sound.getByRole>, key: string, says: string) => {
    await button.focus();
    await page.keyboard.press(key);
    await expect(kept(page).getByRole("heading").first()).toContainText(says);
    await page.keyboard.press("Escape");
    await expect(button).toBeFocused();
  };
  const voice = sound.getByRole("listitem", { name: "Voice 2", exact: true });
  await ask(voice.getByRole("button", { name: "About its wave" }), "?", "The four waves");
  await ask(voice.getByRole("button", { name: "About how its note rises and fades" }), "Enter", "How a note rises and fades");
  const byHand = sound.locator("ol button").first();
  await expect(byHand).toContainText("D418");
  await ask(byHand, "?", "Volume");
  await ask(byHand, "Enter", "Volume");
});

/** Rest on something, wherever it has to be scrolled to. */
async function restOn(page: Page, thing: ReturnType<Page["locator"]>) {
  await thing.scrollIntoViewIfNeeded();
  // Browsers say that something scrolled in their next picture, and that ends resting on it.
  await page.waitForTimeout(300);
  await thing.hover();
}

const says = async (page: Page, text: string | RegExp) => {
  await expect(passing(page)).toContainText(text);
  await page.mouse.move(5, 5);
  await expect(passing(page)).toHaveCount(0);
};

test("every tab, title and button of the debugger says what it is for", async ({ page }) => {
  await paused(page);
  const { all, silent } = await page.evaluate(() => {
    const all = [...document.querySelectorAll<HTMLElement>("[role=tab], .panel h2, [data-grip], section[aria-label='Speed and stepping'] button, .views button")].filter((it) => it.offsetParent);
    return { all: all.length, silent: all.filter((it) => !it.dataset.explain).map((it) => it.textContent) };
  });
  expect(all).toBeGreaterThan(30);
  expect(silent).toEqual([]);

  await restOn(page, page.getByRole("tab", { name: "Breakpoints" }));
  await says(page, "it pauses by itself, before the instruction there runs");
  await restOn(page, page.getByRole("button", { name: "Over", exact: true }));
  await says(page, "Its key is Ctrl+'");
  await restOn(page, page.getByRole("button", { name: "Arrange Code" }));
  await says(page, "Click to move, fold or enlarge this one");
});

test("the source says what its words are", async ({ page }) => {
  await paused(page);
  const box = pane(page, "Source").locator("input").first();
  await box.fill("take_turnip");
  await box.press("Enter");
  const line = pane(page, "Source").locator("[aria-selected=true]");
  await expect(line).toContainText("lda");
  await restOn(page, line.locator("[data-explain=instruction]"));
  await says(page, /LDA #\$00, if it ran now/);
  // The branch under it goes to a name.
  const under = pane(page, "Source").getByRole("option").filter({ hasText: /beq\s+set_spot/ });
  await restOn(page, under.locator("[data-explain=name]"));
  await says(page, /set_spot\s*It is \d+ bytes from 13EB/);
  await restOn(page, under.locator(".gutter"));
  await says(page, "Click to pause here");
  // By keyboard it is about the instruction too.
  await pane(page, "Source").getByRole("listbox").focus();
  await page.keyboard.press("?");
  await expect(kept(page).getByRole("heading").first()).toContainText("LDA");
});

test("a routine and a variable say where they are, and what a click does", async ({ page }) => {
  await paused(page);
  await restOn(page, pane(page, "Routines").getByRole("button", { name: /^take_turnip/ }));
  await says(page, /take_turnip\s*It is \d+ bytes from 13DA[\s\S]*Click to show it in the code/);
  await page.getByRole("tab", { name: "Variables" }).click();
  await restOn(page, pane(page, "Variables").getByRole("button", { name: "level", exact: true }));
  await says(page, /It holds 0\d[\s\S]*Click to show it in memory/);
  await restOn(page, pane(page, "Variables").getByRole("button", { name: "Pause when level changes" }));
  await says(page, "Click to pause when it changes");
  // What ran last names instructions. Its middle can be on what one works on, which has a card of its own.
  await restOn(page, pane(page, "Just ran").getByRole("button").first().locator(".address"));
  await says(page, "if it ran now");
});

test("in a pane, ? says what the pane is for, unless something nearer has a card", async ({ page }) => {
  await paused(page);
  await page.getByRole("tab", { name: "Breakpoints" }).click();
  await pane(page, "Breakpoints").getByRole("button", { name: "Add", exact: true }).focus();
  await page.keyboard.press("?");
  await expect(kept(page).getByRole("heading").first()).toHaveText("Breakpoint");
  await page.keyboard.press("Escape");
  await expect(pane(page, "Breakpoints").getByRole("button", { name: "Add", exact: true })).toBeFocused();
});

test("closing a dialog explains nothing, and what a thing was described by stays", async ({ page }) => {
  await paused(page);
  // Before a dialog, as only a key that goes from thing to thing asks for a card.
  const strip = page.getByRole("slider", { name: "A place in memory, to show in the code" });
  await strip.focus();
  await page.keyboard.press("Shift+Tab");
  await page.keyboard.press("Tab");
  await expect(strip).toBeFocused();
  await expect(passing(page)).toContainText("All of memory from left to right");
  await expect(strip).toHaveAccessibleDescription(/Code: .* All of memory from left to right/);
  await page.keyboard.press("Escape");
  await expect(passing(page)).toHaveCount(0);
  await expect(strip).toHaveAccessibleDescription(/Code: /);
  await expect(strip).not.toHaveAccessibleDescription(/All of memory from left to right/);

  await page.getByRole("button", { name: "Keys", exact: true }).focus();
  await page.keyboard.press("Enter");
  await expect(page.getByRole("dialog", { name: "Debugger keys" })).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("button", { name: "Keys", exact: true })).toBeFocused();
  await page.waitForTimeout(900);
  await expect(passing(page)).toHaveCount(0);
});

test("choosing a program with the mouse leaves no card over what is next to it", async ({ page }) => {
  await open(page, "inside");
  // A click gives a button the focus, but not in WebKit on a Mac, so that this would only fail on Linux.
  await page.evaluate(() => {
    const choose = document.querySelector<HTMLElement>("header button")!;
    choose.addEventListener("click", () => choose.focus(), { capture: true });
  });
  await page.getByRole("button", { name: /Choose what runs/ }).click();
  await page.getByLabel("Open a .prg file").setInputFiles(prg("border.prg", 0x00, 0xc0, 0xee, 0x20, 0xd0, 0x4c, 0x00, 0xc0));
  await expect(page.getByRole("dialog", { name: "Choose what runs" })).toBeHidden();
  // The button had it for a moment, and then the screen got it.
  await expect(page.getByRole("application")).toBeFocused();
  await page.waitForTimeout(900);
  await expect(passing(page)).toHaveCount(0);
});

test("going on by keyboard before a card comes leaves none behind", async ({ page }) => {
  await paused(page);
  const strip = page.getByRole("slider", { name: "A place in memory, to show in the code" });
  await strip.focus();
  await page.keyboard.press("Shift+Tab");
  await page.keyboard.press("Tab");
  // To something without a card of its own
  await page.getByRole("application").focus();
  await page.waitForTimeout(900);
  await expect(passing(page)).toHaveCount(0);
});

test("a card that stays says what its button does, until someone goes on from there", async ({ page }) => {
  await paused(page);
  await pane(page, "Code").getByRole("button", { name: "Run to here", exact: true }).focus();
  await page.keyboard.press("?");
  await expect(kept(page)).toContainText("Choose a line first");
  // It is about the button as it is now.
  await code(page).getByRole("option").nth(3).click();
  await expect(kept(page)).toContainText("Click to run until the chosen line is next");
  await expect(kept(page)).not.toContainText("Choose a line first");
  await kept(page).getByRole("button", { name: /^Breakpoint/ }).click();
  await expect(kept(page)).not.toContainText("Click to run");
  await kept(page).getByRole("button", { name: "Back", exact: true }).click();
  await expect(kept(page)).toContainText("Click to run until the chosen line is next");
});

test("what just ran is explained as it ran, after something else was put there", async ({ page }) => {
  await paused(page);
  const last = pane(page, "Just ran").getByRole("button").last();
  const text = (await last.textContent())!;
  const [, address, name] = /([0-9A-F]{4})\s+([A-Z]{3})/.exec(text)!;
  await page.evaluate((at) => window.c64.poke(at, 0xea), parseInt(address, 16));
  await expect(last).toContainText(name);
  await last.focus();
  await page.keyboard.press("?");
  await expect(kept(page).getByRole("heading").first()).toContainText(name);
  await expect(kept(page)).toContainText(`${address} holds something else now: NOP`);
});

test("asking about the speed or a menu leaves it as it was", async ({ page }) => {
  await paused(page);
  // The button for this only shows where there can be fingers, and a laptop can have both.
  await page.addStyleTag({ content: "button.explain { display: revert !important; }" });
  const explain = page.getByRole("button", { name: "Explain", exact: true });
  await explain.click();
  const speed = page.getByRole("slider", { name: "Speed" });
  const was = await speed.inputValue();
  const box = (await speed.boundingBox())!;
  await page.mouse.click(box.x + box.width * 0.2, box.y + box.height / 2);
  await expect(kept(page)).toContainText("How fast the computer runs");
  expect(await speed.inputValue()).toBe(was);
  await kept(page).getByRole("button", { name: "Close" }).click();
  // Nor does a menu open over its card.
  await page.getByRole("tab", { name: "Breakpoints" }).evaluate((tab: HTMLElement) => tab.click());
  await kept(page).getByRole("button", { name: "Close" }).click();
  await explain.click();
  await page.getByRole("tab", { name: "Breakpoints" }).click();
  await explain.click();
  const menu = (await pane(page, "Breakpoints").getByRole("combobox", { name: "When to pause" }).boundingBox())!;
  const at = await page.evaluate(({ x, y }) => document.elementFromPoint(x, y)!.tagName, { x: menu.x + menu.width / 2, y: menu.y + menu.height / 2 });
  expect(at).not.toBe("SELECT");
  await page.mouse.click(menu.x + menu.width / 2, menu.y + menu.height / 2);
  await expect(kept(page)).toContainText("wherever in the program that is");
});

test("of two names for one routine, the card has the one it is at", async ({ page }) => {
  await paused(page);
  for (const name of ["grow_turnip", "plant_turnip"]) {
    await restOn(page, pane(page, "Routines").getByRole("button", { name: new RegExp(`^${name}`) }));
    await says(page, new RegExp(`${name}\\s*It is \\d+ bytes from 13DE`));
  }
  const box = pane(page, "Source").locator("input").first();
  await box.fill("grow_turnip");
  await box.press("Enter");
  await restOn(page, pane(page, "Source").locator("[data-explain=name]").filter({ hasText: /^grow_turnip$/ }).first());
  await says(page, /grow_turnip\s*It is/);
});

test("by keyboard, a line's card leads to all else on the line", async ({ page }) => {
  await paused(page);
  const box = pane(page, "Source").locator("input").first();
  await box.fill("take_turnip");
  await box.press("Enter");
  const list = pane(page, "Source").getByRole("listbox");
  await list.focus();
  await page.keyboard.press("ArrowDown");
  await expect(list.locator("[aria-selected=true]")).toContainText("set_spot");
  await page.keyboard.press("?");
  await expect(kept(page).getByRole("heading").first()).toContainText("BEQ");
  const line = kept(page).getByText("On this line").locator("..");
  await expect(line.getByRole("button")).toHaveText(["Breakpoint", "set_spot"]);
  await line.getByRole("button", { name: "set_spot" }).focus();
  await page.keyboard.press("Enter");
  await expect(kept(page)).toContainText(/set_spot\s*It is \d+ bytes from 13EB/);
  await expect(kept(page)).not.toContainText("On this line");
  await page.keyboard.press("Escape");
  await expect(list).toBeFocused();
  // So it is in the code.
  await code(page).focus();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("?");
  await expect(kept(page).getByText("On this line")).toBeVisible();
});
