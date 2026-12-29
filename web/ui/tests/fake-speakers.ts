import { SoundQueue } from "../src/lib/sound-queue";
import type { Speakers } from "../src/lib/speakers";

const PIECE = 128;

/**
 * Speakers that remember what they were given. They have the queue that the real
 * ones do, and take samples from it as time passes.
 */
export class FakeSpeakers implements Speakers {
  readonly samplesPerSecond: number;
  running = false;
  /** What a browser that won't play sound does. */
  refuses = false;
  onwaiting: ((seconds: number | null) => void) | null = null;
  heard: number[] = [];
  resumed = 0;
  rested = 0;
  #queue: SoundQueue;
  #pieces = 0;
  /** Samples that are due, but too few for a piece. */
  #due = 0;

  constructor(samplesPerSecond = 48_000) {
    this.samplesPerSecond = samplesPerSecond;
    this.#queue = new SoundQueue(samplesPerSecond);
  }

  resume(): void {
    this.resumed++;
    if (!this.refuses) this.running = true;
  }

  rest(): void {
    this.rested++;
    this.running = false;
  }

  add(samples: Float32Array): void {
    this.#queue.add(samples);
  }

  stop(): void {
    this.#queue.stop();
  }

  /** Let time pass for the speakers. */
  pass(seconds: number): void {
    if (!this.running) return;
    this.#due += seconds * this.samplesPerSecond;
    for (; this.#due >= PIECE; this.#due -= PIECE) {
      const piece = new Float32Array(PIECE);
      this.#queue.fill(piece);
      this.heard.push(...piece);
      if (++this.#pieces % 8 === 0) {
        this.onwaiting?.(this.#queue.playing ? this.#queue.waiting / this.samplesPerSecond : null);
      }
    }
  }
}
