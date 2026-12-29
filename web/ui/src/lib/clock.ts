/** After a gap this long, carry on from here instead of catching up. */
const LONGEST_CATCH_UP_MS = 500;

/**
 * Works out how many clock cycles the machine owes. It goes by the time that has
 * passed, not by counting refreshes, so every screen plays at the same speed.
 */
export class Clock {
  #last: number | null = null;
  #fraction = 0;

  /** The cycles to run for the time since the last call. */
  advance(now: number, cyclesPerSecond: number): number {
    const passed = this.#last === null ? 0 : now - this.#last;
    this.#last = now;
    if (passed <= 0 || passed > LONGEST_CATCH_UP_MS) return 0;
    const owed = this.#fraction + (passed * cyclesPerSecond) / 1000;
    // Rounding errors shouldn't turn a whole cycle into 0.9999999.
    const whole = Math.floor(owed + 1e-6);
    this.#fraction = Math.max(0, owed - whole);
    return whole;
  }

  /** Forget the time since the last call, after a pause. */
  restart(): void {
    this.#last = null;
    this.#fraction = 0;
  }
}
