import { afterEach, expect, test, vi } from "vitest";
import { MOST_SAMPLES, openSpeakers } from "../src/lib/speakers";

/** A browser's sound, for a sound card with a rate of its own. */
function pretend(cardRate: number) {
  const contexts: FakeContext[] = [];
  class FakeContext {
    state = "running";
    destination = {};
    readonly sampleRate: number;
    constructor({ sampleRate = cardRate }: AudioContextOptions = {}) {
      this.sampleRate = sampleRate;
      contexts.push(this);
    }
    get audioWorklet() {
      return { addModule: async () => {} };
    }
    async resume() {}
    async close() {
      this.state = "closed";
    }
  }
  vi.stubGlobal("AudioContext", FakeContext);
  vi.stubGlobal("AudioWorkletNode", class {
    port = {};
    connect() {}
  });
  return contexts;
}

afterEach(() => vi.unstubAllGlobals());

test("play at the sound card's own rate", async () => {
  const contexts = pretend(44_100);
  expect((await openSpeakers()).samplesPerSecond).toBe(44_100);
  expect(contexts.length).toBe(1);
});

test("play slower than a card that wants more than a slow machine can make", async () => {
  const contexts = pretend(192_000);
  expect((await openSpeakers()).samplesPerSecond).toBe(MOST_SAMPLES);
  expect(contexts.map(({ state }) => state)).toEqual(["closed", "running"]);
});
