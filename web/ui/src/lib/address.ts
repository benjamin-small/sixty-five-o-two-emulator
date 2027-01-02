import { VIEWS, type ViewId } from "./views";

/** What the page's address says to show, such as `#view=inside&program=pellet-eater`. */
export interface Place {
  view: ViewId;
  /** A bundled program's id, or null for whatever is usual. */
  program: string | null;
  /**
   * Whether to have the panes where they usually are, whatever someone has done with theirs. For
   * a link that says where to look, such as one from a lesson.
   */
  usualPanes?: true;
  /** A lesson to take, and the step to start at, counted from 1. */
  lesson?: string;
  step?: number;
}

/** Read the part of an address after the `#`. Ignores what it doesn't know. */
export function readAddress(hash: string): Place {
  const parts = new URLSearchParams(hash.replace(/^#/, ""));
  const view = parts.get("view") ?? "";
  const lesson = parts.get("lesson");
  const step = Number(parts.get("step"));
  return {
    view: Object.hasOwn(VIEWS, view) ? (view as ViewId) : "play",
    program: parts.get("program"),
    ...(parts.get("panes") === "usual" ? { usualPanes: true } : {}),
    ...(lesson ? { lesson, step: Number.isSafeInteger(step) && step > 0 ? step : 1 } : {}),
  };
}

export function writeAddress({ view, program, usualPanes, lesson, step = 1 }: Place): string {
  const parts = new URLSearchParams({ view });
  if (program) parts.set("program", program);
  if (usualPanes) parts.set("panes", "usual");
  if (lesson) {
    parts.set("lesson", lesson);
    parts.set("step", String(step));
  }
  return `#${parts}`;
}
