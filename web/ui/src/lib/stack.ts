import type { C64 } from "emu6502-wasm";
import type { Names } from "./names";

export interface StackEntry {
  address: number;
  value: number;
  /** If this and the next byte were left by a `JSR`, where `RTS` goes back to. */
  returnsTo: { address: number; where: string } | null;
}

const JSR = 0x20;

/** What is on the stack, last thing pushed first. */
export function stackEntries(c64: C64, names: Names, count: number): StackEntry[] {
  const top = 0x0100 + c64.cpu.sp + 1;
  const bytes = c64.peekRange(top, 0x0200 - top);
  const regions = c64.regions();
  const entries: StackEntry[] = [];
  let paired = false;
  for (let index = 0; index < Math.min(bytes.length, count); index++) {
    let returnsTo: StackEntry["returnsTo"] = null;
    if (!paired && index + 1 < bytes.length) {
      // JSR leaves the address of its own last byte. The stack doesn't say
      // what put a byte there, so look for a JSR in the right place.
      const last = bytes[index] | (bytes[index + 1] << 8);
      if (c64.peek((last - 2) & 0xffff) === JSR) {
        const address = (last + 1) & 0xffff;
        returnsTo = { address, where: names.whereIs(address, regions) };
      }
    }
    paired = returnsTo !== null;
    entries.push({ address: top + index, value: bytes[index], returnsTo });
  }
  return entries;
}
