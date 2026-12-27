import { VIEWS, type ViewId } from "./views";

/** What the page's address says to show, such as `#view=inside&program=pellet-eater`. */
export interface Place {
  view: ViewId;
  /** A bundled program's id, or null for whatever is usual. */
  program: string | null;
}

/** Read the part of an address after the `#`. Ignores what it doesn't know. */
export function readAddress(hash: string): Place {
  const parts = new URLSearchParams(hash.replace(/^#/, ""));
  const view = parts.get("view") ?? "";
  return {
    view: Object.hasOwn(VIEWS, view) ? (view as ViewId) : "play",
    program: parts.get("program"),
  };
}

export function writeAddress({ view, program }: Place): string {
  const parts = new URLSearchParams({ view });
  if (program) parts.set("program", program);
  return `#${parts}`;
}
