import type { ComputerName } from "./computers";

export type PanelName =
  | "screen" | "processor" | "ribbon" | "controls"
  | "code" | "trail" | "breakpoints" | "variables" | "routines"
  | "map" | "bytes" | "bus" | "stack" | "chips"
  | "cartridge" | "tiles" | "sound"
  | "sprites" | "line";

/** Panels about something that only one of the computers has. */
const ONLY_ON: Partial<Record<PanelName, ComputerName>> = {
  cartridge: "nes", tiles: "nes",
  sprites: "c64", line: "c64",
};

/** Those that come first in an NES's card, with more room. Many C64 programs have no sprites, so there Memory does. */
const LEADING: PanelName[] = ["cartridge", "tiles", "sound"];

/** What a panel's tab says, for those that can be in one. */
export const TABS: Partial<Record<PanelName, string>> = {
  breakpoints: "Breakpoints",
  variables: "Variables",
  routines: "Busiest",
  bytes: "Memory",
  map: "Map",
  bus: "Bus",
  stack: "Stack",
  chips: "Chips",
  cartridge: "Cartridge",
  tiles: "Tiles",
  sound: "Sound",
  sprites: "Sprites",
  line: "Line",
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
  /** Across the top. */
  bar: Card[];
}

export type ViewId = "play" | "split" | "inside";

/** What a card with those panels adds to its share of the height. */
const MORE_ROOM = 2;

/** A view with only the panels that mean something on a computer. */
export function viewOn(id: ViewId, computer: ComputerName): View {
  const { columns, ...view } = VIEWS[id];
  const fits = (panel: PanelName) => (ONLY_ON[panel] ?? computer) === computer;
  const rank = (panel: PanelName) => (computer === "nes" && LEADING.includes(panel) ? LEADING.indexOf(panel) : LEADING.length);
  const leads = (panel: PanelName) => rank(panel) < LEADING.length;
  return {
    ...view,
    columns: columns.map(({ cards, ...column }) => ({
      ...column,
      cards: cards
        .map((card) => {
          const panels = card.panels.filter(fits);
          if (!panels.some(leads)) return { ...card, panels };
          // They are what makes it different.
          panels.sort((one, other) => rank(one) - rank(other));
          return { ...card, panels, grow: (card.grow ?? 0) + MORE_ROOM };
        })
        .filter(({ panels }) => panels.length > 0),
    })),
  };
}

/**
 * A view as one column: the controls, the screen, the processor, then the rest.
 * On a phone the screen comes first, so that the buttons for playing, which are
 * under it, can still be reached.
 */
export function stacked({ columns, bar }: View, barFirst = false): Card[] {
  const isScreen = (card: Card) => card.panels.includes("screen");
  const isProcessor = (card: Card) => card.panels.includes("processor") && !isScreen(card);
  const beside = columns.filter(({ cards }) => !cards.some(isScreen)).flatMap(({ cards }) => cards);
  const around = columns.filter(({ cards }) => cards.some(isScreen)).flatMap(({ cards }) => cards);
  const all = [...beside, ...around];
  const rest = all.filter((card) => !isScreen(card) && !isProcessor(card));
  const screen = all.filter(isScreen);
  return [...(barFirst ? [...bar, ...screen] : [...screen, ...bar]), ...all.filter(isProcessor), ...rest];
}

/**
 * Each view is a list of what goes where. They all show the same machine, so
 * switching between them never disturbs it. To add a view, describe it here.
 */
export const VIEWS: Record<ViewId, View> = {
  play: {
    name: "Play",
    columns: [
      { width: 1, cards: [{ panels: ["screen"] }, { panels: ["processor", "ribbon"] }] },
    ],
    bar: [{ panels: ["controls"] }],
  },
  split: {
    name: "Split",
    columns: [
      { width: 1, cards: [{ panels: ["screen"], grow: 5 }, { panels: ["bytes", "map", "sprites", "cartridge", "tiles", "sound"], tabs: true, grow: 3 }] },
      {
        width: 1,
        cards: [
          { panels: ["processor"] },
          { panels: ["code"], grow: 3 },
          { panels: ["breakpoints", "variables", "routines"], tabs: true, grow: 2 },
        ],
      },
    ],
    bar: [{ panels: ["controls"] }],
  },
  inside: {
    name: "Inside",
    columns: [
      { width: 6, cards: [{ panels: ["code"], grow: 1 }] },
      {
        width: 4,
        cards: [{ panels: ["processor"] }, { panels: ["trail"], grow: 5 }, { panels: ["breakpoints"], grow: 4 }],
      },
      {
        width: 4,
        cards: [
          { panels: ["screen"], grow: 3 },
          { panels: ["variables"], grow: 4 },
          { panels: ["bytes", "map", "sprites", "line", "sound", "bus", "stack", "chips", "routines", "cartridge", "tiles"], tabs: true, grow: 4 },
        ],
      },
    ],
    bar: [{ panels: ["controls"] }],
  },
};
