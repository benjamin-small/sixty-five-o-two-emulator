// Runs in the browser's sound thread, where a busy page can't hold it up. Samples come in
// from the page, and go out to the speakers.

import { SoundQueue } from "./sound-queue";

// TypeScript doesn't know what there is in that thread.
declare const sampleRate: number;
declare const registerProcessor: (name: string, processor: new () => AudioWorkletProcessor) => void;
declare abstract class AudioWorkletProcessor {
  readonly port: MessagePort;
}

/** How often to say how much is waiting, in calls of `process`: about fifty times a second. */
const REPORT_EVERY = 8;

registerProcessor(
  "speakers",
  class extends AudioWorkletProcessor {
    #queue = new SoundQueue(sampleRate);
    #calls = 0;

    constructor() {
      super();
      this.port.onmessage = ({ data }: MessageEvent<Float32Array | "stop">) => {
        if (data === "stop") this.#queue.stop();
        else this.#queue.add(data);
      };
    }

    /** The browser calls this for every 128 samples. */
    process(_: Float32Array[][], [[output]]: Float32Array[][]): boolean {
      this.#queue.fill(output);
      if (++this.#calls % REPORT_EVERY === 0) {
        this.port.postMessage(this.#queue.silent ? null : this.#queue.waiting / sampleRate);
      }
      return true;
    }
  },
);
