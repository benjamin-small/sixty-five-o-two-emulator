import { expect, test } from "vitest";
import { Machine } from "../src/lib/machine.svelte";
import { howItGotHere, lastInstructions } from "../src/lib/trail";
import { bundled } from "./bundled";

const at = (machine: Machine, name: string) => machine.names.find(name)!;

test("says who called this, and with which instruction", () => {
  const machine = new Machine();
  machine.start(bundled("turnip-patrol"));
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

test("always knows the latest instructions, even when held up or interrupted", () => {
  const machine = new Machine();
  machine.start(bundled("turnip-patrol"));
  machine.pause();
  const { c64 } = machine;
  // Start a few lines before the video chip interrupts, partway down the screen.
  const { registers } = c64.vic;
  const line = registers[0x12] | ((registers[0x11] & 0x80) << 1);
  while (c64.vic.line !== line - 10) c64.run(20);
  const seen = { heldUp: 0, interrupts: 0 };
  let [before, doing] = ["", 0];
  for (let i = 0; i < 1_200; i++) {
    const ran = lastInstructions(machine, 4).map(({ address }) => address);
    expect(ran, `cycle ${i}`).toHaveLength(4);
    const isServicing = !!c64.cpu.current.servicing;
    // The one in progress joins the list only when it is done.
    if (isServicing && doing) {
      expect(ran.at(-1)).toBe(doing);
      seen.interrupts++;
    }
    if (c64.nextInstruction() !== undefined) before = ran.join();
    else if (!isServicing && before) expect(ran.join()).toBe(before);
    if (isServicing) before = "";
    doing = c64.nextInstruction() === undefined && !isServicing ? c64.currentInstruction() : 0;
    c64.run(1);
    if (c64.recentCycles(1)[0].stalled) seen.heldUp++;
  }
  expect(seen.heldUp).toBeGreaterThan(30);
  expect(seen.interrupts).toBeGreaterThan(0);
});

test("changing an instruction doesn't change what ran", () => {
  const machine = new Machine();
  machine.startAtPrompt();
  machine.pause();
  const { c64 } = machine;
  // LDA #$01, INX
  c64.writeRam(0xc000, new Uint8Array([0xa9, 0x01, 0xe8]));
  c64.jumpTo(0xc000);
  c64.stepInstruction();
  c64.poke(0xc001, 0x02);
  expect(lastInstructions(machine, 1)[0].text).toBe("LDA #$01");
  c64.poke(0xc000, 0xa2);
  expect(lastInstructions(machine, 1)[0].text).toBe("LDA #$01");
});
