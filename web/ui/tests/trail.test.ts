import { programs } from "emu6502-wasm";
import { expect, test } from "vitest";
import { Machine } from "../src/lib/machine.svelte";
import { howItGotHere, lastInstructions } from "../src/lib/trail";

const at = (machine: Machine, name: string) => machine.names.find(name)!;

test("says who called this, and with which instruction", () => {
  const machine = new Machine();
  machine.start(programs()[1]);
  const pull = at(machine, "take_turnip");
  machine.c64.breakpoints = [pull];
  // The demo loses one before long.
  for (let time = 0; machine.running && time < 60_000; time += 50) machine.refresh(time);
  expect(machine.running).toBe(false);
  const [now, before] = howItGotHere(machine);
  expect(now).toEqual({ address: pull, where: "take_turnip", what: "now" });
  expect(before.where).toBe("pull");
  expect(before.what).toMatch(/^called take_turnip at [0-9A-F]{4}$/);
  expect(machine.c64.disassemble(before.address, 1)[0].text).toMatch(/^JSR/);

  const ran = lastInstructions(machine, 5);
  expect(ran).toHaveLength(5);
  expect(ran.at(-1)!.text).toBe("JSR take_turnip");
  // Partway through the next one, that one hasn't run yet.
  machine.step("cycle");
  expect(lastInstructions(machine, 5)).toEqual(ran);
  machine.step("instruction");
  expect(lastInstructions(machine, 5).at(-1)!.address).toBe(pull);
});

test("names interrupts", () => {
  const machine = new Machine();
  machine.startAtPrompt();
  machine.pause();
  for (let i = 0; i < 100_000 && machine.c64.calls.at(-1)?.kind !== "irq"; i++) machine.c64.stepInstruction();
  expect(howItGotHere(machine)[1].what).toMatch(/^was interrupted at [0-9A-F]{4}$/);
});
