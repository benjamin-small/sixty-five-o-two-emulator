import { mended } from "./arrange";
import type { Store } from "./saves";
import { VIEWS, type Group, type ViewId } from "./views";

/** What the browser's storage has each view's arrangement under. */
export const keyOf = (view: ViewId) => `emu6502 panes ${view}`;

/** Keeps how someone has arranged each view, in the browser. */
export class Arrangements {
  constructor(readonly store: Store | null) {}

  /** What was kept, as this version of the page can use it, or null for the usual one. */
  load(view: ViewId): Group | null {
    try {
      const text = this.store?.getItem(keyOf(view));
      return text ? mended(JSON.parse(text), VIEWS[view].body) : null;
    } catch {
      // Whatever is there, it isn't ours, or the browser won't say.
      return null;
    }
  }

  /** Keep one, or with null, forget it. A browser that refuses just won't have it next time. */
  keep(view: ViewId, body: Group | null): void {
    try {
      this.store?.setItem(keyOf(view), body ? JSON.stringify(body) : "");
    } catch {
      // It is still there until the page closes.
    }
  }
}
