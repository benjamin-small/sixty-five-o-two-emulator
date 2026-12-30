import { beforeEach, expect, test } from "vitest";
import { Machine } from "../src/lib/machine.svelte";
import { Sound } from "../src/lib/sound.svelte";
import { MOST_SAMPLES } from "../src/lib/speakers";
import { bundled } from "./bundled";
import { FakeSpeakers } from "./fake-speakers";

const RATE = 48_000;
let speakers: FakeSpeakers;
let opened: number;
let sound: Sound;
let machine: Machine;
let now: number;

beforeEach(() => {
  speakers = new FakeSpeakers();
  opened = 0;
  sound = new Sound(async () => {
    opened++;
    return speakers;
  });
  machine = new Machine(undefined, null, sound);
  now = 0;
  machine.refresh(now);
});

/** Refresh the page 60 times a second for a while, as the speakers play. */
function pass(seconds: number): number[] {
  const from = speakers.heard.length;
  for (let i = 0; i < Math.round(seconds * 60); i++) {
    machine.refresh((now += 1000 / 60));
    speakers.pass(1 / 60);
  }
  return speakers.heard.slice(from);
}

/** Only the speakers, as when the page is hidden. */
function speakersPass(seconds: number): number[] {
  const from = speakers.heard.length;
  speakers.pass(seconds);
  return speakers.heard.slice(from);
}

/** Turn it on, and wait until it is ready. */
async function turnOn() {
  sound.toggle();
  await new Promise((done) => setTimeout(done));
}

/** An NES holding a note of 440 waves a second on its triangle, and nothing else. */
function holdNote() {
  machine.start(bundled("deep-roots"));
  const nes = machine.nes!;
  // Stay in one place without interrupts, so that the game leaves the chip alone.
  nes.busWrite(0x2000, 0);
  [0x78, 0x4c, 0x01, 0x03].forEach((byte, at) => nes.poke(0x0300 + at, byte));
  nes.jumpTo(0x0300);
  for (const [address, value] of [[0x4017, 0x40], [0x4015, 4], [0x4008, 0xff], [0x400a, 126], [0x400b, 0]]) {
    nes.busWrite(address, value);
  }
}

async function withNote() {
  holdNote();
  await turnOn();
  pass(0.5);
}

const peak = (heard: number[]) => heard.reduce((most, sample) => Math.max(most, Math.abs(sample)), 0);
const isSilent = (heard: number[]) => heard.every((sample) => sample === 0);
const lastHeard = (heard: number[]) => heard.findLastIndex((sample) => sample !== 0) / RATE;
/** How many times a second a wave comes up from well below its middle to well above. */
function pitch(heard: number[]): number {
  let [low, waves] = [false, 0];
  for (const sample of heard) {
    if (sample < -STEP) low = true;
    else if (low && sample > STEP) [low, waves] = [false, waves + 1];
  }
  return waves / (heard.length / RATE);
}

/** The most that note ever moves from one sample to the next, with a little room. */
const STEP = 0.03;

function noClick(heard: number[]) {
  for (let at = 1; at < heard.length; at++) {
    const jump = Math.abs(heard[at] - heard[at - 1]);
    if (jump > STEP) throw new Error(`a click ${at / RATE} s in, of ${jump}`);
  }
}

test("is off until someone asks, and nothing is opened", () => {
  machine.start(bundled("night-train"));
  pass(0.5);
  expect(sound.on).toBe(false);
  expect(opened).toBe(0);
  expect(machine.nes!.soundRate).toBe(0);
});

test("turned on, it plays the game, and turned off, it stops", async () => {
  machine.start(bundled("night-train"));
  await turnOn();
  expect([sound.on, sound.problem, opened]).toEqual([true, "", 1]);
  expect(peak(pass(1))).toBeGreaterThan(0.05);
  sound.toggle();
  expect(sound.on).toBe(false);
  expect(lastHeard(pass(0.2))).toBeLessThan(0.006);
  expect(machine.nes!.soundRate).toBe(0);
  await turnOn();
  expect(peak(pass(1))).toBeGreaterThan(0.05);
  expect(opened, "the speakers are only opened once").toBe(1);
});

test("a C64's note is right too, with no gaps", async () => {
  // At $C000: no interrupts, copy these to the sound chip, and stay there.
  const program = [0x00, 0xc0, 0x78, 0xa2, 0x18, 0xbd, 0x0f, 0xc0, 0x9d, 0x00, 0xd4, 0xca, 0x10, 0xf7, 0x4c, 0x0c, 0xc0];
  const chip = new Array(25).fill(0);
  [chip[0], chip[1], chip[4], chip[6], chip[24]] = [0x44, 0x1d, 0x11, 0xf0, 0x0f]; // 440 on a triangle
  await machine.openFile(new File([new Uint8Array([...program, ...chip])], "note.prg"));
  await turnOn();
  pass(0.5);
  const heard = pass(1);
  noClick(heard);
  expect(Math.abs(pitch(heard) - 440)).toBeLessThan(4);
  for (let at = 0; at < heard.length; at += 480) expect(peak(heard.slice(at, at + 480))).toBeGreaterThan(0.05);
});

test("changing the game keeps the choice, and one that plays nothing is silent", async () => {
  machine.start(bundled("basic"));
  await turnOn();
  expect(machine.voices.length).toBe(3);
  pass(0.5); // It sets its volume, which can be heard.
  expect(peak(pass(0.5))).toBeLessThan(0.001);
  machine.start(bundled("deep-roots"));
  expect(machine.voices.length).toBe(5);
  expect(peak(pass(1))).toBeGreaterThan(0.05);
  machine.start(bundled("basic"));
  expect(sound.on).toBe(true);
  expect(lastHeard(pass(0.2))).toBeLessThan(0.006);
});

test("at real speed a note is right, with no gaps", async () => {
  await withNote();
  const heard = pass(1);
  noClick(heard);
  expect(peak(heard)).toBeGreaterThan(3 * STEP);
  expect(Math.abs(pitch(heard) - 440)).toBeLessThan(4);
  for (let at = 0; at < heard.length; at += 480) expect(peak(heard.slice(at, at + 480))).toBeGreaterThan(0.05);
});

test("at half speed it is an octave lower, and at a tenth lower still", async () => {
  await withNote();
  machine.speed = machine.realTime / 2;
  pass(0.2);
  expect(Math.abs(pitch(pass(1)) - 220)).toBeLessThan(3);
  machine.speed = Math.ceil(machine.realTime / 10);
  pass(0.2);
  expect(Math.abs(pitch(pass(1)) - 44)).toBeLessThan(2);
});

test("just fast enough to hear, even the fastest speakers never run out", async () => {
  speakers = new FakeSpeakers(MOST_SAMPLES);
  await withNote();
  machine.speed = Math.ceil(machine.realTime / 10);
  pass(1);
  const heard = pass(1);
  expect(heard.length).toBeGreaterThan(0.9 * MOST_SAMPLES);
  // A little longer than a wave, which now takes ten times as long
  const piece = MOST_SAMPLES / 40;
  for (let at = 0; at < heard.length; at += piece) expect(peak(heard.slice(at, at + piece))).toBeGreaterThan(0.05);
});

test("slower than a tenth it is silent", async () => {
  await withNote();
  machine.speed = machine.realTime / 11;
  expect(lastHeard(pass(0.5))).toBeLessThan(0.006 + 1 / 60);
  machine.speed = machine.realTime;
  expect(peak(pass(0.2))).toBeGreaterThan(0.05);
});

test("pausing in the middle of a note fades it at once", async () => {
  await withNote();
  const before = pass(0.1);
  machine.pause();
  const after = pass(0.5);
  noClick([...before, ...after]);
  expect(lastHeard(after)).toBeLessThan(0.006);
  machine.resume();
  const again = pass(0.5);
  noClick([...after, ...again]);
  expect(peak(again)).toBeGreaterThan(0.05);
});

test("a breakpoint does too", async () => {
  await withNote();
  machine.addBreakpoint({ address: 0x0301 });
  const heard = pass(0.5);
  expect(machine.running).toBe(false);
  noClick(heard);
  // It gets there within the first refresh.
  expect(lastHeard(heard)).toBeLessThan(0.006);
});

test("steps are silent, forwards and back, even one that takes a while", async () => {
  await withNote();
  machine.pause();
  pass(0.1);
  for (const step of ["cycle", "instruction", "frame"] as const) {
    machine.step(step, 3);
    expect(isSilent(pass(0.1)), step).toBe(true);
  }
  machine.back(5);
  expect(isSilent(pass(0.1))).toBe(true);
  // It never gets there, so it runs on.
  machine.runTo(0x0400);
  expect(machine.goal).not.toBe(null);
  expect(isSilent(pass(0.5))).toBe(true);
  expect(machine.nes!.soundRate).toBe(0);
  machine.resume();
  expect(peak(pass(0.2))).toBeGreaterThan(0.05);
});

test("a step or going back while a note plays fades it at once", async () => {
  await withNote();
  for (const move of [() => machine.step("instruction"), () => machine.back(3), () => machine.runTo(0x0400)]) {
    machine.resume();
    const before = pass(0.2);
    move();
    const after = pass(0.2);
    noClick([...before, ...after]);
    expect(lastHeard(after)).toBeLessThan(0.006);
  }
});

test.each([
  ["the reset button", () => machine.pressReset()],
  ["restarting", () => machine.restart()],
  ["another game", () => machine.start(bundled("night-train"))],
])("%s is free of clicks", async (_, change) => {
  await withNote();
  const before = pass(0.1);
  change();
  const after = pass(0.03);
  noClick([...before, ...after]);
  expect(lastHeard(after)).toBeLessThan(0.006);
});

test("a hidden page is silent, and nothing old is heard when it is back", async () => {
  await withNote();
  const before = pass(0.1);
  // The browser stops asking for pictures, and says that the page is hidden.
  sound.hush();
  const hidden = speakersPass(5);
  noClick([...before, ...hidden]);
  expect(lastHeard(hidden)).toBeLessThan(0.006);
  now += 5000;
  const [first, then] = [pass(0.04), pass(0.3)];
  expect(isSilent(first)).toBe(true);
  expect(peak(then)).toBeGreaterThan(0.05);
});

test("a page that stops refreshing without a word doesn't leave a note hanging", async () => {
  await withNote();
  const before = pass(0.1);
  const stuck = speakersPass(1);
  noClick([...before, ...stuck]);
  expect(lastHeard(stuck)).toBeLessThan(0.1);
});

test("the sound card rests while there is nothing to hear", async () => {
  await withNote();
  machine.pause();
  pass(0.5);
  expect(speakers.running).toBe(true);
  pass(1);
  expect([speakers.running, speakers.rested]).toEqual([false, 1]);
  machine.resume();
  expect(peak(pass(0.3))).toBeGreaterThan(0.05);
  expect(sound.problem).toBe("");
});

test("a browser that won't start sound is said so, and the game goes on", async () => {
  speakers.refuses = true;
  machine.start(bundled("night-train"));
  await turnOn();
  pass(0.5);
  expect(sound.problem).toBe("");
  const { cycles } = machine.nes!.cpu;
  pass(1);
  expect(sound.problem).not.toBe("");
  expect(machine.nes!.cpu.cycles - cycles).toBeGreaterThan(1_700_000);
  expect(machine.nes!.soundRate, "nothing piles up").toBe(0);
  // Asking again tries again.
  speakers.refuses = false;
  await turnOn();
  expect([sound.on, sound.problem]).toEqual([true, ""]);
  expect(peak(pass(1))).toBeGreaterThan(0.05);
});

test("one that can't open speakers at all is too", async () => {
  let works = false;
  sound = new Sound(async () => {
    if (!works) throw new Error("no speakers here");
    return speakers;
  });
  machine = new Machine(undefined, null, sound);
  machine.start(bundled("night-train"));
  await turnOn();
  expect(sound.problem).toContain("no speakers here");
  pass(0.2);
  expect(machine.running).toBe(true);
  works = true;
  await turnOn();
  expect(sound.problem).toBe("");
  expect(peak(pass(1))).toBeGreaterThan(0.05);
});

test("giving up on it turns it off", async () => {
  speakers.refuses = true;
  machine.start(bundled("night-train"));
  await turnOn();
  pass(1.5);
  sound.turnOff();
  expect([sound.on, sound.problem]).toEqual([false, ""]);
  pass(1.5);
  expect(sound.problem).toBe("");
});

test("a call that takes the speakers away leaves nothing old to play", async () => {
  await withNote();
  pass(0.1);
  speakers.running = false;
  speakers.refuses = true;
  pass(2);
  expect(sound.problem).not.toBe("");
  // The call ends, and the browser goes on by itself.
  speakers.running = true;
  const back = pass(0.04);
  expect(lastHeard(back)).toBeLessThan(0.006);
  expect(sound.problem).toBe("");
  expect(peak(pass(0.3))).toBeGreaterThan(0.05);
});

test("turning it off before it has opened is remembered", async () => {
  machine.start(bundled("night-train"));
  sound.toggle();
  sound.toggle();
  await new Promise((done) => setTimeout(done));
  expect(sound.on).toBe(false);
  expect(isSilent(pass(0.5))).toBe(true);
  expect(machine.nes!.soundRate).toBe(0);
});

test("leaves the sound alone that someone collects from the browser's console", () => {
  machine.start(bundled("deep-roots"));
  machine.nes!.soundRate = 8000;
  pass(0.5);
  expect(machine.nes!.soundRate).toBe(8000);
  expect(machine.nes!.takeSamples().length).toBeGreaterThan(3500);
});

// One voice at a time

test("only the triangle is heard, and everything again after that", async () => {
  await withNote();
  machine.nes!.busWrite(0x4015, 5);
  for (const [address, value] of [[0x4000, 0xbf], [0x4001, 8], [0x4002, 253], [0x4003, 0]]) machine.nes!.busWrite(address, value);
  pass(0.2);
  const both = peak(pass(0.1));
  machine.hearOnly(2);
  expect(machine.muted).toEqual([true, true, false, true, true]);
  pass(0.2);
  const one = peak(pass(0.1));
  expect(one).toBeGreaterThan(0.05);
  expect(one).toBeLessThan(both * 0.8);
  // Nothing about the chip changed.
  expect(machine.nes!.notes[0].silent).toBeNull();
  machine.hearOnly(2);
  expect(machine.muted).toEqual([false, false, false, false, false]);
});

test("asking for one that is muted brings it back", () => {
  machine.start(bundled("night-train"));
  machine.mute(3, true);
  machine.mute(0, true);
  expect(machine.muted).toEqual([true, false, false, true, false]);
  machine.hearOnly(3);
  expect(machine.muted).toEqual([true, true, true, false, true]);
  machine.mute(0, false);
  expect(machine.muted).toEqual([false, true, true, false, true]);
});

test("what is muted stays so when a game starts over, and not in another", () => {
  machine.start(bundled("night-train"));
  machine.mute(3, true);
  machine.restart();
  expect(machine.muted).toEqual([false, false, false, true, false]);
  machine.start(bundled("deep-roots"));
  expect(machine.muted).toEqual([false, false, false, false, false]);
  machine.start(bundled("pellet-eater"));
  expect(machine.muted).toEqual([false, false, false]);
});

test("a voice muted from the browser's console counts too", () => {
  machine.start(bundled("night-train"));
  machine.nes!.mute(1, true);
  expect(machine.muted[1]).toBe(true);
});
