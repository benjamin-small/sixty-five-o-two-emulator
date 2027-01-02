import type { Field, Page } from "./page.svelte";
import type { Shown } from "./panels";
import { act, letterFor } from "./shortcuts";

/** What a key press did: something to tell a screen reader, or nothing worth saying. Null if it did nothing. */
type Done = string | null;

/** The keys that are about the chosen line, in small letters. */
export const ABOUT_A_LINE = ["enter", "b", "u", "x", "n", ";"];

/** Add a breakpoint at a line, or take it away, and say which. */
export function toggle(machine: Shown, address: number): string {
  const place = machine.panels.describePlace(address);
  return machine.toggleBreakpoint(address) ? `Will pause at ${place}.` : `Will no longer pause at ${place}.`;
}

/** Which of the two things people can say about an address a key is for. */
const fieldFor = (event: KeyboardEvent): Field | null => ({ n: "name", ";": "comment" } as const)[event.key.toLowerCase()] ?? null;

/** The keys for a name in a list: its uses, or a name or comment of someone's own. */
export function pressOnName(page: Page, event: KeyboardEvent, address: number, bank: number | null = null): void {
  if (event.ctrlKey || event.metaKey || event.altKey) return;
  const field = fieldFor(event);
  if (field) page.note(address, field, bank);
  else if (event.key.toLowerCase() === "x") page.askUses(address, bank);
  else return;
  event.preventDefault();
}

/** Go to the address that the chosen line names. */
export function followJump(machine: Shown, page: Page): string {
  const { line } = page.code;
  const target = line === null ? null : page.placeNamedBy(line);
  if (!target) return "";
  page.goToCode(target.address, null, target.segment);
  return `Now at ${machine.panels.describePlace(target.address)}.`;
}

/** The keys that mean the same in the code, its graph and its source. The arrow keys are up to each. */
export function pressInCode(machine: Shown, page: Page, event: KeyboardEvent, isGraph = false): Done {
  if (event.ctrlKey || event.metaKey || event.altKey) return null;
  const { subject } = page;
  const command = letterFor(event);
  const isPc = machine.kind === "pc";
  // One instruction is the least that a PC does.
  if (command === "cycle" && isPc) return null;
  if (command) act(machine, command, event.repeat);
  else if (event.key === " ") {
    if (!event.repeat && !isPc) page.turnTo(isGraph ? "code" : "graph");
  } else if (event.key === "Enter") return followJump(machine, page);
  else if (event.key === "Escape") {
    page.leave();
    return `Now at ${machine.panels.describePlace(page.place)}.`;
  } else {
    if (subject === null) return null;
    const key = event.key.toLowerCase();
    // Names, and what uses what, are only for the other computers so far.
    const field = isPc ? null : fieldFor(event);
    if (field) page.note(subject, field);
    else if (key === "b") return toggle(machine, subject);
    else if (key === "u" && page.code.line !== null && !machine.lockedUp) machine.runTo(subject);
    else if (key === "x" && !isPc) {
      // With Shift, about the line itself: its name, or where it is if something goes there, or else its routine.
      const own = machine.names.at(subject) || page.uses.has(subject) ? subject : (machine.names.routineStart(subject) ?? subject);
      page.askUses(event.shiftKey ? own : (page.targetOf(subject) ?? own));
    } else return null;
  }
  return "";
}
