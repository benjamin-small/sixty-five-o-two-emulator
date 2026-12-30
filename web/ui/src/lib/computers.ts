import { type BusCycle, C64, Nes, type Program } from "emu6502-wasm";
import { awaited, CYCLES } from "./video";

/** What the page can run. They share every method the panels use. */
export type Computer = C64 | Nes;
export type ComputerName = Program["computer"];

/** What the page needs to know about a computer besides its class. */
interface Description {
  /** What people call it. */
  name: string;
  /** How many clock cycles it takes to draw a picture, borders and all. */
  pictureCycles: number;
  /** Something to try in the console when a program suggests nothing. */
  suggestions: string[];
}

/** To add a computer, describe it here. */
export const COMPUTERS: Record<ComputerName, Description> = {
  c64: { name: "C64", pictureCycles: 312 * 63, suggestions: ["regs", "mem d020 1", "voices"] },
  nes: { name: "NES", pictureCycles: Math.ceil((262 * 341) / 3), suggestions: ["regs", "banks", "voices"] },
};

export const nameOf = (computer: Computer): ComputerName => (computer instanceof Nes ? "nes" : "c64");
export const describe = (computer: Computer): Description => COMPUTERS[nameOf(computer)];

/** About how many clock cycles are left until the picture is finished. */
export function cyclesLeft(computer: Computer): number {
  if (computer instanceof C64) {
    const { line, cycle } = computer.vic;
    return (312 - line) * 63 - cycle || COMPUTERS.c64.pictureCycles;
  }
  // It finishes the picture after line 239, and counts lines on from there.
  const { line, dot } = computer.ppu;
  return Math.floor((((240 - line + 262) % 262 || 262) * 341 - dot) / 3);
}

/** What a cycle in which the processor was held up was for. */
export function describeWait(computer: Computer, { cycle, other }: BusCycle): string {
  if (computer instanceof C64) {
    const { vic, cpu } = computer;
    const ago = cpu.cycles - 1 - cycle;
    // What the chip did longer ago than one line isn't kept.
    const why = ago < CYCLES ? awaited(vic, ((vic.cycle - 1 - ago + CYCLES) % CYCLES) + 1) : null;
    if (why === null) return "waiting for the video chip";
    return why === "row" ? "waiting while a new row is fetched" : `waiting for sprite ${why}`;
  }
  return other ? "copying, while the processor waits" : "waiting for a copy to start";
}
