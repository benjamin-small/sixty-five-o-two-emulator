import type { ComputerName } from "./computers";

export type PanelName =
  | "lesson"
  | "screen" | "processor" | "ribbon" | "controls"
  | "strip" | "status" | "next" | "registers"
  | "code" | "graph" | "source" | "calls" | "ran"
  | "here" | "uses" | "breakpoints" | "variables" | "routines"
  | "map" | "bytes" | "bus" | "stack" | "chips"
  | "cartridge" | "tiles" | "sound"
  | "sprites" | "line" | "lookup"
  | "requests" | "files";

/** Panels about something that only one of the computers has. */
const ONLY_ON: Partial<Record<PanelName, ComputerName>> = {
  cartridge: "nes", tiles: "nes",
  sprites: "c64", line: "c64",
};

/** Those that come first in an NES's card, with more room. Many C64 programs have no sprites, so there Memory does. */
const LEADING: PanelName[] = ["cartridge", "tiles", "sound"];

/** What a panel's tab says, for those that can be in one. */
export const TABS: Partial<Record<PanelName, string>> = {
  lesson: "Lesson",
  code: "Code",
  graph: "Graph",
  source: "Source",
  here: "Used here",
  uses: "Uses",
  breakpoints: "Breakpoints",
  variables: "Variables",
  routines: "Routines",
  bytes: "Memory",
  map: "Map",
  bus: "Bus",
  stack: "Stack",
  calls: "Calls",
  chips: "Chips",
  cartridge: "Cartridge",
  tiles: "Tiles",
  sound: "Sound",
  sprites: "Sprites",
  line: "Line",
  lookup: "Look up",
  registers: "Registers",
  next: "What happens next",
  ran: "Just ran",
  requests: "Requests",
  files: "Files",
};

/** The entry that says what each of those panels is for. */
export const ABOUT: Partial<Record<PanelName, string>> = {
  lesson: "debugger/lesson",
  code: "debugger/code",
  graph: "debugger/graph",
  source: "debugger/source",
  here: "debugger/used-here",
  uses: "debugger/uses",
  breakpoints: "debugger/breakpoint",
  variables: "debugger/variables",
  routines: "debugger/routines",
  bytes: "debugger/bytes",
  map: "debugger/map",
  bus: "debugger/bus",
  stack: "debugger/stack",
  calls: "debugger/calls",
  chips: "debugger/chips",
  cartridge: "debugger/cartridge",
  tiles: "debugger/tiles",
  sound: "debugger/sound",
  sprites: "debugger/sprites",
  line: "debugger/line",
  lookup: "debugger/look-up",
  registers: "debugger/registers",
  next: "debugger/next",
  ran: "debugger/ran",
  requests: "debugger/requests",
  files: "debugger/files",
};

/** One box on the page, holding one or more panels. */
export interface Card {
  /** What the page knows it by, however it is moved. Each in a view's body has its own. */
  id?: string;
  panels: PanelName[];
  /** Show one panel at a time, with a tab for each. The first is open. */
  tabs?: true;
  /**
   * With enough room, show them beside each other instead of all in tabs, each with this
   * share of the width. One with 0 stays in tabs with the one before it.
   */
  beside?: number[];
  /** Its share of the spare room in its group. Without one, it fits its contents. */
  grow?: number;
  /** That share while a lesson is open, unless someone has chosen sizes for the group. */
  besideLesson?: number;
  /** Its height in rems, once someone has chosen one for a card that fits its contents. */
  height?: number;
  /** Whether someone has folded it, so that only its title shows. */
  folded?: true;
  /** The order of its panels on an NES, once someone has moved one there. */
  onNes?: PanelName[];
}

/** Cards and other groups beside or under each other. */
export interface Group {
  id?: string;
  way: "across" | "down";
  parts: Part[];
  /** As for a card. */
  grow?: number;
  besideLesson?: number;
  /** Whether someone has chosen the sizes in it, which then stay the same on every computer. */
  sized?: true;
}

export type Part = Card | Group;

export interface View {
  name: string;
  /** Whether it is one window with panes edge to edge, where there is room. */
  isWindow: boolean;
  /** Above everything else. A window has these beside its title. */
  bar: Card[];
  /** Under that, all the way across. */
  top: Card[];
  body: Group;
  /** At the bottom, all the way across. */
  foot: Card[];
}

export type ViewId = "play" | "split" | "inside";

/** What a card with those panels adds to its share of the height. */
const MORE_ROOM = 2;

export const isGroup = (part: Part): part is Group => "parts" in part;

/** Every card in part of a view, in order. */
export const cardsOf = (part: Part): Card[] => (isGroup(part) ? part.parts.flatMap(cardsOf) : [part]);

/** What a view has to fit. */
export interface Setting {
  computer: ComputerName | "pc";
  /** Whether what runs has source to show. */
  hasSource: boolean;
  /** Whether someone is taking a lesson. */
  hasLesson: boolean;
  /** Whether there is room for panels that could be in tabs to be beside each other. */
  isWide: boolean;
}

/**
 * A view with only the panels that mean something for what runs, laid out for the room
 * there is. `body` is how someone has arranged it, if they have.
 */
export function viewOn(id: ViewId, setting: Setting, body = viewsOf(setting.computer)[id].body): View {
  return { ...viewsOf(setting.computer)[id], body: fitted(body, setting) as Group };
}

/** The cards that one becomes where there is room, with only those of its panels. */
export function apart({ id, panels, beside = [] }: Card, shown = panels): Card[] {
  const cards: Card[] = [];
  for (const [index, panel] of panels.entries()) {
    if (beside[index] > 0) cards.push({ id: `${id} ${panel}`, panels: [], grow: beside[index] });
    if (shown.includes(panel)) cards.at(-1)!.panels.push(panel);
  }
  return cards.filter(({ panels }) => panels.length > 0).map((card) => (card.panels.length > 1 ? { ...card, tabs: true } : card));
}

/** Part of a view as it should be, or null if nothing is left of it. */
function fitted(part: Part, setting: Setting): Part | null {
  const { computer, hasSource, hasLesson, isWide } = setting;
  const leads = (panel: PanelName) => computer === "nes" && LEADING.includes(panel);
  if (!isGroup(part)) {
    const panels = part.panels.filter((panel) => (ONLY_ON[panel] ?? computer) === computer && (hasSource || panel !== "source") && (hasLesson || panel !== "lesson"));
    if (panels.length === 0) return null;
    const { beside, tabs, ...card } = part;
    if (beside && isWide && !part.folded) {
      const parts = apart(part, panels);
      if (parts.length > 1) return { id: part.id, way: "across", parts, grow: part.grow };
    }
    const own = computer === "nes" && part.onNes;
    const first = (own || LEADING.filter(leads)).filter((panel) => panels.includes(panel));
    const ordered = [...first, ...panels.filter((panel) => !first.includes(panel))];
    // One panel needs no tab.
    return { ...card, panels: ordered, ...(tabs && panels.length > 1 ? { tabs } : {}) };
  }
  const parts = part.parts.flatMap((inner) => {
    const fits = fitted(inner, setting);
    if (!fits) return [];
    const { besideLesson } = inner;
    if (hasLesson && besideLesson && !part.sized) return { ...fits, grow: besideLesson };
    // What makes this computer different gets more height.
    const isTaller = part.way === "down" && !part.sized && cardsOf(fits).some(({ panels }) => panels.some(leads));
    return isTaller ? { ...fits, grow: (fits.grow ?? 0) + MORE_ROOM } : fits;
  });
  return parts.length > 0 ? { ...part, parts } : null;
}

/** What comes after the screen and the controls in one column. The rest follows, in the view's order. */
const FIRST: PanelName[] = ["lesson", "status", "processor", "registers", "next", "code"];

/**
 * A view as one column: the controls, the screen, the processor, then the rest.
 * On a phone the screen comes first, so that the buttons for playing, which are
 * under it, can still be reached.
 */
export function stacked({ bar, top, body, foot }: View, barFirst = false): Card[] {
  const all = [...cardsOf(body), ...top, ...foot];
  const isScreen = (card: Card) => card.panels.includes("screen");
  const screen = all.filter(isScreen);
  const rest = all.filter((card) => !isScreen(card));
  const first = FIRST.flatMap((panel) => rest.filter((card) => card.panels[0] === panel));
  return [
    ...(barFirst ? [...bar, ...screen] : [...screen, ...bar]),
    ...first,
    ...rest.filter((card) => !first.includes(card)),
  ];
}

const CONTROLS: Card[] = [{ panels: ["controls"] }];
const WINDOW = { isWindow: true, bar: CONTROLS, top: [{ panels: ["strip"] }], foot: [{ panels: ["status"] }] } satisfies Partial<View>;

/**
 * Each view is a list of what goes where. They all show the same machine, so
 * switching between them never disturbs it. To add a view, describe it here.
 */
export const VIEWS: Record<ViewId, View> = numbered({
  play: {
    name: "Play",
    isWindow: false,
    bar: CONTROLS,
    top: [],
    body: { way: "down", parts: [{ panels: ["screen"] }, { panels: ["lesson"] }, { panels: ["processor", "ribbon"] }] },
    foot: [],
  },
  split: {
    name: "Split",
    ...WINDOW,
    body: {
      way: "across",
      parts: [
        { panels: ["lesson"], grow: 0.7 },
        {
          way: "down",
          grow: 1,
          besideLesson: 0.9,
          parts: [
            { panels: ["screen"], grow: 6 },
            { panels: ["bytes", "map", "sprites", "cartridge", "tiles", "sound", "lookup"], tabs: true, grow: 3 },
          ],
        },
        {
          way: "down",
          grow: 1,
          besideLesson: 1.45,
          parts: [
            { panels: ["registers"] },
            { panels: ["code", "graph", "source"], tabs: true, grow: 6 },
            { panels: ["next"] },
            { panels: ["here", "uses", "breakpoints", "variables", "routines"], tabs: true, grow: 3 },
          ],
        },
      ],
    },
  },
  inside: {
    name: "Inside",
    ...WINDOW,
    body: {
      way: "across",
      parts: [
        { panels: ["lesson", "routines", "variables"], tabs: true, grow: 4, besideLesson: 5.5 },
        {
          way: "down",
          grow: 14,
          parts: [
            { panels: ["code", "graph", "source"], tabs: true, beside: [8, 0, 7], grow: 7 },
            { panels: ["next"] },
            {
              way: "across",
              grow: 4,
              parts: [
                { panels: ["bytes", "map", "sprites", "line", "sound", "bus", "chips", "cartridge", "tiles", "lookup"], tabs: true, grow: 9 },
                { panels: ["here", "uses", "breakpoints"], tabs: true, grow: 6 },
              ],
            },
          ],
        },
        {
          way: "down",
          grow: 6,
          parts: [
            { panels: ["screen"], grow: 4 },
            { panels: ["registers"] },
            { panels: ["stack", "calls"], tabs: true, grow: 2 },
            { panels: ["ran"], grow: 2 },
          ],
        },
      ],
    },
  },
});

/**
 * The same for a PC. It has panels of its own, and lacks those that go by the names and routines
 * of a program. How someone arranges them changes nothing for the other computers.
 */
export const PC_VIEWS: Record<ViewId, View> = numbered({
  play: {
    ...VIEWS.play,
    body: { way: "down", parts: [{ panels: ["screen"] }, { panels: ["lesson"] }, { panels: ["files"] }] },
  },
  split: {
    ...VIEWS.split,
    top: [],
    body: {
      way: "across",
      parts: [
        { panels: ["lesson"], grow: 0.7 },
        {
          way: "down",
          grow: 1,
          parts: [
            { panels: ["screen"], grow: 6 },
            { panels: ["bytes", "map", "chips", "files"], tabs: true, grow: 3 },
          ],
        },
        {
          way: "down",
          grow: 1,
          parts: [
            { panels: ["registers"] },
            { panels: ["code"], grow: 6 },
            { panels: ["next"] },
            { panels: ["requests", "breakpoints", "stack", "calls", "ran"], tabs: true, grow: 3 },
          ],
        },
      ],
    },
  },
  inside: {
    ...VIEWS.inside,
    top: [],
    body: {
      way: "across",
      parts: [
        { panels: ["lesson"], grow: 6 },
        {
          way: "down",
          grow: 15,
          parts: [
            { panels: ["code"], grow: 7 },
            { panels: ["next"] },
            {
              way: "across",
              grow: 4,
              parts: [
                { panels: ["bytes", "map", "chips"], tabs: true, grow: 9 },
                { panels: ["requests", "breakpoints", "files"], tabs: true, grow: 8 },
              ],
            },
          ],
        },
        {
          way: "down",
          grow: 6,
          parts: [
            { panels: ["screen"], grow: 4 },
            { panels: ["registers"] },
            { panels: ["stack", "calls"], tabs: true, grow: 2 },
            { panels: ["ran"], grow: 2 },
          ],
        },
      ],
    },
  },
}, "pc-");

export const viewsOf = (computer: Setting["computer"]) => (computer === "pc" ? PC_VIEWS : VIEWS);

/** Give every part of each view's body an id. */
function numbered(views: Record<ViewId, View>, prefix = ""): Record<ViewId, View> {
  for (const [name, { body }] of Object.entries(views)) {
    let count = 0;
    const number = (part: Part) => {
      part.id = `${prefix}${name}-${++count}`;
      if (isGroup(part)) part.parts.forEach(number);
    };
    number(body);
  }
  return views;
}
