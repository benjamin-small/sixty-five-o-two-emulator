import { SoundClock } from "./sound-clock";
import { openSpeakers, type Speakers } from "./speakers";

/** How long the browser may take to start sound before the page says that it can't. */
const PATIENCE_MS = 1000;
/** After this many reports that nothing is playing, about a second, let the sound card rest. */
const REST_AFTER = 50;

/**
 * Whether someone wants to hear the machine, and getting what it plays to the speakers.
 * It starts off on every visit, and opens nothing until someone asks. `Machine` says
 * when there is something to hear.
 */
export class Sound {
  /** Whether someone asked for sound. */
  on = $state(false);
  /** Why it can't be heard although someone did, or nothing. */
  problem = $state("");

  #open: () => Promise<Speakers>;
  #speakers: Speakers | null = null;
  #opening = false;
  #clock = new SoundClock();
  /** How many seconds of sound were waiting, by the latest report. Null if none is playing. */
  #waiting: number | null = null;
  /** Whether the speakers have had samples since they were last told to stop. */
  #sending = false;
  #askedAt = 0;
  /** When it began to wait for the browser to start sound. */
  #wokenAt: number | null = null;
  #silentReports = 0;

  constructor(open = openSpeakers) {
    this.#open = open;
  }

  /**
   * Turn it on, or off, or try again if it couldn't be heard. Call this from a click
   * or a key, as browsers allow no sound otherwise.
   */
  toggle(): void {
    if (this.on && !this.problem) return this.turnOff();
    this.on = true;
    this.problem = "";
    this.#wokenAt = null;
    if (this.#speakers) this.#speakers.resume();
    else if (!this.#opening) void this.#start();
  }

  async #start(): Promise<void> {
    this.#opening = true;
    try {
      const speakers = await this.#open();
      speakers.onwaiting = (seconds) => this.#hear(seconds);
      this.#speakers = speakers;
    } catch (error) {
      const reason = error instanceof Error ? error.message : String(error);
      this.problem = `This browser couldn't start sound: ${reason}`;
    }
    this.#opening = false;
  }

  /** Turn it off, whether it can be heard or not. */
  turnOff(): void {
    this.on = false;
    this.problem = "";
    this.hush();
  }

  /**
   * How many samples to make for each second of the machine's time until the next
   * refresh, or 0 for none, and then call `hush`. `share` is its speed as a share of a real one's.
   */
  rate(share: number, now: number): number {
    if (!this.on) return 0;
    const passed = (now - this.#askedAt) / 1000;
    this.#askedAt = now;
    if (!this.#speakers?.running) {
      this.#wake(now);
      return 0;
    }
    this.#wokenAt = null;
    this.problem = "";
    const more = this.#waiting === null ? 1 : this.#clock.share(this.#waiting, passed);
    return Math.round((this.#speakers.samplesPerSecond / share) * more);
  }

  /** Send samples to the speakers. */
  play(samples: Float32Array): void {
    this.#speakers?.add(samples);
    this.#sending = true;
  }

  /** Fade out at once, and forget what was still to come. */
  hush(): void {
    if (this.#sending) this.#speakers?.stop();
    this.#sending = false;
    this.#waiting = null;
    this.#clock.restart();
  }

  /** Ask the browser to start sound, now and then until it does. */
  #wake(now: number): void {
    if (this.#wokenAt !== null) {
      if (now - this.#wokenAt < PATIENCE_MS) return;
      this.problem ||= "This browser isn't letting the page play sound.";
    }
    this.#wokenAt = now;
    this.#speakers?.resume();
  }

  /** The speakers' own report. */
  #hear(waiting: number | null): void {
    this.#waiting = this.#sending ? waiting : null;
    this.#silentReports = waiting === null && !this.#sending ? this.#silentReports + 1 : 0;
    if (this.#silentReports === REST_AFTER) this.#speakers?.rest();
  }
}
