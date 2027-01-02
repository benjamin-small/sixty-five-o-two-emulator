import type { Breakpoint, Condition, Goal, NewBreakpoint } from "emu6502-wasm";
import { parseCondition } from "emu6502-wasm";
import { hex2, hex4, parseHex } from "./hex";
import { named } from "./listing";
import { isSameBank, placeName } from "./notebook";
import type { Machine, Stop } from "./machine.svelte";
import type { Names, Place } from "./names";

export type When = Breakpoint["when"];

/** What a breakpoint can wait for, in words that finish "Pause…". */
export const WHENS: Record<When, string> = {
  run: "before it runs",
  read: "when it is read",
  written: "when it is written",
  changed: "when it changes",
};

export interface Range {
  first: number;
  last: number;
  /** The bank that has to be showing there. Without one, any will do. */
  bank?: number | null;
}

type Watched = Range & { when: When | "asked" };

/** Whether two breakpoints wait for the same thing at the same place. */
export const isSame = (one: Watched, other: Watched) =>
  one.first === other.first && one.last === other.last && one.when === other.when
  && (one.bank ?? null) === (other.bank ?? null);

/** The breakpoint someone gets by clicking beside a line of code. */
export const isAtLine = (it: Watched, address: number, bank: number | null = null) =>
  isSame(it, { first: address, last: address, when: "run", bank });

/** Whether a line pauses always, only sometimes as it has a condition, or not for now. Empty without a breakpoint. */
export type Stops = "always" | "sometimes" | "off" | "";

/** What the breakpoints at a line come to. */
export function stopsOf(all: { enabled: boolean; condition: unknown }[]): Stops {
  const on = all.find((it) => it.enabled);
  if (on) return on.condition ? "sometimes" : "always";
  return all.length > 0 ? "off" : "";
}

/** The breakpoints for when something from one address to another runs: what they come to, and where a click takes one away. */
export function stopsAt({ breakpoints, computer }: Machine, first: number, last = first): { stop: Stops; stopsAt: number | undefined } {
  const bank = computer.bankAt(first);
  const here = breakpoints.filter((it) => it.when === "run" && it.first <= last && first <= it.last && (it.bank ?? bank) === bank);
  return { stop: stopsOf(here), stopsAt: here.find((it) => it.first === it.last)?.first };
}

/**
 * Read a name, an address, or the first and last of several: `0200-02FF`. With
 * a number before it, as in `3:8123`, it is only about that bank.
 */
export function readRange(names: Names, text: string): Range {
  const [, inBank, rest = text] = /^\s*(\d{1,3}):(.*)$/.exec(text) ?? [];
  const bank = inBank === undefined ? null : Number(inBank);
  if (bank !== null && bank >= names.bankCount) {
    const has = names.bankCount > 0 ? `It has banks 0 to ${names.bankCount - 1}.` : "Nothing here is divided into banks.";
    throw new Error(`'${text.trim()}' asks for bank ${bank}. ${has}`);
  }
  const read = (part: string): Place => {
    const found = names.locate(part, bank);
    if (found) return { address: found.address, bank: bank ?? found.bank };
    const elsewhere = names.locate(part);
    if (elsewhere) throw new Error(`'${part.trim()}' is at ${placeName(elsewhere)}, not in bank ${bank}.`);
    const address = parseHex(part, 4);
    if (address !== null) return { address, bank };
    const kinds = names.all().length > 0 ? "a name or a" : "a";
    throw new Error(`'${part.trim()}' is not ${kinds} hexadecimal address from 0000 to FFFF.`);
  };
  const parts = rest.split("-");
  const [first, last = first, ...more] = parts.map(read);
  if (more.length > 0) throw new Error(`'${text}' has more than a first and a last address.`);
  if (!isSameBank(first.bank, last.bank)) {
    throw new Error(`'${parts[0].trim()}' is at ${placeName(first)} and '${parts[1].trim()}' at ${placeName(last)}, which are never there together.`);
  }
  if (first.address > last.address) throw new Error(`${text} ends before it starts.`);
  const only = first.bank ?? last.bank;
  return { first: first.address, last: last.address, ...(only === null ? {} : { bank: only }) };
}

/** The place a breakpoint watches: a name if it has one, or addresses. */
export function describeRange(names: Names, { first, last, bank = null }: Range): string {
  const name = first === last && names.at(first, bank);
  if (name) return bank === null ? name : `${name} in bank ${bank}`;
  return `${bank === null ? "" : `${bank}:`}${hex4(first)}${first === last ? "" : `-${hex4(last)}`}`;
}

/** Read a condition such as `lives < 2`, where names work too. */
export function readCondition({ names }: Machine, text: string): Condition {
  // It reads whatever shows at the time.
  const what = text.split(/[=<>!]/)[0].trim();
  const place = names.locate(what);
  if (place && place.bank !== null) {
    throw new Error(`'${what}' is only in bank ${place.bank}, and a condition reads whichever bank shows. To do that, use its address, ${hex4(place.address)}.`);
  }
  try {
    return parseCondition(text, names.labels());
  } catch (error) {
    // The library's messages are parts of sentences.
    const { message } = error as Error;
    throw new Error(`${message[0].toUpperCase()}${message.slice(1)}.`);
  }
}

const FLAGS = ["n", "v", "d", "i", "z", "c"];

/** `lives < 02`, with a name in place of an address where there is one. */
export function describeCondition(names: Names, { subject, comparison, value }: Condition): string {
  const what = typeof subject === "number" ? names.at(subject) || hex4(subject) : subject;
  const digits = subject === "pc" || value > 0xff ? hex4(value) : hex2(value);
  return `${what} ${comparison} ${FLAGS.includes(String(subject)) ? value : digits}`;
}

/** What a breakpoint waits for: `Before it runs, if x = 05`. */
export function describeWhen(names: Names, { when, condition }: Breakpoint): string {
  const words = WHENS[when][0].toUpperCase() + WHENS[when].slice(1);
  return condition ? `${words}, if ${describeCondition(names, condition)}` : words;
}

/** What to say when someone adds one: `Will pause when 000A (lives) changes`. */
export function promise(machine: Machine, it: NewBreakpoint & Range & { when: When }): string {
  const isHere = it.first === it.last && machine.names.isShowing({ address: it.first, bank: it.bank ?? null });
  const place = isHere ? describePlace(machine, it.first) : describeRange(machine.names, it);
  if (it.when === "run") return `Will pause at ${place}`;
  return `Will pause when ${place} ${it.when === "changed" ? "changes" : `is ${it.when}`}`;
}

/** `09AC (bank_pellets)`, or `09AF (in bank_pellets)` further on. */
export function describePlace({ names, computer }: Machine, address: number): string {
  const bank = computer.bankAt(address);
  const isIn = bank === undefined || !names.dependsOnBank(address) ? "" : `, in bank ${bank}`;
  const exact = names.at(address);
  if (exact) return `${hex4(address)} (${exact}${isIn})`;
  const area = names.whereIs(address, computer.regions());
  return area ? `${hex4(address)} (in ${area})` : hex4(address);
}

/** What an instruction was part of: a routine if that has a name, or else its address. */
export function describeMaker(
  { names, computer }: Machine,
  { instruction, instruction_bank: bank }: { instruction: number | null; instruction_bank: number | null },
): string {
  if (instruction === null) return "hand";
  if (names.isShowing({ address: instruction, bank }) && names.routineStart(instruction) !== null) {
    return names.whereIs(instruction, computer.regions());
  }
  return `${bank === null ? "" : `${bank}:`}${hex4(instruction)}`;
}

/** Why it paused by itself. */
export function describeStop(machine: Machine, stop: Stop): string {
  const { computer, names } = machine;
  const code = (address: number) => named(computer.disassemble(address, 1)[0], names).text;
  if (stop.reason === "jammed") {
    return `The processor locked up at ${describePlace(machine, stop.address)}. Use jump or reset to free it.`;
  }
  const { when, hit } = stop;
  if (when === "run") return `Paused at ${describePlace(machine, stop.address)}: ${code(stop.address)}`;
  const [from, to] = [hex2(hit.from!), hex2(hit.to!)];
  const did = { read: `was read as ${to}`, written: `was written with ${to}`, changed: `changed from ${from} to ${to}` };
  const what = `Paused: ${describePlace(machine, hit.address)} ${did[when]}`;
  if (hit.by === "interrupt") return `${what} by an interrupt starting.`;
  if (typeof hit.by !== "number") return `${what} by itself, not by an instruction.`;
  return `${what} by ${code(hit.by)}, at ${describePlace(machine, hit.by)}.`;
}

/** What a step that is taking a while is waiting for. */
export function describeGoal(machine: Machine, { kind, address }: Goal): string {
  if (address === null) return "Finishing the step.";
  const place = describePlace(machine, address);
  if (kind === "over") return `Stepping over. It pauses when the routine returns to ${place}.`;
  if (kind === "out") return `Stepping out. It pauses when this routine returns to ${place}.`;
  return `Running to ${place}.`;
}
