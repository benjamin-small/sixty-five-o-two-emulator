/**
 * What a lesson can point to on the page: the names that lessons use in `show`, and the words in
 * bold in their text. This is the only list of them, and `docs/lessons.md` has the names too.
 */
import type { PanelName } from "./views";

export interface Thing {
  /** What the page calls it. A lesson has these in bold. */
  words: string[];
  /** The panel it is in, which may have to come into view first. */
  panel: PanelName;
  /** Where it is, as a selector. */
  at: string;
  /** Whether only a debugger window has it, though the panel is in Play too. */
  inWindow?: true;
}

/** The box that a panel is in, and something in there. */
const inside = (panel: PanelName, what = "") => `[data-panels~="${panel}"] ${what}`.trim();

const panel = (name: PanelName, ...words: string[]): Thing => ({ words, panel: name, at: inside(name) });
const control = (name: string, ...words: string[]): Thing => ({ words, panel: "controls", at: `[aria-label="Speed and stepping"] [data-explain="debugger/${name}"]` });
const inCode = (name: string, ...words: string[]): Thing => ({ words, panel: "code", at: inside("code", `.heading [data-explain="debugger/${name}"]`) });

export const THINGS = {
  screen: panel("screen", "Screen"),

  run: control("run", "Pause", "Resume"),
  restart: control("restart", "Restart"),
  back: { ...control("back", "Back"), inWindow: true },
  cycle: control("cycle", "Cycle"),
  instruction: control("instruction", "Instruction"),
  over: { ...control("over", "Over"), inWindow: true },
  out: { ...control("out", "Out"), inWindow: true },
  frame: control("frame", "Frame"),
  speed: control("speed", "Speed"),

  code: panel("code", "Code"),
  "pause here": inCode("breakpoint", "Pause here"),
  "run to here": inCode("run-to", "Run to here"),
  next: { ...panel("next", "Last cycle"), at: inside("next", "section") },
  registers: panel("registers", "Registers"),
  memory: panel("bytes", "Memory"),
  variables: panel("variables", "Variables"),
  routines: panel("routines", "Routines"),
  calls: panel("calls", "Calls"),
  breakpoints: panel("breakpoints", "Breakpoints"),
  cartridge: panel("cartridge", "Cartridge"),
} satisfies Record<string, Thing>;

export type ThingName = keyof typeof THINGS;

/** What a name in a lesson's `show` stands for, if there is such a thing. */
export const thingNamed = (name: string): Thing | null => (Object.hasOwn(THINGS, name) ? THINGS[name as ThingName] : null);

/** What a word in bold stands for. */
export const thingCalled = (word: string): Thing | null => Object.values<Thing>(THINGS).find(({ words }) => words.includes(word)) ?? null;
