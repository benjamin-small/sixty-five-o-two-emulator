import { Nes, type RegisterWrite } from "emu6502-wasm";
import { describeApuVoices, describeApuWrite } from "./apu";
import type { Computer } from "./computers";
import type { Order, VoiceNow } from "./notes";
import { describeSidVoices, describeSidWrite } from "./sid";

/** What each voice plays now, in the order of `computer.voices`. */
export const describeVoices = (computer: Computer): VoiceNow[] =>
  computer instanceof Nes ? describeApuVoices(computer) : describeSidVoices(computer);

/** The latest writes to the sound chip, oldest first, as the chip keeps them. */
export const writesOf = (computer: Computer): RegisterWrite[] => (computer instanceof Nes ? computer.apu : computer.sid).writes;

/** The C64 has its sound chip from here, and the NES below it. */
const C64_CHIP = 0xd400;

/** What the chip was told, latest first. `writes` are oldest first. */
export function describeWrites(writes: RegisterWrite[]): Order[] {
  const describe = (write: RegisterWrite) => (write.address >= C64_CHIP ? describeSidWrite : describeApuWrite);
  return writes.map((write, index) => ({ write, words: describe(write)(write, writes.slice(0, index)) })).reverse();
}
