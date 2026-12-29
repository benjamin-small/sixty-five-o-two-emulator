import { expect, test } from "vitest";
import { describeChips } from "../src/lib/chips";
import { Machine } from "../src/lib/machine.svelte";
import { bundled } from "./bundled";

/** What each chip says, by the names of the facts. */
const facts = ({ c64 }: Machine) =>
  describeChips(c64).map(({ facts }) => Object.fromEntries(facts.map(({ name, text }) => [name, text])));

test("says where a game splits its screen, and what the timers do", () => {
  const machine = new Machine();
  machine.start(bundled("turnip-patrol"));
  machine.pause();
  const { c64 } = machine;
  const [video, first, second] = facts(machine);
  const { line, registers } = c64.vic;
  const next = registers[0x12] | ((registers[0x11] & 0x80) << 1);
  expect(video.Drawing).toMatch(new RegExp(`^Line ${line} of 312, cycle \\d+ of 63$`));
  expect(registers[0x1a] & 1).toBe(1);
  expect(video.Interrupts).toMatch(new RegExp(`^At line ${next}( of the next picture)?$`));
  expect(video.Reads).toMatch(/^Characters from [0-9A-F]{4}, their shapes from [0-9A-F]{4}$/);
  expect(first["Timer A"]).toMatch(/^(At|Stopped at) [\d,]+/);
  expect(second.Interrupts).toBe("Not allowed");
});

test("at the prompt, the first timer interrupts to look at the keyboard", () => {
  const machine = new Machine();
  machine.startAtPrompt();
  machine.pause();
  const [video, first] = facts(machine);
  expect([video.Border, video.Background]).toEqual(["Blue", "Blue"]);
  expect(video.Reads).toBe("Characters from 0400, their shapes from 1000");
  expect(video.Interrupts).toBe("Not allowed");
  expect(first.Interrupts).toBe("From timer A");
  expect(first["Timer A"]).toMatch(/^At [\d,]+, counting down from [\d,]+, \d+ times a second$/);
});

test("other settings", () => {
  const machine = new Machine();
  machine.startAtPrompt();
  machine.pause();
  const { c64 } = machine;
  c64.busWrite(0xd011, 0x0b);
  expect(facts(machine)[0].Shows).toBe("Nothing, it is switched off");
  c64.busWrite(0xd011, 0x13);
  c64.busWrite(0xd016, 0x10);
  expect(facts(machine)[0].Shows).toBe("Characters in up to four colors, in 38 columns and 24 rows");
  c64.busWrite(0xdd0e, 0x00);
  c64.busWrite(0xdd04, 0x10);
  c64.busWrite(0xdd05, 0x27);
  c64.busWrite(0xdd0e, 0x19);
  c64.run(20);
  expect(facts(machine)[2]["Timer A"]).toMatch(/^At [\d,]+, counting down once$/);
});
