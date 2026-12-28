import type { C64, Call } from "emu6502-wasm";
import type { Names } from "./names";

export interface StackEntry {
  address: number;
  value: number;
  /** If a call or an interrupt left this and the next byte, where it goes back to. */
  returnsTo: { address: number; where: string } | null;
  /** Whether these are the flags from before an interrupt. */
  isFlags: boolean;
}

/** The top of the stack's memory. */
const PAGE = 0x0100;

/**
 * What is on the stack, last thing pushed first. The stack itself doesn't say
 * what put a byte there, so this goes by the debugger's record of calls.
 */
export function stackEntries(c64: C64, names: Names, count: number): StackEntry[] {
  const top = PAGE + c64.cpu.sp + 1;
  const bytes = c64.peekRange(top, 2 * PAGE - top);
  const regions = c64.regions();
  // Every call pushes a return address, high byte first. All but JSR then push
  // the flags. JSR's address is that of its own last byte.
  const returns = new Map<number, Call>();
  const flags = new Set<number>();
  for (const call of c64.calls) {
    returns.set(PAGE + call.sp - 1, call);
    if (call.kind !== "subroutine") flags.add(PAGE + call.sp - 2);
  }
  return Array.from(bytes.subarray(0, count), (value, index) => {
    const address = top + index;
    const call = returns.get(address);
    let returnsTo: StackEntry["returnsTo"] = null;
    if (call && index + 1 < bytes.length) {
      const pushed = value | (bytes[index + 1] << 8);
      const back = (pushed + (call.kind === "subroutine" ? 1 : 0)) & 0xffff;
      returnsTo = { address: back, where: names.whereIs(back, regions) };
    }
    return { address, value, returnsTo, isFlags: flags.has(address) };
  });
}
