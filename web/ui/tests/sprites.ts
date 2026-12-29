import type { Machine } from "../src/lib/machine.svelte";

/** A paused C64 at its prompt, with sprite 0 on: a solid yellow block at 100, 100. */
export function spritesOn(machine: Machine): void {
  machine.startAtPrompt();
  machine.pause();
  const { c64 } = machine;
  c64.writeRam(0x0340, new Uint8Array(63).fill(0xff));
  c64.writeRam(0x07f8, new Uint8Array(8).fill(0x0d));
  for (const [address, value] of [[0xd000, 100], [0xd001, 100], [0xd027, 7], [0xd015, 1]]) c64.busWrite(address, value);
  for (let frame = 0; frame < 2; frame++) c64.runFrame();
}

/** Run to the end of a cycle on a line. */
export function stopAt(machine: Machine, line: number, cycle: number): void {
  const { c64 } = machine;
  do c64.tick();
  while (c64.vic.line !== line || c64.vic.cycle !== cycle);
}
