export type PanelName =
  | "screen" | "processor" | "ribbon" | "controls"
  | "code" | "breakpoints" | "routines" | "map" | "bytes" | "bus" | "stack";

/** What a panel's tab says, for those that can be in one. */
export const TABS: Partial<Record<PanelName, string>> = {
  breakpoints: "Breakpoints",
  routines: "Busiest routines",
};

/** One box on the page, holding one or more panels. */
export interface Card {
  panels: PanelName[];
  /** Show one panel at a time, with a tab for each. The first is open. */
  tabs?: true;
  /** Its share of the column's spare height. Without one, it fits its contents. */
  grow?: number;
}

export interface View {
  name: string;
  /** From left to right, with their relative widths. On a phone they stack. */
  columns: { width: number; cards: Card[] }[];
  /** Across the whole page, below the columns. */
  bar: Card[];
}

export type ViewId = "play" | "split" | "inside";

/** A view as one column, for phones: the screen, its controls, then the rest. */
export function stacked({ columns, bar }: View): Card[] {
  const isScreen = (card: Card) => card.panels.includes("screen");
  const beside = columns.filter(({ cards }) => !cards.some(isScreen)).flatMap(({ cards }) => cards);
  const around = columns.filter(({ cards }) => cards.some(isScreen)).flatMap(({ cards }) => cards);
  return [...around.filter(isScreen), ...bar, ...beside, ...around.filter((card) => !isScreen(card))];
}

const REASONS: Card = { panels: ["breakpoints", "routines"], tabs: true, grow: 2 };

/**
 * Each view is a list of what goes where. They all show the same machine, so
 * switching between them never disturbs it. To add a view, describe it here.
 */
export const VIEWS: Record<ViewId, View> = {
  play: {
    name: "Play",
    columns: [
      { width: 1, cards: [{ panels: ["screen"] }, { panels: ["processor", "ribbon", "controls"] }] },
    ],
    bar: [],
  },
  split: {
    name: "Split",
    columns: [
      { width: 1, cards: [{ panels: ["screen"], grow: 5 }, { panels: ["map", "bytes"], grow: 3 }] },
      { width: 1, cards: [{ panels: ["processor"] }, { panels: ["code"], grow: 3 }, REASONS] },
    ],
    bar: [{ panels: ["controls"] }],
  },
  inside: {
    name: "Inside",
    columns: [
      { width: 5, cards: [{ panels: ["processor"] }, { panels: ["code"], grow: 1 }] },
      { width: 5, cards: [REASONS, { panels: ["map"], grow: 1 }, { panels: ["bytes"], grow: 2 }] },
      { width: 4, cards: [{ panels: ["screen"], grow: 4 }, { panels: ["bus"], grow: 5 }, { panels: ["stack"], grow: 3 }] },
    ],
    bar: [{ panels: ["controls"] }],
  },
};
