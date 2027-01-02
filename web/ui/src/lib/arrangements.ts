import { mended } from "./arrange";
import type { Store } from "./saves";
import { viewsOf, type Group, type Setting, type ViewId } from "./views";

type Computer = Setting["computer"];

/** What the browser's storage has each view's arrangement under. A PC has its own. */
export const keyOf = (view: ViewId, computer: Computer = "c64") => `emu6502 panes ${view}${computer === "pc" ? " pc" : ""}`;

/** Keeps how someone has arranged each view, in the browser. */
export class Arrangements {
  constructor(readonly store: Store | null) {}

  /** What was kept, as this version of the page can use it, or null for the usual one. */
  load(view: ViewId, computer: Computer = "c64"): Group | null {
    try {
      const text = this.store?.getItem(keyOf(view, computer));
      return text ? mended(JSON.parse(text), viewsOf(computer)[view].body) : null;
    } catch {
      // Whatever is there, it isn't ours, or the browser won't say.
      return null;
    }
  }

  /** Keep one, or with null, forget it. A browser that refuses just won't have it next time. */
  keep(view: ViewId, body: Group | null, computer: Computer = "c64"): void {
    try {
      this.store?.setItem(keyOf(view, computer), body ? JSON.stringify(body) : "");
    } catch {
      // It is still there until the page closes.
    }
  }
}
