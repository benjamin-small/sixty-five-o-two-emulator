/** Less than this many cycles is as good as none. */
const FORGOTTEN = 0.01;

/** Which routines have used the most time lately. */
export class Profile {
  /** How many clock cycles it takes to half forget. The page has it be a second. */
  halfLife = 985_248;
  #cycles = new Map<string, number>();

  /** Note that a routine was running for some clock cycles. */
  add(name: string, cycles: number): void {
    this.#cycles.set(name, (this.#cycles.get(name) ?? 0) + cycles);
  }

  /** Let older work count for less, after some cycles have gone by. */
  pass(cycles: number): void {
    const keep = 0.5 ** (cycles / this.halfLife);
    for (const [name, spent] of this.#cycles) {
      if (spent * keep < FORGOTTEN) this.#cycles.delete(name);
      else this.#cycles.set(name, spent * keep);
    }
  }

  clear(): void {
    this.#cycles.clear();
  }

  /** The busiest routines, with the share of all the time each one took. */
  busiest(count: number): { name: string; share: number }[] {
    const total = [...this.#cycles.values()].reduce((sum, spent) => sum + spent, 0);
    return [...this.#cycles]
      .sort(([, one], [, other]) => other - one)
      .slice(0, count)
      .map(([name, spent]) => ({ name, share: spent / total }));
  }
}
