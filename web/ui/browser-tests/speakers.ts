import type { Page } from "@playwright/test";

/** Firefox plays nothing without a sound card, not even silence, and GitHub's computers have none. */
export const isDeaf = (browser: string) => browser === "firefox" && !!process.env.CI;

/** What the tests put in the page to hear with. */
interface Ears {
  /** The files the page has given the browser's sound thread. */
  loaded: string[];
  context: AudioContext | null;
  /** Every sample that has reached the speakers since the last call, as bytes in text. */
  take(): Promise<string>;
  /** Every report from the page's speakers: seconds waiting, or null when nothing was playing. */
  waiting: (number | null)[];
  /** While true, the browser doesn't let sound start again. */
  refuse: boolean;
  /** Do what a browser does with a page that nobody can see. */
  hide(hidden: boolean): void;
}

declare global {
  interface Window {
    ears: Ears;
  }
}

/** Keeps what passes through it. */
const RECORDER = `registerProcessor("recorder", class extends AudioWorkletProcessor {
  kept = [];
  constructor() {
    super();
    this.port.onmessage = () => {
      const all = new Float32Array(this.kept.length * 128);
      this.kept.forEach((piece, at) => all.set(piece, at * 128));
      this.kept = [];
      this.port.postMessage(all, [all.buffer]);
    };
  }
  process([[input]], [[output]]) {
    this.kept.push(input ? input.slice() : new Float32Array(128));
    return true;
  }
});`;

/**
 * Hear what the page plays, without anyone in the room hearing it. Call this before
 * opening the page. In Chromium tests can't stand in for a file that the sound thread
 * asks for, and the page's own rules refuse anything else. So tests that listen need
 * `test.use({ bypassCSP: true })`. Without it there are still the reports.
 */
export async function putEarsIn(page: Page): Promise<void> {
  await page.route("**/recorder.js", (route) => route.fulfill({ contentType: "text/javascript", body: RECORDER }));
  await page.addInitScript((recording) => {
    const ears: Ears = {
      loaded: [],
      context: null,
      take: async () => "",
      waiting: [],
      refuse: false,
      hide(hidden) {
        isHidden = hidden;
        document.dispatchEvent(new Event("visibilitychange"));
        if (!hidden) for (const callback of held.splice(0)) requestAnimationFrame(callback);
      },
    };
    window.ears = ears;

    let canRecord = false;
    let isHidden = false;
    const held: FrameRequestCallback[] = [];
    Object.defineProperty(document, "hidden", { get: () => isHidden });
    const request = window.requestAnimationFrame.bind(window);
    window.requestAnimationFrame = (callback) =>
      request((now) => {
        if (isHidden) held.push(callback);
        else callback(now);
      });

    const { resume } = AudioContext.prototype;
    AudioContext.prototype.resume = function () {
      return ears.refuse ? new Promise<void>(() => {}) : resume.call(this);
    };
    const { addModule } = AudioWorklet.prototype;
    AudioWorklet.prototype.addModule = async function (url) {
      ears.loaded.push(String(url));
      const inside = URL.createObjectURL(new Blob([recording], { type: "text/javascript" }));
      canRecord = false;
      for (const recorder of [new URL("recorder.js", document.baseURI).href, inside]) {
        canRecord ||= await addModule.call(this, recorder).then(() => true, () => false);
      }
      return addModule.call(this, url);
    };
    const connect = AudioNode.prototype.connect as (this: AudioNode, to: AudioNode) => AudioNode;
    AudioNode.prototype.connect = function (this: AudioNode, to: AudioNode) {
      if (!(to instanceof AudioDestinationNode)) return connect.call(this, to);
      const context = this.context as AudioContext;
      const quiet = new GainNode(context, { gain: 0 });
      connect.call(quiet, to);
      ears.context = context;
      (this as AudioWorkletNode).port.addEventListener("message", ({ data }) => ears.waiting.push(data));
      if (!canRecord) {
        connect.call(this, quiet);
        return to;
      }
      const recorder = new AudioWorkletNode(context, "recorder", { outputChannelCount: [1] });
      connect.call(this, recorder);
      connect.call(recorder, quiet);
      ears.take = () =>
        new Promise((done) => {
          recorder.port.onmessage = async ({ data }: MessageEvent<Float32Array>) => {
            const reader = new FileReader();
            reader.onload = () => done((reader.result as string).split(",")[1] ?? "");
            reader.readAsDataURL(new Blob([data as BlobPart]));
          };
          recorder.port.postMessage("take");
        });
      return to;
    } as typeof AudioNode.prototype.connect;
  }, RECORDER);
}

/** Everything the page has played since the last call. */
export async function heard(page: Page): Promise<Float32Array> {
  const bytes = Buffer.from(await page.evaluate(() => window.ears.take()), "base64");
  return new Float32Array(bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.length));
}

/** What the page plays in the next while. */
export async function hear(page: Page, seconds: number): Promise<Float32Array> {
  await heard(page);
  await page.waitForTimeout(seconds * 1000);
  return heard(page);
}

export const loudest = (samples: Float32Array) => samples.reduce((most, sample) => Math.max(most, Math.abs(sample)), 0);

/** The furthest the speakers are ever told to move from one sample to the next. */
export const sharpest = (samples: Float32Array) =>
  samples.reduce((most, sample, at) => Math.max(most, at ? Math.abs(sample - samples[at - 1]) : 0), 0);

/** Every stretch of at least 2 ms with nothing in it, in samples: where each begins and ends. */
export function silences(samples: Float32Array, samplesPerSecond: number): [number, number][] {
  const found: [number, number][] = [];
  let from = -1;
  for (let at = 0; at <= samples.length; at++) {
    if (samples[at] === 0) {
      if (from < 0) from = at;
    } else {
      if (from >= 0 && at - from > samplesPerSecond * 0.002) found.push([from, at]);
      from = -1;
    }
  }
  return found;
}

/**
 * How many waves a second it plays, going by how long a typical one takes. So a gap,
 * which a slow computer may have, makes no difference. Nothing plays if it is 0.
 */
export function pitch(samples: Float32Array, samplesPerSecond: number): number {
  let [low, last] = [false, NaN];
  const lengths: number[] = [];
  samples.forEach((sample, at) => {
    if (sample < -0.03) low = true;
    else if (low && sample > 0.03) {
      // Where a wave comes up, between this sample and the one before.
      const rise = at - (sample - 0.03) / (sample - samples[at - 1]);
      if (at > 0 && !Number.isNaN(last)) lengths.push(rise - last);
      [low, last] = [false, rise];
    }
  });
  if (lengths.length < 10) return 0;
  // Leave out the shortest and longest quarters, as a gap makes a wave longer or shorter.
  lengths.sort((one, other) => one - other);
  const typical = lengths.slice(lengths.length >> 2, -(lengths.length >> 2));
  return (samplesPerSecond * typical.length) / typical.reduce((sum, length) => sum + length, 0);
}

/** Have the NES hold a note of 440 waves a second on its triangle, and do nothing else. */
export const holdNote = (page: Page) =>
  page.evaluate(() => {
    const { nes } = window;
    nes.busWrite(0x2000, 0);
    [0x78, 0x4c, 0x01, 0x03].forEach((byte, at) => nes.poke(0x0300 + at, byte));
    nes.jumpTo(0x0300);
    for (const [address, value] of [[0x4017, 0x40], [0x4015, 4], [0x4008, 0xff], [0x400a, 126], [0x400b, 0]]) {
      nes.busWrite(address, value);
    }
  });
