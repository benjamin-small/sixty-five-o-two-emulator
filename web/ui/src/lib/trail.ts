import type { Call } from "emu6502-wasm";
import { hex4 } from "./hex";
import { named, type ListingLine } from "./listing";
import type { Machine } from "./machine.svelte";

/** One step on the way to where the processor is. */
export interface Step {
  /** The line of code it is about. */
  address: number;
  /** The routine that line is in. */
  where: string;
  what: string;
}

/** The routine it is in now, what called that, and so on. */
export function howItGotHere({ c64, names }: Machine): Step[] {
  const regions = c64.regions();
  const step = (address: number, what: string) => ({
    address,
    where: names.whereIs(address, regions) || hex4(address),
    what,
  });
  const describe = ({ kind, from, to }: Call) => {
    if (kind === "irq" || kind === "nmi") return `was interrupted at ${hex4(from)}`;
    return kind === "brk" ? `ran BRK at ${hex4(from)}` : `called ${names.at(to) || hex4(to)} at ${hex4(from)}`;
  };
  return [
    step(c64.currentInstruction(), "now"),
    ...c64.calls.reverse().map((call) => step(call.from, describe(call))),
  ];
}

/** The latest instructions that ran, last one last. */
export function lastInstructions({ c64, names }: Machine, count: number): ListingLine[] {
  return c64.recentInstructions(count).map((line) => named(line, names));
}
