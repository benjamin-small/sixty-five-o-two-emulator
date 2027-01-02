import type { Shown } from "./panels";

/** What the buttons for running and stepping do. */
export type Command = "run" | "over" | "instruction" | "back" | "out" | "cycle" | "frame";

export interface Shortcut {
  does: string;
  command?: Command;
  /** The key that works anywhere on the page, as people read it. */
  anywhere?: string;
  /** The key that works while the code has focus. */
  inCode?: string;
  /** Whether a PC has nothing that it does. */
  notOnPc?: true;
}

/**
 * Every key for the debugger, in the order the page lists them.
 *
 * Those that work anywhere have Ctrl, which never reaches a game, so they work in
 * the middle of a game. They are the ones Chrome's own debugger has besides the
 * F keys, which browsers, macOS and the C64 already use. Chrome can't step back,
 * so that has the key beside them. The letters work only in the code, its graph and its source. Those that
 * `emu6502 debug` has too mean the same there.
 */
export const SHORTCUTS: Shortcut[] = [
  { does: "Pause or resume", command: "run", anywhere: "Ctrl+\\", inCode: "C" },
  { does: "Step over: one instruction, or a whole routine", command: "over", anywhere: "Ctrl+'", inCode: "O" },
  { does: "Step one instruction, into routines too", command: "instruction", anywhere: "Ctrl+;", inCode: "S" },
  { does: "Step back one instruction", command: "back", anywhere: "Ctrl+,", inCode: "Shift+S" },
  { does: "Step out of this routine", command: "out", anywhere: "Ctrl+Shift+;", inCode: "Shift+O" },
  { does: "Step one clock cycle", command: "cycle", inCode: "T", notOnPc: true },
  { does: "Step to the end of the picture", command: "frame", inCode: "F" },
  { does: "Add or remove a breakpoint", inCode: "B" },
  { does: "Run to the chosen line", inCode: "U" },
  { does: "Name the chosen line", inCode: "N", notOnPc: true },
  { does: "Write a comment on the chosen line", inCode: ";", notOnPc: true },
  { does: "Go to a name or address", inCode: "G" },
  { does: "Choose a line", inCode: "Arrow keys" },
  { does: "In the graph, go to the next block", inCode: "Tab", notOnPc: true },
  { does: "Go where the chosen line points", inCode: "Enter" },
  { does: "Change between the code and its graph", inCode: "Space", notOnPc: true },
  { does: "See what uses what the chosen line names", inCode: "X", notOnPc: true },
  { does: "See what uses the chosen line, or its routine", inCode: "Shift+X", notOnPc: true },
  { does: "Explain the chosen line, or whatever has focus", inCode: "?" },
  { does: "Go back to where you were, then to the processor", inCode: "Escape" },
];

type KeyPress = Pick<KeyboardEvent, "key" | "code" | "ctrlKey" | "shiftKey" | "altKey" | "metaKey">;

/** Where the keys are on a US keyboard, for those that lack them. */
const PLACES: Record<string, string> = { Backslash: "\\", Quote: "'", Semicolon: ";", Comma: "," };

/** What Shift makes of the semicolon key: here, and on French keyboards. */
const SHIFTED_SEMICOLON = [":", "."];

/** What a key press anywhere on the page asks for. */
export function commandFor(event: KeyPress): Command | null {
  if (!event.ctrlKey || event.altKey || event.metaKey) return null;
  let key: string | undefined = event.key;
  if (event.shiftKey && SHIFTED_SEMICOLON.includes(key)) key = ";";
  // By place, unless that is a plain letter, as the browser may use it.
  if (!Object.values(PLACES).includes(key)) key = /^[a-z0-9]$/i.test(key) ? undefined : PLACES[event.code];
  return find("anywhere", `Ctrl+${event.shiftKey ? "Shift+" : ""}${key}`);
}

/** What a key press in the code asks of the processor. */
export function letterFor(event: KeyPress): Command | null {
  if (event.ctrlKey || event.altKey || event.metaKey) return null;
  return find("inCode", `${event.shiftKey ? "Shift+" : ""}${event.key.toUpperCase()}`);
}

function find(kind: "anywhere" | "inCode", keys: string): Command | null {
  return SHORTCUTS.find((it) => it[kind] === keys)?.command ?? null;
}

/** The key that does this anywhere, or else in the code. */
export function keyFor(command: Command): string {
  const { anywhere, inCode } = SHORTCUTS.find((it) => it.command === command)!;
  return anywhere ?? `${inCode} in the code`;
}

/** The same key as assistive software wants it. */
export function ariaKey(command: Command): string | undefined {
  return SHORTCUTS.find((it) => it.command === command)!.anywhere?.replace("Ctrl", "Control");
}

export const NOTHING_BACK = "There is nothing further back. This is the oldest moment the page still has.";

/** Do what a button does. `held` is for when a key that is held down repeats. */
export function act(machine: Shown, command: Command, held = false): void {
  // Holding a key steps on and on, but doesn't pause a machine that is running
  // or a step that isn't finished.
  if (held && (command === "run" || machine.running)) return;
  if (command === "run") {
    if (machine.running) machine.pause();
    else if (!machine.lockedUp) machine.resume();
  } else if (command === "over") machine.stepOver();
  else if (command === "out") {
    if (!machine.stepOut()) machine.problem = "Nothing called this code, so there is nowhere to step out to.";
  } else if (command === "back") {
    if (machine.back() === 0) machine.problem = NOTHING_BACK;
  } else machine.step(command);
}
