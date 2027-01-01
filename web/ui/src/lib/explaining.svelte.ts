import type { Subject } from "./explain";
import type { Box } from "./place";

/** Whether to explain what the mouse or the keyboard rests on. Asking for it always works. */
const KEY = "explain-on-pointing";

function read(): boolean {
  try {
    return localStorage.getItem(KEY) !== "no";
  } catch {
    return true;
  }
}

export const setting = $state({
  onPointing: read(),
  /** Whether a tap or a click explains things, in place of what it does otherwise. */
  onTapping: false,
});

export function explainOnPointing(wanted: boolean): void {
  setting.onPointing = wanted;
  try {
    localStorage.setItem(KEY, wanted ? "yes" : "no");
  } catch {
    // Then it lasts until the page closes.
  }
}

/** Something to explain, and where it is. */
export interface Asked {
  subject: Subject;
  /** What must stay in view. */
  clear: Box;
  /** Whether it is one of many lines, so that the card goes beside it. */
  beside: boolean;
  /** What a click on it does. */
  does: string;
}

/** Read what an element is about from its `data-explain`, and those around it. */
export function askAbout(element: HTMLElement): Asked | null {
  const { explain: what = "", at, bank, chip, start, number } = element.dataset;
  const row = element.closest<HTMLElement>("[data-line], [data-explain-row]");
  const line = element.closest<HTMLElement>("[data-line]")?.dataset.line;
  const address = Number(at ?? line);
  const subject: Subject | null =
    what === "instruction" || what === "operand" ? (Number.isNaN(address) ? null : { kind: what, at: address })
    : what === "board" ? { kind: "board" }
    : what === "byte" || what === "sound" ? { kind: what, at: address }
    : what === "name" ? { kind: "name", at: address, bank: bank ? Number(bank) : undefined }
    : what === "bank" ? { kind: "bank", chip: chip as "ProgramRom", start: start ? Number(start) : undefined, number: number ? Number(number) : undefined }
    : { kind: "entry", id: what, at: at === undefined ? undefined : address };
  if (!subject) return null;
  // Clicking any part of a button does what the button does.
  const does = element.closest<HTMLElement>("[data-does]")?.dataset.does ?? "";
  const { left, top, width, height } = (row ?? element).getBoundingClientRect();
  return { subject, clear: { left, top, width, height }, beside: row !== null, does };
}
