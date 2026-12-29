import { TARGET } from "./sound-queue";

/** The most to change how many samples are made. Pitch changes by as much. */
const MOST_CHANGE = 0.005;
/** How much of that to use for how far off it is. */
const STRENGTH = 0.05;
/** How long to take an average over, in seconds, as each refresh comes in a lump. */
const CALM = 0.8;

/**
 * Keeps the page and the sound card together. Each has a clock of its own, and no two
 * run at quite the same speed: after some minutes there would be too much sound
 * waiting, or none. So when little is waiting, this asks for slightly more samples than
 * the time needs, and when a lot is, for slightly fewer.
 */
export class SoundClock {
  #average = TARGET;

  /**
   * How many samples to make, as a share of what the time needs. It is told how
   * many seconds of sound are waiting, and how many passed since the last call.
   */
  share(waiting: number, passed: number): number {
    this.#average += (waiting - this.#average) * (1 - Math.exp(-passed / CALM));
    const short = (TARGET - this.#average) / TARGET;
    return 1 + Math.max(-MOST_CHANGE, Math.min(MOST_CHANGE, short * STRENGTH));
  }

  /** Forget what was waiting, as the sound stopped. */
  restart(): void {
    this.#average = TARGET;
  }
}
