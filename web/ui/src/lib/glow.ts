/** How many blocks memory is divided into for the strip in the Play view. */
export const BLOCKS = 512;

/** Time for a glow to fade to a twentieth, in milliseconds. */
const FADE_MS = 333;
/** Dimmer than this can't be seen, and counts as dark. */
const DARK = 0.01;

/** How brightly each part of memory glows, from 0 to 1. */
export class Glow {
  readonly fetches: Float32Array;
  readonly reads: Float32Array;
  readonly writes: Float32Array;

  /** Divide all 64K into so many equal parts. */
  constructor(parts = BLOCKS) {
    this.fetches = new Float32Array(parts);
    this.reads = new Float32Array(parts);
    this.writes = new Float32Array(parts);
  }

  /** Let everything fade for a while. */
  fade(ms: number): void {
    const keep = 0.05 ** (ms / FADE_MS);
    for (const levels of [this.fetches, this.reads, this.writes]) {
      for (let part = 0; part < levels.length; part++) {
        if (levels[part] === 0) continue;
        const level = levels[part] * keep;
        levels[part] = level < DARK ? 0 : level;
      }
    }
  }

  clear(): void {
    for (const levels of [this.fetches, this.reads, this.writes]) levels.fill(0);
  }

  /** Light the parts that were used, from counts for all 64K addresses. */
  light(counts: Record<"fetches" | "reads" | "writes", Uint32Array>): void {
    for (const kind of ["fetches", "reads", "writes"] as const) {
      const used = counts[kind];
      const levels = this[kind];
      const size = used.length / levels.length;
      for (let address = 0; address < used.length; address++) {
        if (used[address] !== 0) levels[(address / size) | 0] = 1;
      }
    }
  }
}
