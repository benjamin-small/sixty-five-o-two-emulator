import type { Nes } from "emu6502-wasm";
import { beforeEach, expect, test } from "vitest";
import { describeMaker } from "../src/lib/breakpoints";
import { describeChips } from "../src/lib/chips";
import { Machine } from "../src/lib/machine.svelte";
import { nameNote } from "../src/lib/notes";
import { describeVoices, describeWrites } from "../src/lib/sound-chip";
import { bundled } from "./bundled";

let machine: Machine;
let nes: Nes;

beforeEach(() => {
  machine = new Machine(() => 0);
  machine.start(bundled("deep-roots"));
  machine.pause();
  nes = machine.nes!;
  write([0x4015, 0]);
  nes.change({ apu: { writes: [] } });
});

/** Write to the chip as a program would, a cycle each. */
function write(...writes: [number, number][]) {
  for (const [address, value] of writes) {
    nes.busWrite(address, value);
    // The game mustn't write over it, so only its chip runs.
    nes.run(1);
  }
}
const voice = (name: string) => describeVoices(nes).find((it) => it.name === name)!;
const said = (...writes: [number, number][]) => {
  nes.change({ apu: { writes: [] } });
  for (const [address, value] of writes) nes.busWrite(address, value);
  return describeWrites(nes.apu.writes).map(({ words }) => words).reverse();
};

test("names the nearest note", () => {
  expect([440, 261.63, 98, 32.7, 55, 415.3].map(nameNote)).toEqual(["A4", "C4", "G2", "C1", "A1", "G#4"]);
});

test("says what a pulse plays, in plain words with the chip's own beside them", () => {
  write([0x4015, 1], [0x4000, 0x79], [0x4001, 0x08], [0x4002, 0x1c], [0x4003, 0x09]);
  expect(voice("Pulse 1")).toEqual({
    name: "Pulse 1",
    note: "G4",
    pitch: "392 Hz",
    volume: 9,
    isSilent: false,
    words: "High for a quarter of each wave (duty). Goes on until told to stop.",
  });
  write([0x4000, 0x82], [0x4001, 0x91], [0x4003, 0x09]);
  nes.change({ apu: { voices: nes.apu.voices.map((it) => ({ ...it, fade: { ...it.fade, volume: 12 } })) } });
  expect(voice("Pulse 1").volume).toBe(12);
  expect(voice("Pulse 1").words).toBe(
    "High for half of each wave (duty). Fades by itself (envelope). Slides down (sweep). Ends by itself.",
  );
});

test("says what the others play", () => {
  write([0x4015, 0x0c], [0x4008, 0xff], [0x400a, 0x3a], [0x400b, 0x0a], [0x400c, 0x34], [0x400e, 0x8c], [0x400f, 0]);
  nes.change({ apu: { triangle_left: 127 } });
  expect(voice("Triangle")).toMatchObject({ note: "G2", pitch: "98 Hz", volume: 15 });
  expect(voice("Triangle").words).toBe("Always as loud as this. Goes on until told to stop.");
  expect(voice("Noise")).toMatchObject({ note: "", pitch: "", volume: 4 });
  expect(voice("Noise").words).toBe("Buzzes at speed 12, of 0 for highest to 15 for lowest. Goes on until told to stop.");
  expect(voice("Recording")).toMatchObject({ volume: null, isSilent: true, words: "No recording is playing." });
  write([0x4013, 1], [0x4015, 0x1c]);
  expect(voice("Recording")).toMatchObject({ isSilent: false, words: expect.stringMatching(/^Playing. \d+ bytes left to read\.$/) });
});

test("says why a voice is silent", () => {
  expect(voice("Pulse 1")).toMatchObject({ note: "", pitch: "", volume: 0, isSilent: true, words: "Silent. It is switched off." });
  write([0x4015, 5]);
  expect(voice("Pulse 1").words).toBe("Silent. It has no note to play.");
  write([0x4000, 0xbf], [0x4001, 0x08], [0x4002, 3], [0x4003, 0]);
  expect(voice("Pulse 1").words).toBe("Silent. That note is too high for the chip.");
  write([0x4001, 0x00], [0x4003, 7]);
  expect(voice("Pulse 1").words).toMatch(/^Silent\. A slide \(sweep\) from here would go too low/);
  write([0x4000, 0xb0], [0x4001, 0x08], [0x4002, 200], [0x4003, 0]);
  expect(voice("Pulse 1").words).toBe("Silent. Its volume is 0.");
});

test("a note that was just started isn't called over", () => {
  write([0x4015, 1], [0x4000, 0xbf], [0x4001, 0x08], [0x4002, 200]);
  nes.busWrite(0x4003, 0);
  expect(voice("Pulse 1").words).toBe("Silent. Its note was just started, and will be heard in a moment.");
  nes.run(1);
  expect(voice("Pulse 1").isSilent).toBe(false);
});

test("a note nobody could hear is said to be", () => {
  write([0x4015, 4], [0x4008, 0xff], [0x400a, 0], [0x400b, 0]);
  nes.change({ apu: { triangle_left: 127 } });
  expect(voice("Triangle")).toMatchObject({ note: "", pitch: "55,930 Hz", isSilent: false });
  expect(voice("Triangle").words).toContain("Too high to hear.");
});

test("writes are orders, latest first, that say only what was written", () => {
  expect(said([0x4015, 5], [0x4000, 0x79], [0x4001, 0x08], [0x4002, 0x1c], [0x4003, 0x09])).toEqual([
    "Switch on Pulse 1 and Triangle, and the rest off",
    "Pulse 1: high for a quarter of each wave, at volume 9",
    "Pulse 1: keep to one pitch",
    "Pulse 1: the fine part of its pitch",
    "Pulse 1: start a note, G4",
  ]);
  expect(said([0x4015, 0], [0x4004, 0x03], [0x4005, 0x9a], [0x4007, 0x09])).toEqual([
    "Switch every voice off",
    "Pulse 2: high for an eighth of each wave, and fade by itself",
    "Pulse 2: slide up",
    // Half of the pitch was never seen, so there is no telling.
    "Pulse 2: start a note",
  ]);
  expect(said([0x4008, 0xff], [0x4008, 0x0c], [0x4008, 0x80], [0x400b, 0])).toEqual([
    "Triangle: go on until told to stop",
    "Triangle: stop after 12 quarters of a picture",
    "Triangle: stop",
    "Triangle: start a note",
  ]);
  expect(said([0x400c, 0x35], [0x400e, 0x03], [0x400e, 0x8f], [0x400f, 0])).toEqual([
    "Noise: at volume 5",
    "Noise: hiss at speed 3 of 0 to 15",
    "Noise: buzz at speed 15 of 0 to 15",
    "Noise: start",
  ]);
  expect(said([0x4010, 0x4f], [0x4011, 0x40], [0x4012, 0x01], [0x4013, 0x02], [0x4017, 0x40], [0x4009, 1])).toEqual([
    "Recording: play at speed 15 of 0 to 15, over and over",
    "Recording: put the speaker at 64 of 127",
    "Recording: begin at C040",
    "Recording: 33 bytes long",
    "Keep time, without interrupting",
    "Nothing in the chip listens here",
  ]);
});

test("says what an MMC5's own voices play, and what they were told", async () => {
  const bytes = new Uint8Array(16 + 0x8000 + 0x2000);
  bytes.set([0x4e, 0x45, 0x53, 0x1a, 2, 1, 0x50, 0]);
  await machine.openFile(new File([bytes], "mine.nes"));
  machine.pause();
  nes = machine.nes!;
  expect(describeVoices(nes).map(({ name }) => name)).toEqual(machine.voices.map(({ name }) => name));
  expect(voice("Pulse 3").words).toBe("Silent. It is switched off.");
  expect(voice("Recording 2")).toMatchObject({ isSilent: true, volume: null });
  write([0x5015, 1], [0x5000, 0x79], [0x5002, 0x1c], [0x5003, 0x09], [0x5011, 90]);
  expect(voice("Pulse 3")).toMatchObject({ note: "G4", pitch: "392 Hz", volume: 9, words: "High for a quarter of each wave (duty). Goes on until told to stop." });
  expect(voice("Pulse 4").isSilent).toBe(true);
  expect(voice("Recording 2")).toMatchObject({ isSilent: false, words: "At 90 of 255. Stays where the program puts it." });
  write([0x5010, 1]);
  expect(voice("Recording 2").words).toContain("Follows what the program reads from 8000 to BFFF.");
  expect(describeChips(machine.computer).flatMap(({ facts }) => facts).filter(({ name }) => name === "Pulse 4")[0].about).toEqual({ id: "mmc5/voices" });

  expect(said([0x5015, 3], [0x5015, 2], [0x5015, 0], [0x5000, 0xb4], [0x5001, 0x99], [0x5002, 0xfd], [0x5003, 0])).toEqual([
    "Switch Pulse 3 and Pulse 4 on",
    "Switch on Pulse 4, and Pulse 3 off",
    "Switch Pulse 3 and Pulse 4 off",
    "Pulse 3: high for half of each wave, at volume 4",
    "Nothing in the chip listens here",
    "Pulse 3: the fine part of its pitch",
    "Pulse 3: start a note, A4",
  ]);
  expect(said([0x5007, 0x09], [0x5010, 0x81], [0x5010, 0], [0x5011, 90], [0x5011, 0], [0x5008, 1])).toEqual([
    "Pulse 4: start a note",
    "Recording 2: play what the program reads, and interrupt at its end",
    "Recording 2: play what is stored in 5011",
    "Recording 2: put the speaker at 90 of 255",
    "Recording 2: it is over",
    "Nothing in the chip listens here",
  ]);
});

test("a pitch from before the latest slide isn't claimed", () => {
  nes.change({ apu: { writes: [] } });
  write([0x4001, 0x91], [0x4002, 0x1c]);
  expect(said([0x4001, 0x91], [0x4002, 0x1c], [0x4003, 9]).at(-1)).toBe("Pulse 1: start a note, G4");
  nes.busWrite(0x4002, 0x1c);
  nes.run(20_000);
  nes.busWrite(0x4003, 9);
  const latest = describeWrites(nes.apu.writes).find(({ write }) => write.address === 0x4003)!;
  expect(latest.words).toBe("Pulse 1: start a note");
});

test("names the routine that wrote, or says it was done by hand", () => {
  machine.start(bundled("deep-roots"));
  for (let now = 0; now < 5000; now += 16) machine.refresh(now);
  machine.pause();
  const { writes } = machine.nes!.apu;
  const makers = writes.map((write) => describeMaker(machine, write));
  expect(makers.length).toBeGreaterThan(10);
  for (const maker of makers) expect(maker).toMatch(/^[a-z_]+$/);
  machine.nes!.busWrite(0x4000, 0x30);
  expect(describeMaker(machine, machine.nes!.apu.writes.at(-1)!)).toBe("hand");
});

test("the Chips panel says the same as the Sound panel", () => {
  write([0x4015, 1], [0x4000, 0xb9], [0x4001, 0x08], [0x4002, 0x1c], [0x4003, 0x09]);
  const { facts } = describeChips(nes).find(({ name }) => name === "Sound chip")!;
  const text = (name: string) => facts.find((fact) => fact.name === name)!.text;
  expect(text("Pulse 1")).toBe(`G4, 392 Hz, volume 9 of 15. ${voice("Pulse 1").words}`);
  expect(text("Noise")).toBe("Silent. It is switched off.");
  expect(text("Recording")).toBe("No recording is playing.");
});
