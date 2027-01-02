import { describePlace } from "./breakpoints";
import type { Machine } from "./machine.svelte";
import type { Field, Page } from "./page.svelte";
import { act, letterFor } from "./shortcuts";

/** What a key press did: something to tell a screen reader, or nothing worth saying. Null if it did nothing. */
type Done = string | null;

/** The keys that are about the chosen line, in small letters. */
export const ABOUT_A_LINE = ["enter", "b", "u", "x", "n", ";"];

/** Add a breakpoint at a line, or take it away, and say which. */
export function toggle(machine: Machine, address: number): string {
  const place = describePlace(machine, address);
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
export function followJump(machine: Machine, page: Page): string {
  const { line } = page.code;
  const target = line === null ? null : page.targetOf(line);
  if (target === null) return "";
  page.goToCode(target);
  return `Now at ${describePlace(machine, target)}.`;
}

/** The keys that mean the same in the code, its graph and its source. The arrow keys are up to each. */
export function pressInCode(machine: Machine, page: Page, event: KeyboardEvent, isGraph = false): Done {
  if (event.ctrlKey || event.metaKey || event.altKey) return null;
  const { subject } = page;
  const command = letterFor(event);
  if (command) act(machine, command, event.repeat);
  else if (event.key === " ") {
    if (!event.repeat) page.turnTo(isGraph ? "code" : "graph");
  } else if (event.key === "Enter") return followJump(machine, page);
  else if (event.key === "Escape") {
    page.leave();
    return `Now at ${describePlace(machine, page.place)}.`;
  } else {
    if (subject === null) return null;
    const key = event.key.toLowerCase();
    const field = fieldFor(event);
    if (field) page.note(subject, field);
    else if (key === "b") return toggle(machine, subject);
    else if (key === "u" && page.code.line !== null && !machine.lockedUp) machine.runTo(subject);
    else if (key === "x") {
      // With Shift, about the line itself: its name, or where it is if something goes there, or else its routine.
      const own = machine.names.at(subject) || page.uses.has(subject) ? subject : (machine.names.routineStart(subject) ?? subject);
      page.askUses(event.shiftKey ? own : (page.targetOf(subject) ?? own));
    } else return null;
  }
  return "";
}
