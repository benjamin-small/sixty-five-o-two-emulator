import type { Use } from "emu6502-wasm";
import { hex4 } from "./hex";
import type { Machine } from "./machine.svelte";
import type { Variable } from "./names";
import type { Page } from "./page.svelte";

/** What each kind of use does, in a word that goes before what it uses. */
export const DOES: Record<Use["kind"], string> = {
  call: "calls", jump: "jumps", branch: "branches", read: "reads", write: "writes", change: "changes",
};

/** Whether a use can leave a new value there. */
export const writes = ({ kind }: Use) => kind === "write" || kind === "change";

/** Where an instruction is: how far into its routine, or its address. */
export const whereIn = ({ names }: Machine, address: number) => names.offset(address) || hex4(address);

/** Something that a routine uses. */
export interface UsedHere extends Variable {
  /** Which of its bytes the routine would get to with X or Y as they are, counting from 0. */
  pointedAt: number[];
}

/** The variables and tables that a routine names, in the order it does. Null outside of any routine. */
export function usedHere(machine: Machine, page: Page, place: number): UsedHere[] | null {
  const { computer, names } = machine;
  const routine = names.routineAt(place);
  if (!routine) return null;
  const isIn = (address: number) => routine.first <= address && address <= routine.last;
  const found = new Map<number, UsedHere>();
  const uses = [...page.uses.values()].flat().filter(({ by, kind }) => isIn(by) && kind !== "call" && kind !== "jump" && kind !== "branch");
  // Elsewhere, X and Y have to do with something else.
  const { cpu, at } = machine.look;
  const isHere = !machine.running && isIn(at);
  for (const { by, address } of uses.sort((one, other) => one.by - other.by)) {
    // Counting from 1, a program names the byte before its list.
    const it = names.holding(address) ?? names.holding(address + 1);
    if (!it) continue;
    const used = found.get(it.address) ?? { ...it, pointedAt: [] };
    found.set(it.address, used);
    const { text, bytes } = computer.disassemble(by, 1)[0];
    const [, index] = /\$[0-9A-F]+,([XY])$/.exec(text) ?? [];
    if (!isHere || !index) continue;
    // On the zero page it goes around, back to 0000.
    const most = bytes.length === 2 ? 0xff : 0xffff;
    const item = ((address + (index === "X" ? cpu.x : cpu.y)) & most) - it.address;
    if (item >= 0 && item < it.size && !used.pointedAt.includes(item)) used.pointedAt.push(item);
  }
  return [...found.values()];
}
