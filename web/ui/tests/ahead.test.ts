import { programs } from "emu6502-wasm";
import { beforeEach, expect, test } from "vitest";
import { describeCycle, describeNext, effects, summarize } from "../src/lib/ahead";
import { Machine } from "../src/lib/machine.svelte";
import { bundled } from "./bundled";

let machine: Machine;

beforeEach(() => {
  machine = new Machine(() => 0);
  machine.start(bundled("pellet-eater"));
  machine.pause();
  machine.computer.change({ cpu: { a: 0x28, x: 2, y: 4, sp: 0xf9, irq: false, nmi: false, flags: { interrupt_disable: true, negative: false, zero: false, carry: true, overflow: false, decimal: false } } });
});

/** What it says about some code, in RAM that the game doesn't use. */
function says(...code: number[]): string {
  code.forEach((byte, index) => machine.computer.poke(0xc000 + index, byte));
  machine.computer.jumpTo(0xc000);
  machine.computer.poke(0xfb, 0x00);
  machine.computer.poke(0xfc, 0xc1);
  machine.computer.poke(0xc104, 0x04);
  // Not while the video chip has the bus.
  while (machine.computer.lookAhead().cycles.some(({ stalled }) => stalled)) {
    machine.computer.run(1);
    machine.computer.jumpTo(0xc000);
  }
  return describeNext(machine).says.join("; ");
}

test("says what each kind of instruction will do", () => {
  expect(says(0xa9, 0x05)).toBe("A goes from 28 to 05; 2 cycles");
  expect(says(0xa9, 0x28)).toBe("A stays 28; 2 cycles");
  expect(says(0xac, 0x04, 0xc1)).toBe("reads C104 and finds 04; Y stays 04; 4 cycles");
  expect(says(0xbd, 0x02, 0xc1)).toBe("C102 + X (02) is C104; reads C104 and finds 04; A goes from 28 to 04; 4 cycles");
  expect(says(0xb1, 0xfb)).toBe("the address in 00FB and 00FC is C100; C100 + Y (04) is C104; reads C104 and finds 04; A goes from 28 to 04; 5 cycles");
  expect(says(0xa1, 0xf9)).toBe("the address in 00FB and 00FC is C100; reads C100 and finds 00; A goes from 28 to 00, Z becomes 1; 6 cycles");
  expect(says(0x8d, 0x04, 0xc1)).toBe("writes 28 to C104; 4 cycles");
  expect(says(0xee, 0x04, 0xc1)).toBe("changes C104 from 04 to 05; 6 cycles");
  expect(says(0xc9, 0x28)).toBe("Z becomes 1; 2 cycles");
  expect(says(0xea)).toBe("no register or flag changes; 2 cycles");
  expect(says(0x48)).toBe("puts 28 on the stack, at 01F9; 3 cycles");
  expect(says(0x9a)).toBe("SP goes from F9 to 02; 2 cycles");
  expect(says(0x02)).toContain("locks up the processor");
});

test("says where the program goes, and why", () => {
  expect(says(0x4c, 0x04, 0xc1)).toBe("jumps to C104 (in RAM); 3 cycles");
  expect(says(0x6c, 0xfb, 0x00)).toBe("the address in 00FB and 00FC is C100; jumps to C100 (in RAM); 5 cycles");
  expect(says(0x90, 0x04)).toBe("C is 1, so it carries on below; 2 cycles");
  expect(says(0xb0, 0x04)).toBe("C is 1, so it jumps to C006 (in RAM); 3 cycles");
  expect(says(0xb0, 0x00)).toBe("C is 1, so it jumps to C002 (in RAM); 3 cycles");
  expect(says(0x20, 0x04, 0xc1)).toBe("puts C002 on the stack, to find the way back; jumps to C104 (in RAM); 6 cycles");
  machine.computer.change({ cpu: { sp: 0xf0 } });
  machine.computer.poke(0x01f1, 0x34);
  machine.computer.poke(0x01f2, 0xc1);
  expect(says(0x60)).toBe("goes back to C135 (in RAM); 6 cycles");
  expect(says(0x00)).toMatch(/^puts C002 and the flags on the stack, to find the way back; jumps to /);
});

test("says so if an interrupt comes first", () => {
  machine.start(bundled("turnip-patrol"));
  machine.pause();
  for (let i = 0; i < 20_000 && machine.computer.lookAhead().interrupt === null; i++) machine.computer.stepInstruction();
  const { code, says: words } = describeNext(machine);
  expect(code).toBe("");
  expect(words[0]).toBe("An interrupt (IRQ) comes first.");
  expect(words).toContainEqual(expect.stringMatching(/ and the flags on the stack/));
});

test("says how much is left of one that has begun", () => {
  says(0x8d, 0x04, 0xc1);
  machine.step("cycle", 3);
  const next = describeNext(machine);
  expect(next).toEqual({ code: "STA $C104", begun: true, says: ["writes 28 to C104", "1 cycle left"] });
});

test("has something to say wherever a program is, and it comes true", () => {
  for (const program of programs()) {
    machine.start(program);
    machine.pause();
    for (let i = 0; i < 1500; i++) {
      const { computer } = machine;
      const ahead = computer.lookAhead();
      const next = describeNext(machine);
      expect(next.says.join() + summarize(machine, ahead)).not.toMatch(/undefined|NaN|null/);
      expect(effects(machine, ahead).every(({ what, does }) => what && does)).toBe(true);
      computer.stepInstruction();
      expect(computer.cpu).toEqual(ahead.cpu);
    }
  }
});

test("partway through one, does no sums that aren't true", () => {
  says(0xb1, 0xfb);
  machine.step("cycle", 4);
  expect(describeNext(machine).says).toEqual(["reads C104 and finds 04", "A goes from 28 to 04", "1 cycle left"]);
  // It added X before someone changed it.
  says(0xbd, 0x02, 0xc1);
  machine.step("cycle", 3);
  expect(describeNext(machine).says[0]).toBe("C102 + X (02) is C104");
  machine.computer.change({ cpu: { x: 9 } });
  expect(describeNext(machine).says[0]).toBe("reads C104 and finds 04");
});

test("a branch that has begun to jump does so whatever the flags say now", () => {
  says(0xb0, 0x04);
  machine.step("cycle", 2);
  machine.computer.change({ cpu: { flags: { ...machine.computer.cpu.flags, carry: false } } });
  expect(describeNext(machine).says).toEqual(["jumps to C006 (in RAM)", "1 cycle left"]);
  machine.step("cycle");
  expect(machine.computer.cpu.pc).toBe(0xc006);
});

test("a reset saves nothing on the stack", () => {
  says(0xea);
  machine.computer.reset();
  const { says: words } = describeNext(machine);
  expect(words[0]).toBe("A reset comes first.");
  expect(words.join()).not.toMatch(/puts|interrupt/);
  expect(words).toContainEqual(expect.stringMatching(/^SP goes from F9 to F6/));
  expect(summarize(machine, machine.computer.lookAhead())).toBe("A reset takes 7 cycles.");
});

test("while an NES copies sprites, the last cycle is what the copy did", () => {
  machine.start(bundled("deep-roots"));
  machine.pause();
  const { computer } = machine;
  const last = () => computer.recentCycles(1)[0];
  for (let i = 0; i < 200_000 && !last().other?.is_write; i++) computer.run(1);
  expect(describeCycle(machine, last())).toMatchObject({ did: "wrote", way: "to", address: "2004" });
  computer.run(1);
  const { address, value } = last().other!;
  expect(describeCycle(machine, last())).toEqual({
    did: "read", way: "from", why: "copying, while the processor waits",
    address: address.toString(16).toUpperCase().padStart(4, "0"), value: value.toString(16).toUpperCase().padStart(2, "0"),
  });
});

test("while someone looks at another bank, it still goes by the program's own", () => {
  machine.start(bundled("deep-roots"));
  machine.pause();
  const nes = machine.nes!;
  // Until it is about to read something from the bank that can change.
  const reads = () => nes.lookAhead().cycles.some(({ stage, address }) => stage === "Read" && machine.bankAt(address) !== null);
  for (let i = 0; i < 300_000 && !reads(); i++) nes.stepInstruction();
  machine.names.update();
  const [said, ahead, own] = [describeNext(machine), nes.lookAhead(), nes.bankAt(0x8000)];
  let differ = 0;
  for (let bank = 0; bank < 7; bank++) {
    if (bank === own) continue;
    machine.lookAtBank(bank);
    if (JSON.stringify(nes.lookAhead()) !== JSON.stringify(ahead)) differ++;
    expect(describeNext(machine)).toEqual(said);
    expect(machine.lookAhead()).toEqual(ahead);
    expect([machine.lookingAt, nes.bankAt(0x8000)]).toEqual([bank, bank]);
  }
  expect(differ).toBeGreaterThan(0);
});
