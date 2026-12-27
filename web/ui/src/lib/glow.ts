/** How many blocks memory is divided into, and the bytes in each. */
export const BLOCKS = 512;
const BLOCK_SIZE = 0x10000 / BLOCKS;

/** Time for a glow to fade to a twentieth, in milliseconds. */
const FADE_MS = 333;

/** How brightly each block of memory glows, from 0 to 1. */
export class Glow {
  readonly fetches = new Float32Array(BLOCKS);
  readonly reads = new Float32Array(BLOCKS);
  readonly writes = new Float32Array(BLOCKS);

  /** Let everything fade for a while. */
  fade(ms: number): void {
    const keep = 0.05 ** (ms / FADE_MS);
    for (const levels of [this.fetches, this.reads, this.writes]) {
      for (let block = 0; block < BLOCKS; block++) levels[block] *= keep;
    }
  }

  clear(): void {
    for (const levels of [this.fetches, this.reads, this.writes]) levels.fill(0);
  }

  /** Light the blocks that were used, from counts for all 64K addresses. */
  light(counts: Record<"fetches" | "reads" | "writes", Uint32Array>): void {
    for (const kind of ["fetches", "reads", "writes"] as const) {
      const used = counts[kind];
      for (let address = 0; address < used.length; address++) {
        if (used[address] !== 0) this[kind][(address / BLOCK_SIZE) | 0] = 1;
      }
    }
  }
}
