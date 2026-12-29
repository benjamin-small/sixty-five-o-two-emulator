/** How many seconds of sound to keep waiting, so that a late refresh isn't heard. */
export const TARGET = 0.05;
/** With more than this many waiting, sound would be late for what is on the screen. */
export const MOST = 0.1;
/** How many seconds a fade takes. A sound cut off in the middle of a wave clicks. */
export const FADE = 0.005;

/**
 * The samples on their way to the speakers. The page adds some on every refresh, and the
 * browser takes a few at a time, far more often. It runs in the browser's
 * sound thread, and knows nothing about it, so that it can be tested anywhere.
 */
export class SoundQueue {
  /** Whether it is giving out what was added. If not, it waits until there is enough. */
  playing = false;
  /** How many samples are waiting. */
  waiting = 0;

  #pieces: Float32Array[] = [];
  /** How far into the first piece it is. */
  #at = 0;
  /** How loud it is, from 0 to 1, as it fades in. */
  #loudness = 0;
  /** What to finish with, fading out, while something else may have begun. */
  #ending: number[] = [];
  /** The last sample given out, without what is ending. */
  #last = 0;

  readonly #target: number;
  readonly #most: number;
  readonly #fade: number;

  constructor(samplesPerSecond: number) {
    [this.#target, this.#most, this.#fade] = [TARGET, MOST, FADE].map((time) => Math.round(time * samplesPerSecond));
  }

  /** Whether nothing is left to hear. */
  get silent(): boolean {
    return !this.playing && this.#ending.length === 0;
  }

  /** Add samples behind the others. If that is too many, the oldest go. */
  add(samples: Float32Array): void {
    if (samples.length === 0) return;
    this.#pieces.push(samples);
    this.waiting += samples.length;
    if (this.waiting <= this.#most) return;
    if (this.playing) this.#fadeOut();
    while (this.waiting > this.#target) this.#take();
  }

  /** Fade out, and forget what was waiting. */
  stop(): void {
    if (this.playing) this.#fadeOut();
    this.playing = false;
    this.#pieces = [];
    this.waiting = this.#at = 0;
  }

  /** Give the speakers their next samples. */
  fill(output: Float32Array): void {
    if (!this.playing && this.waiting >= this.#target) {
      this.playing = true;
      this.#loudness = 0;
    }
    for (let index = 0; index < output.length; index++) {
      if (this.playing && this.waiting === 0) {
        this.#fadeOut();
        this.playing = false;
      }
      this.#last = 0;
      if (this.playing) {
        this.#loudness = Math.min(1, this.#loudness + 1 / this.#fade);
        this.#last = this.#take() * this.#loudness;
      }
      output[index] = this.#last + (this.#ending.shift() ?? 0);
    }
  }

  #take(): number {
    const sample = this.#pieces[0][this.#at++];
    this.waiting--;
    if (this.#at === this.#pieces[0].length) {
      this.#pieces.shift();
      this.#at = 0;
    }
    return sample;
  }

  /** Let what is playing fade, over the samples that come next, or its last one held. */
  #fadeOut(): void {
    const ending: number[] = [];
    for (let left = this.#fade - 1; left > 0; left--) {
      if (this.waiting > 0) this.#last = this.#take() * this.#loudness;
      ending.push(this.#last * (left / this.#fade) + (this.#ending[ending.length] ?? 0));
    }
    this.#ending = ending;
    this.#loudness = 0;
  }
}
