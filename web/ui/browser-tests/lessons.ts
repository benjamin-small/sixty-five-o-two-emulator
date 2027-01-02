import { expect, type Locator, type Page } from "@playwright/test";

export const lesson = (page: Page) => page.getByRole("region", { name: "Lesson: Stop a running game" });
export const controls = (page: Page) => page.getByRole("region", { name: "Speed and stepping" });
/** The frame around what a step is about. */
export const mark = (page: Page) => page.getByTestId("mark");

/** Open a step by its address. */
export async function openStep(page: Page, step: number, view = "split") {
  await page.goto(`./#view=${view}&lesson=stop-a-game&step=${step}`);
  await expect(lesson(page).getByText(`Step ${step} of 7`)).toBeVisible();
}

/** Whether the frame is around an element, give or take its own width. */
export async function expectMarked(page: Page, selector: string) {
  await expect.poll(async () => {
    const [frame, thing] = await Promise.all([mark(page).boundingBox(), page.locator(selector).first().boundingBox()]);
    if (!frame || !thing) return "nothing there";
    const isAround = Math.abs(frame.x - thing.x) < 8 && Math.abs(frame.y - thing.y) < 8
      && Math.abs(frame.x + frame.width - thing.x - thing.width) < 8 && Math.abs(frame.y + frame.height - thing.y - thing.height) < 8;
    return isAround ? "marked" : `${JSON.stringify(frame)} is not around ${JSON.stringify(thing)}`;
  }).toBe("marked");
}

/** Where something is, once the page has stopped scrolling to it. */
export async function restingBox(thing: Locator) {
  await thing.scrollIntoViewIfNeeded();
  let before = "";
  await expect.poll(async () => {
    const was = before;
    before = JSON.stringify(await thing.boundingBox());
    return before === was;
  }, { intervals: [100] }).toBe(true);
  return (await thing.boundingBox())!;
}

/** Drag the speed by its handle until it is at most so far along, from 0 to 100. */
export async function dragSpeed(page: Page, to: number) {
  const slider = controls(page).getByRole("slider");
  const { x, y, width, height } = await restingBox(slider);
  const THUMB = 16;
  const at = (place: number) => x + THUMB / 2 + (place / 100) * (width - THUMB);
  await page.mouse.move(at(Number(await slider.inputValue())), y + height / 2);
  await page.mouse.down();
  await page.mouse.move(at(to), y + height / 2, { steps: 5 });
  await page.mouse.up();
  // It follows the mouse, whatever the text beside it says.
  expect(Math.abs(Number(await slider.inputValue()) - Math.min(to, 100))).toBeLessThan(4);
}
