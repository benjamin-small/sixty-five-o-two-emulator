// A file of its own, which the browser gets when someone first turns sound on. Without
// `?worker&url` the build would put it inside the page, which the page's own rules forbid.
import worklet from "./speakers.worklet?worker&url";

/**
 * The most samples to play in a second. A machine makes at most one in each clock cycle,
 * so at a tenth of its speed an NES has about 179,000 to give. A few sound cards want more.
 */
export const MOST_SAMPLES = 96_000;

/** Somewhere for sound to go. */
export interface Speakers {
  /** How many samples they play in a second. */
  readonly samplesPerSecond: number;
  /** Whether they are playing, even if only silence. The browser can stop them at any time. */
  readonly running: boolean;
  /**
   * Called about fifty times a second while they run, with how many seconds of sound
   * are waiting, or null if none is playing.
   */
  onwaiting: ((seconds: number | null) => void) | null;
  /** Ask the browser to let them play. */
  resume(): void;
  /** Let the sound card sleep, until `resume`. */
  rest(): void;
  /** Play these after what is waiting. They can't be used again. */
  add(samples: Float32Array): void;
  /** Fade out, and forget what is waiting. */
  stop(): void;
}

/** Open the computer's speakers. Call it straight from a click or a key. */
export async function openSpeakers(): Promise<Speakers> {
  // Browsers leave this out on addresses that aren't secure.
  if (!globalThis.AudioContext?.prototype || !("audioWorklet" in AudioContext.prototype)) {
    throw new Error("it doesn't have what this page needs.");
  }
  const options: AudioContextOptions = { latencyHint: "interactive" };
  let context = new AudioContext(options);
  if (context.sampleRate > MOST_SAMPLES) {
    // The browser then makes up the samples in between.
    void context.close();
    context = new AudioContext({ ...options, sampleRate: MOST_SAMPLES });
  }
  // This has to come before the first wait, while the click still counts.
  resume(context);
  try {
    await context.audioWorklet.addModule(worklet);
  } catch (error) {
    void context.close();
    throw error;
  }
  const node = new AudioWorkletNode(context, "speakers", { numberOfInputs: 0, outputChannelCount: [1] });
  node.connect(context.destination);

  const speakers: Speakers = {
    samplesPerSecond: context.sampleRate,
    get running() {
      return context.state === "running";
    },
    onwaiting: null,
    resume: () => resume(context),
    rest: () => void context.suspend().catch(() => {}),
    add: (samples) => node.port.postMessage(samples, [samples.buffer]),
    stop: () => node.port.postMessage("stop"),
  };
  node.port.onmessage = ({ data }: MessageEvent<number | null>) => speakers.onwaiting?.(data);
  return speakers;
}

/** It may say no, or never answer. Whoever asked looks at `running`. */
function resume(context: AudioContext): void {
  context.resume().catch(() => {});
}
