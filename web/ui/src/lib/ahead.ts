import type { Ahead, BusCycle, CpuState, FlagsState } from "emu6502-wasm";
import { describePlace } from "./breakpoints";
import { describeWait } from "./computers";
import { hex2, hex4 } from "./hex";
import { named } from "./listing";
import type { Machine } from "./machine.svelte";

/** Each flag by its letter, in the order the processor keeps them. */
export const FLAG_LETTERS: [string, keyof FlagsState][] = [
  ["N", "negative"], ["V", "overflow"], ["D", "decimal"], ["I", "interrupt_disable"], ["Z", "zero"], ["C", "carry"],
];

/** Every register but the program counter, which always moves. */
const REGISTERS = [["A", "a"], ["X", "x"], ["Y", "y"], ["SP", "sp"]] as const;

/** Cycles that do what an instruction is for, and not something on the way there. */
const POINTS = new Set([
  "PointerLow", "PointerHigh", "Read", "Write", "Push", "PushPcHigh", "PushPcLow", "PushStatus",
  "Pull", "PullStatus", "PullPcLow", "PullPcHigh", "VectorLow", "VectorHigh",
]);

export const plural = (count: number, what: string) => `${count} ${what}${count === 1 ? "" : "s"}`;

/** What the next instruction is, how long it takes, and whether it is a branch that jumps. */
export function summarize(machine: Machine, ahead: Ahead): string {
  const { cpu } = machine.computer;
  if (cpu.current.stage === "Jammed") return "The processor has locked up, so nothing.";
  const waits = ahead.cycles.filter(({ stalled }) => stalled).length;
  const takes = plural(ahead.cycles.length - waits, "cycle");
  const rest = isWhole(cpu) ? "" : "The rest of ";
  if (!ahead.instruction) return `${rest}${nameOfInterrupt(ahead)} interrupt takes ${takes}.`;
  const jumps = ahead.takes_branch === null ? "" : ahead.takes_branch ? ", and jumps" : ", and doesn't jump";
  const end = ahead.cpu.current.stage === "Jammed" ? ", and locks up the processor" : jumps;
  return `${rest}${named(ahead.instruction, machine.names).text} takes ${takes}${end}.`;
}

/** What it reads, writes and changes, a row for each. */
export function effects({ computer, names }: Machine, ahead: Ahead): { what: string; does: string; name: string }[] {
  const { cpu } = computer;
  const after = ahead.cpu;
  const row = (what: string, does: string, name = "") => ({ what, does, name });
  const rows = ahead.cycles.filter(isPoint).map(({ address, value, is_write }) =>
    row(hex4(address), `${is_write ? "written" : "read"} ${hex2(value)}`, names.at(address)));
  if (after.current.stage !== "Jammed" && after.pc !== below(ahead)) rows.push(row("PC", `to ${hex4(after.pc)}`, names.at(after.pc)));
  for (const [name, register] of REGISTERS) {
    if (cpu[register] !== after[register]) rows.push(row(name, `${hex2(cpu[register])} to ${hex2(after[register])}`));
  }
  for (const [letter, flag] of FLAG_LETTERS) {
    if (cpu.flags[flag] !== after.flags[flag]) rows.push(row(letter, `${Number(cpu.flags[flag])} to ${Number(after.flags[flag])}`));
  }
  return rows;
}

/** What the page says will happen next. */
export interface Next {
  /** The instruction, with names. Empty for an interrupt. */
  code: string;
  /** Whether it has begun. */
  begun: boolean;
  /** What it will do, in order. */
  says: string[];
}

/** The same in words, for someone who is learning what each instruction does. */
export function describeNext(machine: Machine): Next {
  const { computer, names } = machine;
  const { cpu } = computer;
  if (cpu.current.stage === "Jammed") {
    return { code: "", begun: false, says: ["The processor has locked up. Only a reset, or a new PC, gets it going again."] };
  }
  const ahead = computer.lookAhead();
  const { instruction, cycles } = ahead;
  const place = (address: number) => describePlace(machine, address);
  const says: string[] = [];
  if (!instruction) {
    says.push(isWhole(cpu) ? `An interrupt (${nameOfInterrupt(ahead)}) comes first.` : `The rest of an interrupt (${nameOfInterrupt(ahead)}).`);
  }
  says.push(...access(machine, ahead));
  const code = instruction ? named(instruction, names).text : "";
  const goes = after(ahead, place);
  if (goes) says.push(goes);
  const changes = describeChanges(cpu, ahead);
  if (changes) says.push(changes);
  else if (instruction && !goes && !cycles.some(({ is_write }) => is_write)) says.push("no register or flag changes");
  const held = cycles.filter(({ stalled }) => stalled);
  if (held.length > 0) says.push(`waits ${plural(held.length, "cycle")} for ${computer.width === 256 ? "a copy" : "the video chip"}`);
  const left = cycles.length - held.length;
  says.push(isWhole(cpu) ? plural(left, "cycle") : `${plural(left, "cycle")} left`);
  return { code, begun: !isWhole(cpu), says };
}

/** What the last clock cycle did. */
export function describeCycle(machine: Machine, last: BusCycle): { did: string; value: string; way: string; address: string; why: string } {
  return {
    did: last.is_write ? "wrote" : "read",
    value: hex2(last.value),
    way: last.is_write ? "to" : "from",
    address: hex4(last.address),
    why: last.stalled ? describeWait(machine.computer, last) : last.purpose,
  };
}

const isPoint = ({ stage, stalled }: BusCycle) => !stalled && POINTS.has(stage);

/** Whether the processor is about to begin something. */
const isWhole = ({ current }: CpuState) => current.stage === "FetchOpcode";

const nameOfInterrupt = ({ interrupt }: Ahead) => (interrupt ?? "").toUpperCase();

/** The address after the instruction, or null for an interrupt. */
const below = ({ instruction }: Ahead) => (instruction ? (instruction.address + instruction.bytes.length) & 0xffff : null);

/** Which of the processor's registers an instruction adds to an address, if any. */
function indexOf(ahead: Ahead): "x" | "y" | null {
  const [, letter] = /,([XY])\)?$/.exec(ahead.instruction?.text ?? "") ?? [];
  return letter ? (letter.toLowerCase() as "x" | "y") : null;
}

/** What it reads from memory or the stack and writes there. */
function access({ computer }: Machine, ahead: Ahead): string[] {
  const { cpu } = computer;
  const { cycles, instruction } = ahead;
  const at = (stage: string) => cycles.find((cycle) => cycle.stage === stage && !cycle.stalled);
  const says: string[] = [];
  const index = indexOf(ahead);
  const [low, high] = [at("PointerLow"), at("PointerHigh")];
  const memory = at("Read") ?? at("Write");

  // Where it finds the address, if it has to look that up.
  if (low && high) {
    const pointer = low.value | (high.value << 8);
    says.push(`the address in ${hex4(low.address)} and ${hex4(high.address)} is ${hex4(pointer)}`);
    if (memory && index === "y") says.push(`${hex4(pointer)} + Y (${hex2(cpu.y)}) is ${hex4(memory.address)}`);
  } else if (memory && index && instruction) {
    const [, digits] = /\$([0-9A-F]+)/.exec(instruction.text)!;
    says.push(`${digits.padStart(4, "0")} + ${index.toUpperCase()} (${hex2(cpu[index])}) is ${hex4(memory.address)}`);
  }
  const [read, write] = [at("Read"), at("Write")];
  if (read && write) says.push(`changes ${hex4(read.address)} from ${hex2(read.value)} to ${hex2(write.value)}`);
  else if (read) says.push(`reads ${hex4(read.address)} and finds ${hex2(read.value)}`);
  else if (write) says.push(`writes ${hex2(write.value)} to ${hex4(write.address)}`);

  const [push, flags] = [at("Push"), at("PushStatus")];
  if (push) says.push(`puts ${hex2(push.value)} on the stack, at ${hex4(push.address)}`);
  const pulled = at("Pull");
  if (pulled) says.push(`takes ${hex2(pulled.value)} off the stack, from ${hex4(pulled.address)}`);
  const pushed = [at("PushPcHigh"), at("PushPcLow")];
  if (pushed[0] && pushed[1]) {
    const back = hex4((pushed[0].value << 8) | pushed[1].value);
    says.push(`puts ${back}${flags ? " and the flags" : ""} on the stack, to find the way back`);
  } else if (flags) says.push(`puts the flags on the stack, at ${hex4(flags.address)}`);
  if (at("PullStatus")) says.push("takes the flags off the stack");
  return says;
}

/** Where the program goes from there, if that isn't the instruction below. */
function after(ahead: Ahead, place: (address: number) => string): string {
  const { cpu, takes_branch: takesBranch, instruction } = ahead;
  if (cpu.current.stage === "Jammed") return "locks up the processor, as this stops it for good";
  const name = instruction?.text.slice(0, 3) ?? "";
  if (takesBranch !== null) {
    const [flag, wanted] = BRANCHES[name];
    // A branch changes no flags.
    const is = Number(cpu.flags[FLAG_LETTERS.find(([letter]) => letter === flag)![1]]);
    return is === wanted ? `${flag} is ${is}, so it jumps to ${place(cpu.pc)}` : `${flag} is ${is}, so it carries on below`;
  }
  if (cpu.pc === below(ahead)) return "";
  if (name === "RTS" || name === "RTI") return `goes back to ${place(cpu.pc)}`;
  return `jumps to ${place(cpu.pc)}`;
}

/** Which flag each branch looks at, and what that has to be for it to jump. */
export const BRANCHES: Record<string, [flag: string, value: number]> = {
  BPL: ["N", 0], BMI: ["N", 1], BVC: ["V", 0], BVS: ["V", 1], BCC: ["C", 0], BCS: ["C", 1], BNE: ["Z", 0], BEQ: ["Z", 1],
};

/** Loads that people wait for an answer from, even if it is what was there. */
const INTO: Record<string, "a" | "x" | "y"> = { LDA: "a", LDX: "x", LDY: "y", PLA: "a" };

function describeChanges(cpu: CpuState, { cpu: then, instruction }: Ahead): string {
  const changes: string[] = [];
  const into = INTO[instruction?.text.slice(0, 3) ?? ""];
  for (const [name, register] of REGISTERS) {
    // Pushing and pulling say so already.
    if (register === "sp" && instruction?.text !== "TXS") continue;
    if (cpu[register] !== then[register]) changes.push(`${name} goes from ${hex2(cpu[register])} to ${hex2(then[register])}`);
    else if (register === into) changes.push(`${name} stays ${hex2(cpu[register])}`);
  }
  for (const [letter, flag] of FLAG_LETTERS) {
    if (cpu.flags[flag] !== then.flags[flag]) changes.push(`${letter} becomes ${Number(then.flags[flag])}`);
  }
  return changes.join(", ");
}
